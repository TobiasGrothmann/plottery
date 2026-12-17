use super::*;

/// An arc is cut into pieces of at most a quarter turn each, give or take the slack, and into no more pieces than that needs.
#[kani::proof]
fn arc_pieces_are_at_most_a_quarter_turn() {
    let sweep: f32 = kani::any();
    // up to 160 turns
    kani::assume(sweep.abs() <= 1e3);
    let pieces = arc_pieces(sweep);
    let quarter_turns = sweep.abs() / FRAC_PI_2;
    assert!(pieces >= 1);
    assert!(pieces as f32 >= quarter_turns - 1e-4);
    assert!(pieces == 1 || ((pieces - 1) as f32) < quarter_turns);
}
