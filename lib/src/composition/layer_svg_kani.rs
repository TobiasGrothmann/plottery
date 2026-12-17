use super::*;

/// Kani does not get through the formatting code behind `write!`, so the proof covers the arithmetic before it.
fn no_write(_: &mut dyn std::fmt::Write, _: std::fmt::Arguments<'_>) -> std::fmt::Result {
    Ok(())
}

/// Any number is taken apart into whole and fraction without a panic, also an infinite one or NaN.
#[kani::proof]
#[kani::stub(std::fmt::write, no_write)]
#[kani::unwind(4)]
fn push_mm_takes_any_number() {
    let mut out = String::new();
    push_mm(&mut out, kani::any());
}
