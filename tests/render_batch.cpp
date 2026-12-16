#include "../src/RenderBatch.hpp"
#include <cassert>
#include <cstdint>
#include <limits>

int main() {
    gpo_render_metrics_reset();
    gpo_render_metrics_observe(12, 1);
    gpo_render_metrics_observe(0, 1);
    gpo_render_metrics_observe(0, 0);
    assert(gpo_render_metrics_get(0) == 3);
    assert(gpo_render_metrics_get(1) == 12);
    assert(gpo_render_metrics_get(2) == 1);
    assert(gpo_render_metrics_get(3) == 1);
    gpo_render_metrics_frame(16666);
    gpo_render_metrics_frame(33334);
    assert(gpo_render_metrics_get(4) == 2);
    assert(gpo_render_metrics_get(5) == 50000);
    assert(gpo_render_metrics_get(6) == 1);
    assert(gpo_render_metrics_get(7) == 1);
    assert(gpo_render_metrics_get(8) == 33334);
    assert(gpo_render_metrics_get(9) == 0);
    GpoDraw draws[] = {{1, 2, 0}, {1, 3, 0}, {2, 1, 0}, {1, 1, 1}, {1, 1, 0}};
    GpoBatch batches[5]{};
    assert(gpo_plan_batches(draws, 5, 10, batches, 5) == 4);
    assert(batches[0].first_draw == 0 && batches[0].draw_count == 2 && batches[0].item_count == 5);
    assert(batches[1].first_draw == 2 && batches[1].draw_count == 1);
    assert(batches[2].first_draw == 3 && batches[2].draw_count == 1);
    assert(batches[3].first_draw == 4 && batches[3].draw_count == 1);
    batches[0] = {17, 18, 19};
    assert(gpo_plan_batches(draws, 5, 10, batches, 1) == -1);
    assert(batches[0].first_draw == 17 && batches[0].item_count == 19);
    assert(gpo_plan_batches(nullptr, 1, 10, batches, 5) == -1);
    assert(gpo_plan_batches(draws, 5, 10, nullptr, 1) == -1);
    assert(gpo_plan_batches(nullptr, 0, 10, nullptr, 0) == 0);
    assert(gpo_plan_batches(nullptr, 0, 0, nullptr, 0) == -1);
    // Reject overlapping regions before constructing Rust references.
    assert(gpo_plan_batches(draws, 1, 10, reinterpret_cast<GpoBatch*>(draws), 1) == -1);
    GpoDraw huge[] = {{3, std::numeric_limits<std::uint32_t>::max(), 0}, {3, 1, 0}};
    assert(gpo_plan_batches(huge, 2, std::numeric_limits<std::uint32_t>::max(), batches, 5) == 2);
}
