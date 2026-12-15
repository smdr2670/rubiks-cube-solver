//! Solvers for the cube, with no browser dependency.
//!
//! [`solve_optimal`] tries every move sequence, shortest first. It returns
//! the shortest solution there is, but is only practical for cubes a handful
//! of moves from solved.
//!
//! [`Solver`] is a two-phase solver. It solves any cube in milliseconds with
//! a sequence that is usually a few moves longer than the shortest one, and
//! shortens it for as long as it is allowed to keep searching.
//!
//! ```
//! use cube_core::{CubieCube, parse_moves};
//! use solver::Solver;
//!
//! let scramble = parse_moves("D2 L' U2 F R2 B' U F2 D' R' B2 L U' F' D")?;
//! let cube = CubieCube::SOLVED.apply_all(&scramble);
//!
//! let solver = Solver::new();
//! let solution = solver.solve(cube, 10_000);
//! assert!(cube.apply_all(&solution).is_solved());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Those two are all an application needs. The parts the two-phase solver is
//! built from are public as well, so that they can be tested and explored on
//! their own: [`coord`] turns aspects of a cube into numbers, [`tables`]
//! looks up what moves do to those numbers, and [`sequence`] says which moves
//! are worth trying after which.

pub mod coord;
pub mod sequence;
pub mod tables;

mod optimal;
mod two_phase;

pub use optimal::solve_optimal;
pub use two_phase::Solver;
