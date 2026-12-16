#pragma once
#include <cstddef>
#include <cstdint>

// Experimental renderer planner. No draw calls are redirected by this API.
// state_id must uniquely represent all relevant rendering state and resource
// generations; unknown state must be isolated. Memory must remain valid for
// the call, be correctly aligned, and input/output must not overlap.
extern "C" {
struct GpoDraw {
    std::uint64_t state_id;
    std::uint32_t item_count;
    std::uint8_t isolated;
};
struct GpoBatch {
    std::size_t first_draw;
    std::size_t draw_count;
    std::uint32_t item_count;
};
std::int64_t gpo_plan_batches(GpoDraw const* draws, std::uint32_t draw_count,
                              std::uint32_t limit, GpoBatch* output,
                              std::uint32_t output_count);
// Android-only. Requires a current EGL display and blocks for the worker test.
std::int32_t gpo_gles_self_test();
void gpo_render_metrics_reset();
void gpo_render_metrics_observe(std::uint32_t quad_count, std::uint8_t has_atlas);
void gpo_render_metrics_frame(std::uint32_t duration_us);
std::uint32_t gpo_render_metrics_get(std::uint8_t metric);
}
