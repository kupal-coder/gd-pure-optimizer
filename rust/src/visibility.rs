//! Experimental CPU reference for a future renderer; not connected to GD.
//! Bounds must conservatively contain all pixels in the same coordinate space.

#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl Bounds {
    fn valid(self) -> bool {
        self.min_x.is_finite() && self.min_y.is_finite()
            && self.max_x.is_finite() && self.max_y.is_finite()
            && self.min_x <= self.max_x && self.min_y <= self.max_y
    }
}

/// Fail open for unknown/invalid bounds. Touching the viewport counts as visible.
/// This is only safe if the caller's bounds include transforms, motion and effects.
pub fn potentially_visible(object: Bounds, viewport: Bounds) -> bool {
    if !object.valid() || !viewport.valid() {
        return true;
    }
    !(object.max_x < viewport.min_x || object.min_x > viewport.max_x
        || object.max_y < viewport.min_y || object.min_y > viewport.max_y)
}

/// Write visible input indices in original order, without allocating. On error,
/// no output is written. A full-size output buffer guarantees space even when
/// all bounds are invalid and the conservative fallback keeps everything.
pub fn visible_indices(objects: &[Bounds], viewport: Bounds, out: &mut [usize]) -> Result<usize, ()> {
    if out.len() < objects.len() {
        return Err(());
    }
    let mut count = 0;
    for (index, &object) in objects.iter().enumerate() {
        if potentially_visible(object, viewport) {
            out[count] = index;
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(x: f32, y: f32, xx: f32, yy: f32) -> Bounds {
        Bounds { min_x: x, min_y: y, max_x: xx, max_y: yy }
    }
    #[test]
    fn intersection_and_edges() {
        let view = b(0., 0., 10., 10.);
        for obj in [b(1., 1., 2., 2.), b(-1., -1., 11., 11.),
                    b(10., 2., 11., 3.), b(2., -1., 3., 0.)] {
            assert!(potentially_visible(obj, view));
        }
        for obj in [b(-2., 0., -1., 1.), b(11., 0., 12., 1.),
                    b(0., -2., 1., -1.), b(0., 11., 1., 12.)] {
            assert!(!potentially_visible(obj, view));
        }
    }
    #[test]
    fn invalid_bounds_never_hide_content() {
        let view = b(0., 0., 1., 1.);
        for bad in [b(f32::NAN, 0., 1., 1.), b(0., 0., f32::INFINITY, 1.),
                    b(2., 0., 1., 1.)] {
            assert!(potentially_visible(bad, view));
            assert!(potentially_visible(view, bad));
        }
    }
    #[test]
    fn stable_order_capacity_and_empty_input() {
        let view = b(0., 0., 10., 10.);
        let objects = [b(11., 0., 12., 1.), b(1., 1., 2., 2.),
                       b(-2., 0., -1., 1.), b(10., 0., 11., 1.)];
        let mut too_small = [99; 3];
        assert_eq!(visible_indices(&objects, view, &mut too_small), Err(()));
        assert_eq!(too_small, [99; 3]);
        let mut out = [99; 4];
        assert_eq!(visible_indices(&objects, view, &mut out), Ok(2));
        assert_eq!(&out[..2], &[1, 3]);
        assert_eq!(visible_indices(&[], view, &mut []), Ok(0));
    }
}
