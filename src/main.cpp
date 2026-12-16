#include <Geode/Geode.hpp>
#include <Geode/modify/GJBaseGameLayer.hpp>
#include <Geode/modify/CCParticleSystemQuad.hpp>
#include <Geode/modify/CCSpriteBatchNode.hpp>
#include <Geode/modify/CCDirector.hpp>
#include <Geode/modify/PlayLayer.hpp>
#include <Geode/modify/PauseLayer.hpp>
#include <Geode/ui/GeodeUI.hpp>
#include <atomic>
#include <chrono>
#include <cstdint>
#include <limits>
#include "ParticlePolicy.hpp"
#include "RenderBatch.hpp"
#include "BatchObservation.hpp"
#include "GlowPolicy.hpp"
#include "ParticleRenderPolicy.hpp"
#include "QuadObservation.hpp"
#include "TextureCleanup.hpp"
#include "DetailOverride.hpp"

using namespace geode::prelude;

namespace {
    // A draw hook is hot: don't query settings from the mod manager per draw.
    std::atomic_bool g_enabled{false};
    std::atomic_bool g_budgetEnabled{false};
    std::atomic_bool g_hideGlowBatches{false};
    std::atomic_bool g_hideParticleDraws{false};
    std::atomic<std::int32_t> g_particleBudget{0};
    std::atomic<std::int32_t> g_particlePercent{100};
    std::atomic_bool g_renderDiagnostics{false};
    // Draw observations are confined to the thread executing the director call.
    thread_local gpo::BatchObservation g_batchObservation;
    thread_local gpo::QuadObservation g_quadObservation;
    struct QuadSummary { std::uint32_t sampled, invalid, dropped; };
    thread_local QuadSummary g_lastQuadSummary{0, 0, 0};
    thread_local bool g_collectBatchObservation = false;
    thread_local gpo::BatchObservation::Result g_lastBatchPlan{0, 0, 0};
}

$on_mod(Loaded) {
    auto* mod = Mod::get();
    g_enabled.store(mod->getSettingValue<bool>("enabled"), std::memory_order_relaxed);
    g_budgetEnabled.store(mod->getSettingValue<bool>("particle-budget-enabled"), std::memory_order_relaxed);
    g_hideGlowBatches.store(mod->getSettingValue<bool>("hide-glow-batches"), std::memory_order_relaxed);
    g_hideParticleDraws.store(mod->getSettingValue<bool>("hide-particle-draws"), std::memory_order_relaxed);
    g_particleBudget.store(gpo::particleBudget(mod->getSettingValue<int64_t>("particle-budget")), std::memory_order_relaxed);
    g_particlePercent.store(gpo::particlePercent(mod->getSettingValue<int64_t>("particle-percent")), std::memory_order_relaxed);
    listenForSettingChanges<bool>("enabled", [](bool value) {
        g_enabled.store(value, std::memory_order_relaxed);
    });
    listenForSettingChanges<bool>("hide-particle-draws", [](bool value) {
        g_hideParticleDraws.store(value, std::memory_order_relaxed);
    });
    listenForSettingChanges<bool>("hide-glow-batches", [](bool value) {
        g_hideGlowBatches.store(value, std::memory_order_relaxed);
    });
    listenForSettingChanges<bool>("particle-budget-enabled", [](bool value) {
        g_budgetEnabled.store(value, std::memory_order_relaxed);
    });
    listenForSettingChanges<int64_t>("particle-budget", [](int64_t value) {
        g_particleBudget.store(gpo::particleBudget(value), std::memory_order_relaxed);
    });
    listenForSettingChanges<int64_t>("particle-percent", [](int64_t value) {
        g_particlePercent.store(gpo::particlePercent(value), std::memory_order_relaxed);
    });
}

// The Geode settings popup is the single source of truth for the menu.
class $modify(GPOPauseLayer, PauseLayer) {
    void customSetup() {
        PauseLayer::customSetup();
        auto* sprite = ButtonSprite::create("GPO");
        if (!sprite) return;
        auto* button = CCMenuItemSpriteExtra::create(
            sprite, this, menu_selector(GPOPauseLayer::onGPOSettings)
        );
        auto* menu = CCMenu::create();
        if (!button || !menu) return;
        auto const size = CCDirector::sharedDirector()->getWinSize();
        menu->setPosition({0.f, 0.f});
        menu->setID("pause-settings-menu"_spr);
        button->setID("pause-settings-button"_spr);
        button->setScale(0.7f);
        button->setPosition({size.width - 38.f, 30.f});
        menu->addChild(button);
        this->addChild(menu, 100);
    }

    void onGPOSettings(CCObject*) {
        geode::openSettingsPopup(Mod::get());
    }
};

// Keep the level alive until the temporary preference has been restored.
// Declaration order ensures the override is destroyed before the Ref.
class $modify(GPOPlayLayer, PlayLayer) {
    struct Fields {
        Ref<GJGameLevel> level;
        gpo::DetailOverride detailOverride;
    };

    bool init(GJGameLevel* level, bool dontCreateObjects) {
        g_renderDiagnostics.store(false, std::memory_order_relaxed);
        gpo_render_metrics_reset();
        g_lastBatchPlan = {0, 0, 0};
        g_lastQuadSummary = {0, 0, 0};
        // Restore before releasing an earlier level if this instance is reused.
        m_fields->detailOverride.restore();
        m_fields->level.swap(nullptr);
        auto* mod = Mod::get();
        bool const enabled = mod->getSettingValue<bool>("enabled") &&
            mod->getSettingValue<bool>("auto-creator-ldm");
        if (level && enabled && level->m_lowDetailMode && !level->m_lowDetailModeToggled) {
            m_fields->level.swap(level);
            m_fields->detailOverride.apply(&level->m_lowDetailModeToggled, true, true);
        }
        if (!PlayLayer::init(level, dontCreateObjects)) {
            m_fields->detailOverride.restore();
            m_fields->level.swap(nullptr);
            return false;
        }
        g_renderDiagnostics.store(mod->getSettingValue<bool>("render-diagnostics"), std::memory_order_relaxed);
        // Opt-in only: separate worker context and offscreen surface. Never replaces
        // a GD draw; failure simply logs and leaves stock rendering untouched.
        if (mod->getSettingValue<bool>("gles-self-test")) {
            auto const result = gpo_gles_self_test();
            log::info("GPO isolated GLES renderer self-test: {} (0=pass, negative=failure)", result);
        }
        return true;
    }

    void onQuit() {
        if (g_renderDiagnostics.exchange(false, std::memory_order_relaxed)) {
            log::info("GPO renderer diagnostics: batch draw calls={}, atlas quads before draw={}, empty={}, missing atlas={} (saturating counters)",
                gpo_render_metrics_get(0), gpo_render_metrics_get(1),
                gpo_render_metrics_get(2), gpo_render_metrics_get(3));
            log::info("GPO CPU drawScene timings: completed={}, total_us={} (saturating), over_16_666us={}, over_33_333us={}, max_us={}",
                gpo_render_metrics_get(4), gpo_render_metrics_get(5),
                gpo_render_metrics_get(6), gpo_render_metrics_get(7), gpo_render_metrics_get(8));
            log::info("GPO last completed frame batch sample: sampled={}, dropped={}, isolated planned batches={} (-1 means planner error)",
                g_lastBatchPlan.sampled, g_lastBatchPlan.dropped, g_lastBatchPlan.batches);
            log::info("GPO last completed frame local atlas quads: sampled={}, invalid={}, dropped={} (diagnostic only)",
                g_lastQuadSummary.sampled, g_lastQuadSummary.invalid, g_lastQuadSummary.dropped);
        }
        m_fields->detailOverride.restore();
        m_fields->level.swap(nullptr);
        auto* mod = Mod::get();
        bool const cleanup = mod->getSettingValue<bool>("enabled") &&
            mod->getSettingValue<bool>("cleanup-unused-textures");
        PlayLayer::onQuit();
        if (cleanup) {
            gpo::cleanupUnusedTextures(CCTextureCache::sharedTextureCache(), true, true);
        }
    }
};

// CPU wall time of the original director call, not presentation time or GPU time.
// This hook does not change the game loop or frame pacing.
class $modify(GPODirectorDiagnostics, CCDirector) {
    void drawScene() {
        bool const observe = g_renderDiagnostics.load(std::memory_order_relaxed);
        if (!observe || g_collectBatchObservation) {
            CCDirector::drawScene();
            return;
        }
        g_batchObservation.reset();
        g_quadObservation.reset();
        g_collectBatchObservation = true;
        auto const begin = std::chrono::steady_clock::now();
        CCDirector::drawScene();
        g_collectBatchObservation = false;
        if (g_renderDiagnostics.load(std::memory_order_relaxed)) {
            g_lastBatchPlan = g_batchObservation.finish();
            g_lastQuadSummary = {g_quadObservation.size(), g_quadObservation.invalidCount(),
                                 g_quadObservation.droppedCount()};
        }
        auto const elapsed = std::chrono::duration_cast<std::chrono::microseconds>(
            std::chrono::steady_clock::now() - begin).count();
        if (elapsed < 0 || !g_renderDiagnostics.load(std::memory_order_relaxed)) return;
        auto const limit = static_cast<std::uint64_t>(std::numeric_limits<std::uint32_t>::max());
        auto const duration = static_cast<std::uint64_t>(elapsed);
        gpo_render_metrics_frame(static_cast<std::uint32_t>(duration > limit ? limit : duration));
    }
};

// Diagnostics sample before the optional glow fast-out; they count attempted
// calls, not GPU draws. Unknown batches always take the original draw path.
class $modify(GPOBatchDiagnostics, CCSpriteBatchNode) {
    void draw() {
        if (g_renderDiagnostics.load(std::memory_order_relaxed) && PlayLayer::get()) {
            auto* atlas = getTextureAtlas();
            auto const quads = atlas ? atlas->getTotalQuads() : 0u;
            gpo_render_metrics_observe(quads, atlas != nullptr);
            if (g_collectBatchObservation) {
                g_batchObservation.record(quads);
                // Snapshot at most 256 CPU atlas quads per frame. These are local
                // coordinates before draw; they may be stale and are not cull bounds.
                if (atlas && quads <= atlas->getCapacity()) {
                    g_quadObservation.recordMany(atlas->getQuads(), quads);
                }
            }
        }
        if (g_enabled.load(std::memory_order_relaxed)) {
            bool const hideGlow = g_hideGlowBatches.load(std::memory_order_relaxed);
            bool const hideParticles = g_hideParticleDraws.load(std::memory_order_relaxed);
            if (hideGlow || hideParticles) {
                auto* layer = PlayLayer::get();
                if (gpo::skipGlowBatch(true, hideGlow, layer, this) ||
                    gpo::skipParticleBatch(true, hideParticles, layer, this)) return;
            }
        }
        CCSpriteBatchNode::draw();
    }
};

// Empty unbatched quads are skipped as before. An additional opt-in skips
// visible unbatched particle draws too. Simulation and pooling still run.
class $modify(GPOParticleDraw, CCParticleSystemQuad) {
    void draw() {
        if (g_enabled.load(std::memory_order_relaxed)) {
            bool const hide = g_hideParticleDraws.load(std::memory_order_relaxed);
            auto const count = hide ? 0u : getParticleCount();
            if ((hide || count == 0) && getBatchNode() == nullptr && PlayLayer::get() != nullptr &&
                gpo::skipParticleQuad(true, true, false, hide, count)) return;
        }
        CCParticleSystemQuad::draw();
    }
};

// Apply once, at creation, instead of scaling every frame or on every pool claim.
// Leave the returned particle system and the game's pool lifecycle intact.
class $modify(GPOGameLayer, GJBaseGameLayer) {
    cocos2d::CCParticleSystemQuad* createCustomParticle(
        std::string const& key, cocos2d::ParticleStruct const& particleStruct,
        int minimum, bool dontAdd
    ) {
        // Do not touch editor systems or other GJBaseGameLayer instances.
        if (!typeinfo_cast<PlayLayer*>(this)) {
            return GJBaseGameLayer::createCustomParticle(key, particleStruct, minimum, dontAdd);
        }

        bool const enabled = g_enabled.load(std::memory_order_relaxed);
        cocos2d::CCParticleSystemQuad* particle = nullptr;
        if (enabled && g_budgetEnabled.load(std::memory_order_relaxed)) {
            auto const budget = g_particleBudget.load(std::memory_order_relaxed);
            auto const capacity = gpo::boundedParticleCapacity(
                particleStruct.TotalParticles, minimum, budget, true
            );
            if (capacity != particleStruct.TotalParticles) {
                auto limited = particleStruct;
                limited.TotalParticles = capacity;
                particle = GJBaseGameLayer::createCustomParticle(key, limited, minimum, dontAdd);
            } else {
                particle = GJBaseGameLayer::createCustomParticle(key, particleStruct, minimum, dontAdd);
            }
        } else {
            particle = GJBaseGameLayer::createCustomParticle(key, particleStruct, minimum, dontAdd);
        }
        if (!particle) return nullptr;

        gpo::applyEmission(particle, g_particlePercent.load(std::memory_order_relaxed), enabled);
        return particle;
    }
};
