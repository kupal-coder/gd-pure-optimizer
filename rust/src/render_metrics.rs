//! Opt-in pass-through renderer telemetry; no graphics state is changed.
use std::sync::atomic::{AtomicU32, Ordering};

struct Counters {
    calls: AtomicU32,
    quads: AtomicU32,
    empty: AtomicU32,
    missing: AtomicU32,
    frames: AtomicU32,
    frame_us: AtomicU32,
    slow_60: AtomicU32,
    slow_30: AtomicU32,
    max_frame_us: AtomicU32,
}
impl Counters {
    const fn new() -> Self {
        Self { calls: AtomicU32::new(0), quads: AtomicU32::new(0),
               empty: AtomicU32::new(0), missing: AtomicU32::new(0),
               frames: AtomicU32::new(0), frame_us: AtomicU32::new(0),
               slow_60: AtomicU32::new(0), slow_30: AtomicU32::new(0),
               max_frame_us: AtomicU32::new(0) }
    }
    fn reset(&self) {
        for counter in [&self.calls, &self.quads, &self.empty, &self.missing,
                        &self.frames, &self.frame_us, &self.slow_60, &self.slow_30,
                        &self.max_frame_us] {
            counter.store(0, Ordering::Relaxed);
        }
    }
    fn add(counter: &AtomicU32, value: u32) {
        let _ = counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
                                      |old| Some(old.saturating_add(value)));
    }
    fn observe_frame(&self, duration_us: u32) {
        Self::add(&self.frames, 1);
        Self::add(&self.frame_us, duration_us);
        if duration_us > 16_666 { Self::add(&self.slow_60, 1); }
        if duration_us > 33_333 { Self::add(&self.slow_30, 1); }
        self.max_frame_us.fetch_max(duration_us, Ordering::Relaxed);
    }
    fn observe(&self, quad_count: u32, has_atlas: bool) {
        Self::add(&self.calls, 1);
        if !has_atlas { Self::add(&self.missing, 1); }
        else {
            Self::add(&self.quads, quad_count);
            if quad_count == 0 { Self::add(&self.empty, 1); }
        }
    }
}
static COUNTERS: Counters = Counters::new();

#[no_mangle]
pub extern "C" fn gpo_render_metrics_reset() { COUNTERS.reset(); }
#[no_mangle]
pub extern "C" fn gpo_render_metrics_observe(quad_count: u32, has_atlas: u8) {
    COUNTERS.observe(quad_count, has_atlas != 0);
}
#[no_mangle]
pub extern "C" fn gpo_render_metrics_frame(duration_us: u32) {
    COUNTERS.observe_frame(duration_us);
}
/// Selectors 0-3: batch calls, quads, empty, missing atlas. Selectors 4-8:
/// completed drawScene calls, total CPU microseconds (saturating), calls >16.666 ms,
/// calls >33.333 ms, and maximum CPU microseconds. Not presentation or GPU timings.
/// Concurrent updates may make a multi-field snapshot inconsistent.
#[no_mangle]
pub extern "C" fn gpo_render_metrics_get(metric: u8) -> u32 {
    match metric {
        0 => &COUNTERS.calls, 1 => &COUNTERS.quads,
        2 => &COUNTERS.empty, 3 => &COUNTERS.missing,
        4 => &COUNTERS.frames, 5 => &COUNTERS.frame_us,
        6 => &COUNTERS.slow_60, 7 => &COUNTERS.slow_30,
        8 => &COUNTERS.max_frame_us,
        _ => return 0,
    }.load(Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observes_without_counting_missing_as_empty() {
        let c = Counters::new();
        c.observe(12, true); c.observe(0, true); c.observe(0, false);
        assert_eq!(c.calls.load(Ordering::Relaxed), 3);
        assert_eq!(c.quads.load(Ordering::Relaxed), 12);
        assert_eq!(c.empty.load(Ordering::Relaxed), 1);
        assert_eq!(c.missing.load(Ordering::Relaxed), 1);
        c.reset();
        assert_eq!(c.calls.load(Ordering::Relaxed), 0);
        assert_eq!(c.quads.load(Ordering::Relaxed), 0);
    }
    #[test]
    fn frame_time_thresholds_and_saturation() {
        let c = Counters::new();
        for us in [16_666, 16_667, 33_333, 33_334] { c.observe_frame(us); }
        assert_eq!(c.frames.load(Ordering::Relaxed), 4);
        assert_eq!(c.slow_60.load(Ordering::Relaxed), 3);
        assert_eq!(c.slow_30.load(Ordering::Relaxed), 1);
        assert_eq!(c.max_frame_us.load(Ordering::Relaxed), 33_334);
        c.observe_frame(u32::MAX);
        assert_eq!(c.frame_us.load(Ordering::Relaxed), u32::MAX);
        assert_eq!(c.max_frame_us.load(Ordering::Relaxed), u32::MAX);
        c.reset();
        assert_eq!(c.frames.load(Ordering::Relaxed), 0);
        assert_eq!(c.max_frame_us.load(Ordering::Relaxed), 0);
    }
    #[test]
    fn counters_saturate_without_wrapping() {
        let c = Counters::new();
        c.observe(u32::MAX, true); c.observe(1, true);
        assert_eq!(c.quads.load(Ordering::Relaxed), u32::MAX);
        c.calls.store(u32::MAX, Ordering::Relaxed); c.observe(1, true);
        assert_eq!(c.calls.load(Ordering::Relaxed), u32::MAX);
    }
}
