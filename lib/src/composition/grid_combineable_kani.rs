use super::*;
use crate::V2;

const COLS: usize = 2;
const ROWS: usize = 2;

/// A small grid: larger ones only repeat the cases.
fn grid() -> GridCombineable {
    let bounds = Rect::new(V2::zero(), V2::new(COLS as f32, ROWS as f32));
    Grid::new(bounds, COLS, ROWS, 0.0).to_combineable()
}

/// Any area, also one that does not fit.
fn any_area() -> (usize, usize, usize, usize) {
    let area: (usize, usize, usize, usize) = kani::any();
    kani::assume(area.0 <= COLS && area.1 <= ROWS && area.2 <= COLS + 1 && area.3 <= ROWS + 1);
    area
}

/// An area without cells, of width or height 0, is an error like every other area that can't be merged.
/// That merged areas never overlap and that `reset_cell` undoes a merge is left to tests: Kani does not finish those.
#[kani::proof]
#[kani::unwind(4)]
fn merging_an_empty_area_is_an_error() {
    let mut grid = grid();
    let (x, y, width, height) = any_area();
    kani::assume(width == 0 || height == 0);
    assert!(grid.set_size(x, y, width, height).is_err());
}
