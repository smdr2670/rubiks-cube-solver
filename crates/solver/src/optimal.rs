//! Exhaustive search: try every sequence of one move, then of two, and so on.

use cube_core::{CubieCube, Move};

use crate::sequence::is_redundant;

fn solve(cube: CubieCube, depth: usize, max_depth: usize, moves: &mut Vec<Move>) -> bool {
    if cube.is_solved() {
        return true;
    }

    if depth >= max_depth {
        return false;
    }

    let last_move = moves.last().copied();
    for next_move in Move::ALL {
        if !is_redundant(last_move, next_move) {
            moves.push(next_move);
            // Apply only the single move and pass the new state by value
            if solve(cube.apply(next_move), depth + 1, max_depth, moves) {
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
    let mut moves: Vec<Move> = Vec::new();
    if solve(cube, 0, max_depth, &mut moves) {
        Some(moves)
    } else {
        None
    }
}
