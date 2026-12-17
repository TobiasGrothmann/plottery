use super::*;

/// A closed ring crosses every line an even number of times, whatever bands its points are in.
/// `Topology::new` relies on it when it pairs the crossings of a line into segments.
#[kani::proof]
#[kani::unwind(6)]
fn rings_cross_every_line_an_even_number_of_times() {
    // four points: more only make the ring longer, fewer are the case of neighbors in the same band
    let bands: [i32; 4] = kani::any();
    // away from the end of `i32`, where `band + 1` would overflow
    kani::assume(bands.iter().all(|band| *band < i32::MAX));
    let line: i32 = kani::any();
    let crossings = (0..bands.len())
        .filter(|&edge| lines_crossed(bands[edge], bands[(edge + 1) % bands.len()]).contains(&line))
        .count();
    assert!(crossings % 2 == 0);
}
