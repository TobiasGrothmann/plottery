use super::*;

/// Any width or glue up to 10 km.
fn any_width() -> f32 {
    let width: f32 = kani::any();
    kani::assume((0.0..=1e6).contains(&width));
    width
}

/// The lines of a greedy wrap are the tokens in order, each in exactly one line, and no line is empty.
#[kani::proof]
#[kani::unwind(5)]
fn lines_cover_every_token_once() {
    // three tokens: more only repeat the step from one token to the next
    let tokens = [
        (any_width(), any_width()),
        (any_width(), any_width()),
        (any_width(), any_width()),
    ];
    let max_width = if kani::any() { Some(any_width()) } else { None };
    let lines = break_lines(&tokens, max_width);
    assert!(!lines.is_empty());
    assert!(lines[0].start == 0 && lines[lines.len() - 1].end == tokens.len());
    for (i, line) in lines.iter().enumerate() {
        assert!(line.start < line.end);
        assert!(i == 0 || line.start == lines[i - 1].end);
    }
    assert!(break_lines(&[], max_width).is_empty());
}

/// Two tokens share a line exactly when they fit with the glue between them, or the second has no width.
/// The width of longer lines is left to tests: Kani does not finish proofs that compare two ways to add up widths.
#[kani::proof]
#[kani::unwind(4)]
fn two_tokens_share_a_line_if_they_fit() {
    let (first, glue, second, max_width) = (any_width(), any_width(), any_width(), any_width());
    let lines = break_lines(&[(first, glue), (second, any_width())], Some(max_width));
    let fits = first + glue + second <= max_width;
    assert_eq!(lines.len() == 1, fits || second == 0.0);
}
