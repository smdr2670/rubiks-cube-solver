//! Lookup tables: what a move does to a coordinate, and how many moves a
//! pair of coordinates is away from solved.
//!
//! Both kinds are filled by a breadth-first walk that starts at the solved
//! cube, so they are built from real cubes and real turns and need no second
//! description of what a turn does.
//!
//! During a search they replace the cube: making a move is one
//! [`MoveTable::next`] per coordinate, and a [`PruningTable::distance`] says
//! whether the position can still be finished in the moves that are left.

use std::collections::VecDeque;

use cube_core::{CubieCube, Face, Move, Turn};

use crate::coord::Coordinate;

/// The moves phase 1 may use: all of them.
pub const PHASE1_MOVES: [Move; 18] = Move::ALL;

/// The moves phase 2 may use: the ones that keep twist, flip and slice at 0.
pub const PHASE2_MOVES: [Move; 10] = [
    Move::new(Face::U, Turn::Cw),
    Move::new(Face::U, Turn::Half),
    Move::new(Face::U, Turn::Ccw),
    Move::new(Face::R, Turn::Half),
    Move::new(Face::F, Turn::Half),
    Move::new(Face::D, Turn::Cw),
    Move::new(Face::D, Turn::Half),
    Move::new(Face::D, Turn::Ccw),
    Move::new(Face::L, Turn::Half),
    Move::new(Face::B, Turn::Half),
];

/// What each move of a fixed list does to one coordinate.
///
/// One row per coordinate value, one column per move. For twist, row 0 holds
/// 0 under U (no corner gets twisted) and 1494 under R.
pub struct MoveTable {
    /// Number of moves, which is the length of one row.
    moves: usize,
    /// Row `c` holds the coordinate after each move, starting from `c`.
    ///
    /// The rows lie one after another in a flat array, so row `c` starts at
    /// index `c * moves`. With 4 moves it would look like this:
    ///
    /// ```text
    /// row          move 0  move 1  move 2  move 3   starts at
    /// 0 (solved)        0       2       1       0   0 * 4 = 0
    /// 1                 2       0       0       1   1 * 4 = 4
    /// 2                 1       1       2       0   2 * 4 = 8
    /// ```
    next: Vec<u16>,
}

impl MoveTable {
    /// Builds the table that says what each of `moves` does to `coordinate`.
    ///
    /// Walks outwards from the solved cube with `moves`, keeping one cube per
    /// coordinate value, and records where every move leads. This only works
    /// for a coordinate whose value after a move depends on nothing but its
    /// value before, which is what makes it a coordinate. For the three
    /// permutation coordinates that holds with [`PHASE2_MOVES`] only.
    #[must_use]
    pub fn build(coordinate: Coordinate, moves: &[Move]) -> MoveTable {
        let mut next = vec![0; coordinate.size() * moves.len()];
        let mut seen = vec![false; coordinate.size()];
        let mut queue = VecDeque::from([CubieCube::SOLVED]);
        seen[coordinate.of(&CubieCube::SOLVED)] = true;

        // Every coordinate value enters the queue once, represented by the
        // first cube found that has it, and its row is filled when that cube
        // is taken out again.
        while let Some(cube) = queue.pop_front() {
            let row = coordinate.of(&cube) * moves.len();
            for (number, &m) in moves.iter().enumerate() {
                let turned = cube.apply(m);
                let to = coordinate.of(&turned);
                // Every coordinate has fewer than 2^16 values.
                #[allow(clippy::cast_possible_truncation)]
                {
                    next[row + number] = to as u16;
                }
                if !seen[to] {
                    seen[to] = true;
                    queue.push_back(turned); // Nex tstarting coordinate => "row x, column 0"
                }
            }
        }
        MoveTable {
            moves: moves.len(),
            next,
        }
    }

    /// Number of values of the coordinate.
    #[must_use]
    pub fn size(&self) -> usize {
        self.next.len() / self.moves
    }

    /// Number of moves in the list the table was built for.
    #[must_use]
    pub fn moves(&self) -> usize {
        self.moves
    }

    /// The coordinate after move number `number` of the list, starting from
    /// `coordinate`.
    #[must_use]
    pub fn next(&self, coordinate: usize, number: usize) -> usize {
        usize::from(self.next[coordinate * self.moves + number])
    }
}

/// For every pair of values of two coordinates, the number of moves needed to
/// bring both to 0 at once.
///
/// The real cube needs at least that many, because solving it solves these
/// two coordinates as well. That makes the table a lower bound the search can
/// prune with. It is often too low, since it ignores the rest of the cube,
/// but never too high, so pruning with it cannot lose a solution.
pub struct PruningTable {
    /// Number of values of the second coordinate.
    columns: usize,
    distance: Vec<u8>,
}

impl PruningTable {
    /// Builds the table for two coordinates from their move tables.
    ///
    /// # Panics
    ///
    /// If the two tables were built for lists of different length. They must
    /// be for the same list of moves, or the pairs would not move together.
    #[must_use]
    pub fn build(first: &MoveTable, second: &MoveTable) -> PruningTable {
        const UNSEEN: u8 = u8::MAX;
        assert_eq!(
            first.moves(),
            second.moves(),
            "both tables must be for the same list of moves"
        );
        let columns = second.size();
        let mut distance = vec![UNSEEN; first.size() * columns];
        let mut queue = VecDeque::from([(0, 0)]);
        distance[0] = 0;

        // Breadth first means nearest first: the first time a pair is
        // reached is along a shortest way, so its distance is final.
        while let Some((a, b)) = queue.pop_front() {
            let here = distance[a * columns + b];
            for number in 0..first.moves() {
                let (a, b) = (first.next(a, number), second.next(b, number));
                let there = &mut distance[a * columns + b];
                if *there == UNSEEN {
                    *there = here + 1;
                    queue.push_back((a, b));
                }
            }
        }
        PruningTable { columns, distance }
    }

    /// The number of moves needed to bring both coordinates to 0.
    #[must_use]
    pub fn distance(&self, first: usize, second: usize) -> usize {
        usize::from(self.distance[first * self.columns + second])
    }
}
