#pragma once
#include <array>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <limits>

namespace gpo {
// Diagnostic-only snapshots: local atlas coordinates, not screen bounds.
// Shaders, transforms, clipping and ordering are not represented. These bounds
// must never be used to cull or change rendering without additional proof.
struct QuadBounds { float minX, minY, maxX, maxY; };
class QuadObservation {
    static constexpr std::size_t capacity = 256;
    std::array<QuadBounds, capacity> bounds{};
    std::uint32_t count = 0, invalid = 0, dropped = 0;
public:
    void reset() noexcept { count = invalid = dropped = 0; }
    template <class Quad> void record(Quad const& q) noexcept {
        if (count == capacity) {
            if (dropped != std::numeric_limits<std::uint32_t>::max()) ++dropped;
            return;
        }
        auto const& a = q.bl.vertices; auto const& b = q.br.vertices;
        auto const& c = q.tl.vertices; auto const& d = q.tr.vertices;
        auto finite = [](auto const& p) { return std::isfinite(p.x) && std::isfinite(p.y) && std::isfinite(p.z); };
        if (!finite(a) || !finite(b) || !finite(c) || !finite(d)) {
            float const nan = std::numeric_limits<float>::quiet_NaN();
            bounds[count++] = {nan, nan, nan, nan}; ++invalid; return;
        }
        auto lo = [](float x, float y) { return x < y ? x : y; };
        auto hi = [](float x, float y) { return x > y ? x : y; };
        bounds[count++] = {lo(lo(a.x,b.x),lo(c.x,d.x)), lo(lo(a.y,b.y),lo(c.y,d.y)),
                           hi(hi(a.x,b.x),hi(c.x,d.x)), hi(hi(a.y,b.y),hi(c.y,d.y))};
    }
    template <class Quad> void recordMany(Quad const* quads, std::uint32_t n) noexcept {
        if (!quads) return;
        auto const room = static_cast<std::uint32_t>(capacity) - count;
        auto const take = n < room ? n : room;
        for (std::uint32_t i = 0; i < take; ++i) record(quads[i]);
        auto const extra = n - take;
        auto const maximum = std::numeric_limits<std::uint32_t>::max();
        dropped = extra > maximum - dropped ? maximum : dropped + extra;
    }
    std::uint32_t size() const noexcept { return count; }
    std::uint32_t invalidCount() const noexcept { return invalid; }
    std::uint32_t droppedCount() const noexcept { return dropped; }
    QuadBounds const& at(std::size_t i) const noexcept { return bounds[i]; } // caller must check size
};
}
