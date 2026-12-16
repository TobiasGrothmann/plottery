use super::*;

/// Far beyond any plot; keeps the `saturating_*` corners at the ends of `i64` out of the proofs.
const MAX_CELL: i64 = 1 << 40;

fn any_cell() -> Cell {
    let cell: Cell = kani::any();
    kani::assume((-MAX_CELL..=MAX_CELL).contains(&cell.0));
    kani::assume((-MAX_CELL..=MAX_CELL).contains(&cell.1));
    cell
}

/// `ring_cells` yields every filled-bounds cell at Chebyshev distance `ring` from `center` once, and no other cell.
#[kani::proof]
#[kani::unwind(7)]
fn ring_cells_is_exactly_the_ring() {
    let mut grid = SpatialGrid::<()>::new(1.0);
    grid.min_cell = any_cell();
    grid.max_cell = any_cell();
    kani::assume(grid.min_cell.0 <= grid.max_cell.0 && grid.min_cell.1 <= grid.max_cell.1);
    let center = any_cell();
    let ring: i64 = kani::any();
    kani::assume((0..=2).contains(&ring));

    // any cell at all, also ones far from the ring
    let cell: Cell = kani::any();
    let distance = (cell.0 as i128 - center.0 as i128)
        .abs()
        .max((cell.1 as i128 - center.1 as i128).abs());
    let in_bounds = (grid.min_cell.0..=grid.max_cell.0).contains(&cell.0)
        && (grid.min_cell.1..=grid.max_cell.1).contains(&cell.1);
    let expected = usize::from(distance == ring as i128 && in_bounds);

    let found = grid.ring_cells(center, ring).filter(|c| *c == cell).count();
    assert_eq!(found, expected);
}
