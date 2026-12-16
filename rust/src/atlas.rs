//! Experimental, CPU-only shelf atlas allocator. Does not create textures or upload pixels.
//! Allocations never move or overlap; failed reservations leave the allocator unchanged.
//! The caller must extrude edge pixels into the reserved gutter when filtering requires it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect { pub x: u32, pub y: u32, pub width: u32, pub height: u32 }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfAtlas {
    width: u32,
    height: u32,
    gutter: u32,
    x: u32,
    y: u32,
    shelf_height: u32,
}

impl ShelfAtlas {
    pub fn new(width: u32, height: u32, gutter: u32) -> Option<Self> {
        if width == 0 || height == 0 { return None; }
        Some(Self { width, height, gutter, x: 0, y: 0, shelf_height: 0 })
    }

    /// Returns the inner rectangle. The surrounding gutter is reserved as well.
    /// This monotonic allocator has no individual free; discard the page to reclaim it.
    pub fn reserve(&mut self, width: u32, height: u32) -> Option<Rect> {
        if width == 0 || height == 0 { return None; }
        let padding = self.gutter.checked_mul(2)?;
        let w = width.checked_add(padding)?;
        let h = height.checked_add(padding)?;
        if w > self.width || h > self.height { return None; }
        let (x, y, shelf_height) = if self.x.checked_add(w).is_some_and(|end| end <= self.width) {
            (self.x, self.y, self.shelf_height.max(h))
        } else {
            (0, self.y.checked_add(self.shelf_height)?, h)
        };
        if y.checked_add(h)? > self.height { return None; }
        let rect = Rect { x: x.checked_add(self.gutter)?, y: y.checked_add(self.gutter)?, width, height };
        self.x = x + w;
        self.y = y;
        self.shelf_height = shelf_height;
        Some(rect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shelves_gutters_and_failed_reservations() {
        let mut a = ShelfAtlas::new(10, 10, 1).unwrap();
        assert_eq!(a.reserve(3, 2), Some(Rect { x: 1, y: 1, width: 3, height: 2 }));
        assert_eq!(a.reserve(3, 1), Some(Rect { x: 6, y: 1, width: 3, height: 1 }));
        assert_eq!(a.reserve(8, 2), Some(Rect { x: 1, y: 5, width: 8, height: 2 }));
        let before = a.clone();
        for (w,h) in [(1,1),(0,1),(u32::MAX,1),(1,u32::MAX)] {
            assert_eq!(a.reserve(w,h), None); assert_eq!(a, before);
        }
    }
    #[test]
    fn generated_rectangles_do_not_overlap_even_with_gutters() {
        let mut a = ShelfAtlas::new(128, 128, 2).unwrap();
        let mut rects: Vec<Rect> = Vec::new();
        let mut rng = 123u32;
        for _ in 0..1000 {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let w = rng % 9 + 1; let h = (rng >> 8) % 9 + 1;
            if let Some(r) = a.reserve(w, h) {
                assert!(r.x >= 2 && r.y >= 2 && r.x + r.width + 2 <= 128 && r.y + r.height + 2 <= 128);
                for p in &rects {
                    assert!(r.x + r.width + 2 <= p.x - 2 || p.x + p.width + 2 <= r.x - 2 ||
                        r.y + r.height + 2 <= p.y - 2 || p.y + p.height + 2 <= r.y - 2);
                }
                rects.push(r);
            }
        }
        assert!(!rects.is_empty());
    }
    #[test]
    fn extreme_sizes_and_exact_fit() {
        assert!(ShelfAtlas::new(0, 1, 0).is_none());
        let mut a = ShelfAtlas::new(u32::MAX, u32::MAX, 0).unwrap();
        assert_eq!(a.reserve(u32::MAX, 1).unwrap().width, u32::MAX);
        assert_eq!(a.reserve(1, 1).unwrap().y, 1);
        assert!(ShelfAtlas::new(10, 10, u32::MAX).unwrap().reserve(1,1).is_none());
    }
}
