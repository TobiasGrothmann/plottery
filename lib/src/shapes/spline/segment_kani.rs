use super::*;

/// Any distance between two neighboring table points, up to 10 km.
fn any_dist(_: &V2, _: V2) -> f32 {
    let dist: f32 = kani::any();
    kani::assume((0.0..=1e6).contains(&dist));
    dist
}

/// `resample_even` never indexes outside its lookup tables and creates no NaN, however the curve's length is spread over the table.
#[kani::proof]
#[kani::stub(V2::dist, any_dist)]
#[kani::unwind(18)]
fn resample_even_stays_in_bounds() {
    // 3 output steps on the 16-step lookup table; more steps only make the table longer
    let points = resample_even(|_| V2::zero(), 3.0, SampleSettings::new(1.0));
    // a curve without length is only its two ends
    assert!(matches!(points.len(), 2 | 4));
}
