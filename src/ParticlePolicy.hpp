#pragma once

#include <cstdint>

// Only fixed-width scalar values cross the ABI. Rust never holds game pointers.
extern "C" {
std::uint8_t gpo_skip_empty_particle_draw(std::uint8_t enabled, std::uint8_t inGameplay, std::uint32_t count);
std::int32_t gpo_bounded_particle_capacity(std::int32_t requested, std::int32_t minimum, std::int32_t budget, std::uint8_t enabled);
float gpo_scaled_emission(float original, std::int32_t percent, std::uint8_t enabled);
}

namespace gpo {
inline std::int32_t particlePercent(std::int64_t value) {
    return value < 0 ? 0 : (value > 100 ? 100 : static_cast<std::int32_t>(value));
}
inline std::int32_t particleBudget(std::int64_t value) {
    return value >= 16 && value <= 4096 ? static_cast<std::int32_t>(value) : 0;
}
inline bool skipEmptyParticleDraw(bool enabled, bool inGameplay, unsigned int count) {
    return gpo_skip_empty_particle_draw(enabled, inGameplay, count) != 0;
}
inline int boundedParticleCapacity(int requested, int minimum, int budget, bool enabled) {
    return gpo_bounded_particle_capacity(requested, minimum, budget, enabled);
}
inline float scaledEmission(float original, std::int64_t percent, bool enabled) {
    // Validate before narrowing: malformed saved 64-bit settings must not wrap.
    auto const bounded = percent < 0 ? 0 : (percent > 100 ? 100 : static_cast<int>(percent));
    return gpo_scaled_emission(original, bounded, enabled);
}
// Keep the stock object untouched when disabled, including virtual getter/setter
// side effects from the game or another mod. Calls are only on newly returned
// custom particle systems, never on the per-frame particle update path.
template <class Particle>
inline void applyEmission(Particle* particle, std::int64_t percent, bool enabled) {
    if (!particle || !enabled) return;
    particle->setEmissionRate(scaledEmission(particle->getEmissionRate(), percent, true));
}
}
