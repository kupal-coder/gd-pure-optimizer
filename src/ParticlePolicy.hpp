#pragma once

#include <algorithm>
#include <cmath>

namespace gpo {
// A zero-particle quad has no pixels to submit. Do not affect simulation or
// batched systems (which do not use the individual quad draw path).
constexpr bool skipEmptyParticleDraw(bool enabled, bool inGameplay, unsigned int count) {
    return enabled && inGameplay && count == 0;
}

// Keep the policy independent of the game so it can be tested on a desktop.
inline float scaledEmission(float original, int percent, bool enabled) {
    if (!enabled || !std::isfinite(original) || original <= 0.f) return original;
    return original * (static_cast<float>(std::clamp(percent, 0, 100)) / 100.f);
}
}
