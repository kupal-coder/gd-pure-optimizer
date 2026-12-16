#include <Geode/Geode.hpp>
#include <Geode/modify/GJBaseGameLayer.hpp>
#include <Geode/modify/CCParticleSystemQuad.hpp>
#include <Geode/binding/PlayLayer.hpp>
#include <atomic>
#include "ParticlePolicy.hpp"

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

// Only bypass the empty, unbatched quad draw. Updates, children, and the
// particle pool still run normally; no gameplay or effect timing is skipped.
class $modify(GPOParticleDraw, CCParticleSystemQuad) {
    void draw() {
        if (g_enabled.load(std::memory_order_relaxed) && getParticleCount() == 0 &&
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
        auto* particle = GJBaseGameLayer::createCustomParticle(key, particleStruct, minimum, dontAdd);
        if (!particle || !typeinfo_cast<PlayLayer*>(this)) return particle;

        auto* mod = Mod::get();
        auto rate = gpo::scaledEmission(
            particle->getEmissionRate(),
            static_cast<int>(mod->getSettingValue<int64_t>("particle-percent")),
            mod->getSettingValue<bool>("enabled")
        );
        particle->setEmissionRate(rate);
        return particle;
    }
};
