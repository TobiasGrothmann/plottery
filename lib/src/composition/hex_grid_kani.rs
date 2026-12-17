use super::*;

/// A cell has six different neighbors, and is the neighbor of each of them in the opposite direction.
#[kani::proof]
#[kani::unwind(8)]
fn neighbors_are_distinct_and_mutual() {
    let grid = HexGrid::new(Rect::new(V2::zero(), V2::xy(1.0)), 1.0);
    let axial = V2i::new(kani::any(), kani::any());
    // away from the ends of `i32`, where a neighbor would overflow
    let safe = i32::MIN + 2..i32::MAX - 1;
    kani::assume(safe.contains(&axial.x) && safe.contains(&axial.y));
    let neighbors = grid.neighbors(axial);
    for (i, neighbor) in neighbors.iter().enumerate() {
        assert!(*neighbor != axial);
        assert!(neighbors[..i].iter().all(|other| other != neighbor));
        assert!(grid.neighbors(*neighbor)[(i + 3) % 6] == axial);
    }
}
