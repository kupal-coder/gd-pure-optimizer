//! CPU-side RGBA8 staging with edge extrusion. No GL calls or allocation.
//! The caller owns colour space, alpha representation, row orientation, and mip policy.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StagingError { InvalidDimensions, Overflow, SourceTooSmall, DestinationTooSmall }

/// Copy tightly packed RGBA8 into a tightly packed destination with duplicated edges.
/// Both slices are exclusive/non-overlapping by Rust's borrowing rules. Returns the
/// padded (width, height). No bytes are changed if validation fails. This operation
/// does not perform alpha conversion, colour conversion or generate safe mipmaps.
pub fn extrude_rgba8(
    source: &[u8], width: usize, height: usize, gutter: usize, destination: &mut [u8],
) -> Result<(usize, usize), StagingError> {
    if width == 0 || height == 0 { return Err(StagingError::InvalidDimensions); }
    let twice = gutter.checked_mul(2).ok_or(StagingError::Overflow)?;
    let out_w = width.checked_add(twice).ok_or(StagingError::Overflow)?;
    let out_h = height.checked_add(twice).ok_or(StagingError::Overflow)?;
    let src_bytes = width.checked_mul(height).and_then(|n| n.checked_mul(4)).ok_or(StagingError::Overflow)?;
    let out_bytes = out_w.checked_mul(out_h).and_then(|n| n.checked_mul(4)).ok_or(StagingError::Overflow)?;
    if source.len() < src_bytes { return Err(StagingError::SourceTooSmall); }
    if destination.len() < out_bytes { return Err(StagingError::DestinationTooSmall); }
    for y in 0..out_h {
        let sy = y.saturating_sub(gutter).min(height - 1);
        for x in 0..out_w {
            let sx = x.saturating_sub(gutter).min(width - 1);
            let src = (sy * width + sx) * 4;
            let dst = (y * out_w + x) * 4;
            destination[dst..dst + 4].copy_from_slice(&source[src..src + 4]);
        }
    }
    Ok((out_w, out_h))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extrudes_edges_and_corners() {
        let src = [1,2,3,4, 5,6,7,8, 9,10,11,12, 13,14,15,16];
        let mut out = [0; 64];
        assert_eq!(extrude_rgba8(&src, 2, 2, 1, &mut out), Ok((4,4)));
        let expected = [0,0,1,1, 0,0,1,1, 2,2,3,3, 2,2,3,3];
        for (i, pixel) in out.chunks_exact(4).enumerate() {
            assert_eq!(pixel, &src[expected[i]*4..expected[i]*4+4]);
        }
    }
    #[test]
    fn zero_gutter_and_single_pixel() {
        let mut out = [99; 20];
        assert_eq!(extrude_rgba8(&[3,4,5,6], 1, 1, 0, &mut out), Ok((1,1)));
        assert_eq!(&out[..4], &[3,4,5,6]); assert_eq!(&out[4..], &[99; 16]);
        let mut filled = [0; 100];
        extrude_rgba8(&[3,4,5,6], 1, 1, 2, &mut filled).unwrap();
        for pixel in filled.chunks_exact(4) { assert_eq!(pixel, &[3,4,5,6]); }
    }
    #[test]
    fn validation_is_transactional() {
        let mut out = [42; 16];
        for (w,h,g,src,expected) in [
            (0,1,0,&[0u8;4][..], StagingError::InvalidDimensions),
            (usize::MAX,1,1,&[0u8;4][..], StagingError::Overflow),
            (1,1,0,&[0u8;3][..], StagingError::SourceTooSmall),
            (1,1,1,&[0u8;4][..], StagingError::DestinationTooSmall),
        ] {
            assert_eq!(extrude_rgba8(src,w,h,g,&mut out), Err(expected));
            assert_eq!(out, [42;16]);
        }
    }
}
