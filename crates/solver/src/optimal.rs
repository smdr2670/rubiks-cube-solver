//! Exhaustive search: try every sequence of one move, then of two, and so on.

use cube_core::{CubieCube, Move};

use crate::sequence::is_redundant;

/// Looks for a solution of exactly `remaining` more moves. On success `moves`
/// has them appended; otherwise it is left as it was.
fn solve(cube: CubieCube, remaining: usize, moves: &mut Vec<Move>) -> bool {
    if remaining == 0 {
        return cube.is_solved();
    }

    let last_move = moves.last().copied();
    for next_move in Move::ALL {
        if !is_redundant(last_move, next_move) {
            moves.push(next_move);
            // Apply only the single move and pass the new state by value
            if solve(cube.apply(next_move), remaining - 1, moves) {
                return true;
            }
            moves.pop();
        }
    }

    false
}

/// The shortest solution of `cube`, or `None` if it needs more than
/// `max_depth` moves.
///
/// Every extra move multiplies the work by about 13, so this is practical up
/// to seven moves or so. [`Solver`](crate::Solver) handles everything else.
#[must_use]
pub fn solve_optimal(cube: CubieCube, max_depth: usize) -> Option<Vec<Move>> {
    // Shortest first: a search that goes straight to `max_depth` returns the
    // first solution it meets, which need not be the shortest.
    let mut moves: Vec<Move> = Vec::new();
    (0..=max_depth)
        .any(|depth| solve(cube, depth, &mut moves))
        .then_some(moves)
}
