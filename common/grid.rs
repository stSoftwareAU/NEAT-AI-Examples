//! Steps on a board of cells, for the games that are played on one.

/// A cell, or a way from one cell to another: how far to the right, and how far down.
pub type Cell = [i32; 2];

/// The cell that is one step of `way` from `cell`.
pub fn next(cell: Cell, way: Cell) -> Cell {
    [cell[0] + way[0], cell[1] + way[1]]
}

/// The way to the left of somebody who goes `way`.
pub fn left(way: Cell) -> Cell {
    [way[1], -way[0]]
}

/// The way to the right of somebody who goes `way`.
pub fn right(way: Cell) -> Cell {
    [-way[1], way[0]]
}

/// The way back.
pub fn back(way: Cell) -> Cell {
    way.map(|at| -at)
}

/// How much of the way from `cell` to `goal` is `way`: 1 if all of it is, and below 0 if
/// it leads away. The ways ahead, back, left and right make up the whole.
pub fn along(cell: Cell, goal: Cell, way: Cell) -> f32 {
    let [right, down] = [goal[0] - cell[0], goal[1] - cell[1]];
    let far = (right.abs() + down.abs()).max(1);
    (right * way[0] + down * way[1]) as f32 / far as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Cell = [0, -1];
    const RIGHT: Cell = [1, 0];
    const DOWN: Cell = [0, 1];
    const LEFT: Cell = [-1, 0];

    #[test]
    fn four_turns_go_round() {
        assert_eq!([UP, RIGHT, DOWN, LEFT].map(right), [RIGHT, DOWN, LEFT, UP]);
        assert_eq!([UP, RIGHT, DOWN, LEFT].map(left), [LEFT, UP, RIGHT, DOWN]);
        assert_eq!([UP, RIGHT, DOWN, LEFT].map(back), [DOWN, LEFT, UP, RIGHT]);
        assert_eq!(next([3, 4], UP), [3, 3]);
    }

    #[test]
    fn a_way_has_a_share_of_the_whole() {
        let ways = [UP, RIGHT, DOWN, LEFT].map(|way| along([2, 2], [5, 1], way));
        assert_eq!(ways, [0.25, 0.75, -0.25, -0.75]);
        assert_eq!(along([2, 2], [2, 2], UP), 0.0);
    }
}
