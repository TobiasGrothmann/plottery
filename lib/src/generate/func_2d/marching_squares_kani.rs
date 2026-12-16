use super::*;

/// Corner bits at the two ends of each side, indexed by `B`, `R`, `T`, `L`.
const SIDE_ENDS: [(usize, usize); 4] = [(1, 2), (2, 4), (4, 8), (8, 1)];

/// How many segment ends of `pairs` lie on `side`.
fn ends_on(pairs: &[[usize; 2]], side: usize) -> usize {
    pairs.iter().flatten().filter(|&&end| end == side).count()
}

/// In all 16 cases, and both ways to cut a saddle, a side holds one segment end if its corners
/// are on different sides of the level and none otherwise.
#[kani::proof]
#[kani::unwind(6)]
fn cases_connect_exactly_the_crossed_sides() {
    let (case, side): (usize, usize) = (kani::any(), kani::any());
    kani::assume(case < 16 && side < 4);
    let (a, b) = SIDE_ENDS[side];
    let crossed = (case & a != 0) != (case & b != 0);

    assert_eq!(ends_on(CASES[case], side), usize::from(crossed));
    if case == 5 || case == 10 {
        assert_eq!(ends_on(SADDLE_FLIPPED, side), usize::from(crossed));
    }
}
