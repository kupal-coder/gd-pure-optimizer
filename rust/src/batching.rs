//! Order-preserving draw planner for an experimental renderer.
//! This module does not inspect GD objects, own GL state, or issue draw calls.

/// Caller-provided state identifiers must change whenever ANY draw state changes
/// (including texture contents/lifetime, program uniforms, target, blend,
/// viewport, scissor, stencil, depth, vertex layout and sampler state).
/// A command with unknown state must be marked `isolated`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draw {
    pub state_id: u64,
    pub item_count: u32,
    pub isolated: u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Batch {
    pub first_draw: usize,
    pub draw_count: usize,
    pub item_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanError {
    ZeroLimit,
    EmptyDraw,
    OversizedDraw,
    OutputTooSmall,
}

/// Generate consecutive, bounded batches with no sorting and no allocation.
/// Isolated draws are emitted alone, including when their state IDs match.
/// Output is not modified on validation or capacity failure.
pub fn plan(draws: &[Draw], limit: u32, output: &mut [Batch]) -> Result<usize, PlanError> {
    if limit == 0 { return Err(PlanError::ZeroLimit); }
    for draw in draws {
        if draw.item_count == 0 { return Err(PlanError::EmptyDraw); }
        if draw.item_count > limit { return Err(PlanError::OversizedDraw); }
    }
    let mut needed = 0usize;
    let mut first = 0usize;
    while first < draws.len() {
        needed += 1;
        first = next_end(draws, first, limit).0;
    }
    if needed > output.len() { return Err(PlanError::OutputTooSmall); }
    first = 0;
    let mut written = 0;
    while first < draws.len() {
        let (end, count) = next_end(draws, first, limit);
        output[written] = Batch { first_draw: first, draw_count: end - first, item_count: count };
        first = end;
        written += 1;
    }
    Ok(written)
}

fn next_end(draws: &[Draw], first: usize, limit: u32) -> (usize, u32) {
    let head = draws[first];
    let mut end = first + 1;
    let mut count = head.item_count;
    while head.isolated == 0 && end < draws.len() {
        let next = draws[end];
        if next.isolated != 0 || next.state_id != head.state_id || next.item_count > limit - count {
            break;
        }
        count += next.item_count;
        end += 1;
    }
    (end, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(state_id: u64, item_count: u32, isolated: bool) -> Draw {
        Draw { state_id, item_count, isolated: u8::from(isolated) }
    }
    #[test]
    fn preserves_order_and_separates_state_and_barriers() {
        let input = [d(1, 2, false), d(1, 3, false), d(2, 1, false),
                     d(1, 1, true), d(1, 1, false)];
        let mut out = [Batch::default(); 5];
        assert_eq!(plan(&input, 10, &mut out), Ok(4));
        assert_eq!(&out[..4], &[
            Batch { first_draw: 0, draw_count: 2, item_count: 5 },
            Batch { first_draw: 2, draw_count: 1, item_count: 1 },
            Batch { first_draw: 3, draw_count: 1, item_count: 1 },
            Batch { first_draw: 4, draw_count: 1, item_count: 1 },
        ]);
    }
    #[test]
    fn capacity_and_extreme_counts_do_not_overflow() {
        let mut out = [Batch::default(); 3];
        assert_eq!(plan(&[d(1, u32::MAX, false), d(1, 1, false)], u32::MAX, &mut out), Ok(2));
        assert_eq!(out[0].item_count, u32::MAX);
        assert_eq!(out[1].item_count, 1);
        assert_eq!(plan(&[d(1, 5, false), d(1, 5, false), d(1, 1, false)], 10, &mut out), Ok(2));
        assert_eq!(out[0].draw_count, 2);
    }
    #[test]
    fn errors_do_not_change_output() {
        let marker = Batch { first_draw: 91, draw_count: 92, item_count: 93 };
        for (draws, limit, expected) in [
            (vec![d(1, 1, false)], 0, PlanError::ZeroLimit),
            (vec![d(1, 0, false)], 2, PlanError::EmptyDraw),
            (vec![d(1, 3, false)], 2, PlanError::OversizedDraw),
            (vec![d(1, 1, false), d(2, 1, false)], 2, PlanError::OutputTooSmall),
        ] {
            let mut out = [marker];
            assert_eq!(plan(&draws, limit, &mut out), Err(expected));
            assert_eq!(out, [marker]);
        }
        assert_eq!(plan(&[], 1, &mut []), Ok(0));
    }
    #[test]
    fn generated_plans_cover_input_exactly() {
        for n in 0..80 {
            let input: Vec<_> = (0..n).map(|i| d((i / 4 % 3) as u64, (i % 3 + 1) as u32, i % 11 == 0)).collect();
            let mut out = vec![Batch::default(); n];
            let count = plan(&input, 7, &mut out).unwrap();
            let mut cursor = 0;
            for b in &out[..count] {
                assert_eq!(b.first_draw, cursor);
                assert!(b.draw_count > 0 && b.item_count <= 7);
                let group = &input[cursor..cursor + b.draw_count];
                assert_eq!(b.item_count, group.iter().map(|x| x.item_count).sum());
                assert!(group.iter().all(|x| x.state_id == group[0].state_id));
                assert!(group.len() == 1 || group.iter().all(|x| x.isolated == 0));
                cursor += b.draw_count;
            }
            assert_eq!(cursor, n);
        }
    }
}
