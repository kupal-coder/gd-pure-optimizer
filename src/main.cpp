#include <Geode/Geode.hpp>
#include <Geode/modify/GJBaseGameLayer.hpp>
#include <Geode/modify/CCParticleSystemQuad.hpp>
#include <Geode/modify/PlayLayer.hpp>
#include <Geode/modify/PauseLayer.hpp>
#include <Geode/ui/GeodeUI.hpp>
#include <atomic>
#include "ParticlePolicy.hpp"
#include "TextureCleanup.hpp"
#include "DetailOverride.hpp"

using namespace geode::prelude;

namespace {
    // A draw hook is hot: don't query settings from the mod manager per draw.
    std::atomic_bool g_enabled{false};
}

$on_mod(Loaded) {
    g_enabled.store(Mod::get()->getSettingValue<bool>("enabled"), std::memory_order_relaxed);
    listenForSettingChanges<bool>("enabled", [](bool enabled) {
        g_enabled.store(enabled, std::memory_order_relaxed);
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
        return true;
    }

    void onQuit() {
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

// Only bypass the empty, unbatched quad draw. Updates, children, and the
// particle pool still run normally; no gameplay or effect timing is skipped.
class $modify(GPOParticleDraw, CCParticleSystemQuad) {
    void draw() {
        if (g_enabled.load(std::memory_order_relaxed) && getParticleCount() == 0 &&
            getBatchNode() == nullptr &&
            gpo::skipEmptyParticleDraw(true, PlayLayer::get() != nullptr, 0)) {
            return;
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

        auto* mod = Mod::get();
        cocos2d::CCParticleSystemQuad* particle = nullptr;
        if (mod->getSettingValue<bool>("enabled") &&
            mod->getSettingValue<bool>("particle-budget-enabled")) {
            auto const rawBudget = mod->getSettingValue<int64_t>("particle-budget");
            // Fail open for invalid persisted values instead of overflowing int.
            auto const budget = rawBudget >= 16 && rawBudget <= 4096
                ? static_cast<int>(rawBudget) : 0;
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

        auto rate = gpo::scaledEmission(
            particle->getEmissionRate(),
            mod->getSettingValue<int64_t>("particle-percent"),
            mod->getSettingValue<bool>("enabled")
        );
        particle->setEmissionRate(rate);
        return particle;
    }
};
