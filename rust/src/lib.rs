//! GPO's allocation-free policy core. Game objects remain owned by Geode/C++.
//! The C ABI deliberately uses integers rather than C++/Rust boolean layouts.

// Reference implementation only; it is not connected to the game renderer.
#[cfg(test)]
mod visibility;
// Atlas planning remains experimental until texture ownership and uploads are integrated.
#[cfg(test)]
mod atlas;
#[cfg(test)]
mod texture_staging;
mod batching;
mod render_metrics;
// This diagnostic uses a separate, unshared EGL context; it never replaces GD.
#[cfg(target_os = "android")]
mod gles_self_test;

/// Plan contiguous batches without allocating or reordering draws.
/// Returns a batch count, or -1 for invalid input / insufficient output.
///
/// # Safety
/// Nonempty input/output ranges must be valid, aligned, non-overlapping,
/// accessible for the entire call, and not concurrently mutated. The caller
/// must represent these structs using their C-compatible layouts.
#[no_mangle]
pub unsafe extern "C" fn gpo_plan_batches(
    draws: *const batching::Draw,
    draw_count: u32,
    limit: u32,
    output: *mut batching::Batch,
    output_count: u32,
) -> i64 {
    use std::mem::{align_of, size_of};
    fn range(ptr: usize, n: u32, size: usize, align: usize) -> Option<(usize, usize)> {
        if n == 0 { return Some((0, 0)); }
        if ptr == 0 || ptr % align != 0 { return None; }
        let bytes = (n as usize).checked_mul(size)?;
        if bytes > isize::MAX as usize { return None; }
        Some((ptr, ptr.checked_add(bytes)?))
    }
    let Some(a) = range(draws as usize, draw_count, size_of::<batching::Draw>(), align_of::<batching::Draw>()) else { return -1; };
    let Some(b) = range(output as usize, output_count, size_of::<batching::Batch>(), align_of::<batching::Batch>()) else { return -1; };
    if a.0 != a.1 && b.0 != b.1 && a.0 < b.1 && b.0 < a.1 { return -1; }
    let input = if draw_count == 0 { &[] } else { std::slice::from_raw_parts(draws, draw_count as usize) };
    let out = if output_count == 0 { &mut [] } else { std::slice::from_raw_parts_mut(output, output_count as usize) };
    match batching::plan(input, limit, out) {
        Ok(count) => count as i64,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn gpo_skip_empty_particle_draw(enabled: u8, in_gameplay: u8, count: u32) -> u8 {
    u8::from(enabled != 0 && in_gameplay != 0 && count == 0)
}

#[no_mangle]
pub extern "C" fn gpo_bounded_particle_capacity(
    requested: i32,
    minimum: i32,
    budget: i32,
    enabled: u8,
) -> i32 {
    if enabled == 0 || requested <= 0 || budget <= 0 {
        return requested;
    }
    requested.min(budget.max(minimum.max(1)))
}

#[no_mangle]
pub extern "C" fn gpo_scaled_emission(original: f32, percent: i32, enabled: u8) -> f32 {
    if enabled == 0 || !original.is_finite() || original <= 0.0 {
        return original;
    }
    original * (percent.clamp(0, 100) as f32 / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_draw_requires_all_conditions() {
        for enabled in [0, 1] {
            for gameplay in [0, 1] {
                for count in [0, 1, u32::MAX] {
                    assert_eq!(gpo_skip_empty_particle_draw(enabled, gameplay, count),
                        u8::from(enabled != 0 && gameplay != 0 && count == 0));
                }
            }
        }
    }

    #[test]
    fn capacity_respects_budget_and_minimum_without_increasing() {
        assert_eq!(gpo_bounded_particle_capacity(500, 0, 128, 1), 128);
        assert_eq!(gpo_bounded_particle_capacity(64, 0, 128, 1), 64);
        assert_eq!(gpo_bounded_particle_capacity(500, 256, 128, 1), 256);
        assert_eq!(gpo_bounded_particle_capacity(64, 256, 128, 1), 64);
        for requested in [-1, 0, 1, 64, 500, i32::MAX] {
            assert_eq!(gpo_bounded_particle_capacity(requested, 1, 128, 0), requested);
            assert_eq!(gpo_bounded_particle_capacity(requested, 1, 0, 1), requested);
            assert!(gpo_bounded_particle_capacity(requested, 1, 128, 1) <= requested);
        }
    }

    #[test]
    fn emission_clamps_and_preserves_invalid_values() {
        assert_eq!(gpo_scaled_emission(100.0, 50, 1), 50.0);
        assert_eq!(gpo_scaled_emission(100.0, -10, 1), 0.0);
        assert_eq!(gpo_scaled_emission(100.0, 200, 1), 100.0);
        assert_eq!(gpo_scaled_emission(100.0, 0, 0), 100.0);
        assert_eq!(gpo_scaled_emission(-1.0, 50, 1), -1.0);
        assert!(gpo_scaled_emission(f32::NAN, 50, 1).is_nan());
        assert!(gpo_scaled_emission(f32::INFINITY, 50, 1).is_infinite());
    }
}
