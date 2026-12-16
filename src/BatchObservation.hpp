#pragma once
#include "RenderBatch.hpp"
#include <array>
#include <cstddef>
#include <cstdint>
#include <limits>

namespace gpo {
// Bounded diagnostic snapshot of Cocos batch-node calls only. These are NOT a
// complete GL stream: every sample is isolated because state and intervening
// draws are unknown. This must never be used to suppress or reorder game draws.
class BatchObservation {
    static constexpr std::size_t capacity = 256;
    std::array<GpoDraw, capacity> draws{};
    std::array<GpoBatch, capacity> batches{};
    std::uint32_t size = 0;
    std::uint32_t dropped = 0;
public:
    void reset() noexcept { size = 0; dropped = 0; }
    void record(std::uint32_t quads) noexcept {
        if (quads == 0) return; // The planner only accepts nonempty submissions.
        if (size == capacity) {
            if (dropped != std::numeric_limits<std::uint32_t>::max()) ++dropped;
            return;
        }
        draws[size++] = GpoDraw{0, quads, 1};
    }
    struct Result { std::uint32_t sampled; std::uint32_t dropped; std::int64_t batches; };
    Result finish() noexcept {
        auto const count = gpo_plan_batches(draws.data(), size,
            std::numeric_limits<std::uint32_t>::max(), batches.data(), size);
        return {size, dropped, count};
    }
};
}
