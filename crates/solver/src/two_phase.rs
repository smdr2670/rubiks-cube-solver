//! The two-phase solver.
//!
//! Phase 1 brings the cube into the subgroup of states that the moves
//! U, D, R2, L2, F2 and B2 can solve. Phase 2 solves it with those moves.
//! Each phase only has to look at a small part of the cube, which is what
//! makes the search fast.
//!
//! One call of [`Solver::solve`] runs like this:
//!
//! 1. Read twist, flip and slice off the cube.
//! 2. Phase 1: try every sequence of 0 moves, then 1, then 2, that brings
//!    all three to 0. Positions are three numbers, moves are table lookups,
//!    and branches that cannot finish in time are dropped.
//! 3. For each such sequence, turn the real cube once and read the three
//!    phase-2 coordinates off it.
//! 4. Phase 2: the same kind of search with the ten subgroup moves, limited
//!    to what would beat the best solution so far.
//! 5. Keep the shortest solution, and go on until the effort is spent or
//!    nothing shorter can exist.

use std::ops::ControlFlow;

use cube_core::{CubieCube, Move};

use crate::coord;
use crate::sequence::is_redundant;
use crate::tables::{MoveTable, PHASE1_MOVES, PHASE2_MOVES, PruningTable};

/// The longest second phase the search accepts.
///
/// Every first phase can be completed, but some need up to 18 more moves,
/// and a long second phase is slow to find and makes a long solution. It
/// pays to give up on such a first phase and try the next one. Lower values
/// give shorter solutions and longer searches.
const PHASE2_LIMIT: usize = 11;

/// A two-phase solver and its lookup tables.
///
/// Building the tables takes a moment, so build one solver and keep it.
pub struct Solver {
    // What the 18 moves do to each phase-1 coordinate.
    twist: MoveTable,
    flip: MoveTable,
    slice: MoveTable,
    // What the 10 subgroup moves do to each phase-2 coordinate.
    corner_perm: MoveTable,
    ud_edge_perm: MoveTable,
    slice_perm: MoveTable,
    // Lower bounds for phase 1: moves needed to reach the subgroup.
    twist_slice: PruningTable,
    flip_slice: PruningTable,
    // Lower bounds for phase 2: moves needed to solve the cube.
    corner_slice: PruningTable,
    ud_edge_slice: PruningTable,
}

/// Where a cube is in phase 1.
#[derive(Clone, Copy)]
struct Phase1 {
    twist: usize,
    flip: usize,
    slice: usize,
}

/// Where a cube of the subgroup is in phase 2.
#[derive(Clone, Copy)]
struct Phase2 {
    corners: usize,
    ud_edges: usize,
    slice: usize,
}

/// Why a search gave up on the branch it was in.
enum StopReason {
    /// It found a solution and recorded it.
    Solved,
    /// It has a solution and has used up its effort.
    OutOfEffort,
}

impl Solver {
    /// Builds the lookup tables.
    #[must_use]
    pub fn new() -> Solver {
        let twist = MoveTable::build(coord::TWIST, &PHASE1_MOVES);
        let flip = MoveTable::build(coord::FLIP, &PHASE1_MOVES);
        let slice = MoveTable::build(coord::SLICE, &PHASE1_MOVES);
        let corner_perm = MoveTable::build(coord::CORNER_PERM, &PHASE2_MOVES);
        let ud_edge_perm = MoveTable::build(coord::UD_EDGE_PERM, &PHASE2_MOVES);
        let slice_perm = MoveTable::build(coord::SLICE_PERM, &PHASE2_MOVES);
        Solver {
            twist_slice: PruningTable::build(&twist, &slice),
            flip_slice: PruningTable::build(&flip, &slice),
            corner_slice: PruningTable::build(&corner_perm, &slice_perm),
            ud_edge_slice: PruningTable::build(&ud_edge_perm, &slice_perm),
            twist,
            flip,
            slice,
            corner_perm,
            ud_edge_perm,
            slice_perm,
        }
    }

    /// A sequence of moves that solves `cube`.
    ///
    /// The search always runs until it has a solution, which takes
    /// milliseconds. It then visits up to `effort` more positions to look for
    /// a shorter one, and stops early once it knows that none exists. The
    /// same cube and effort always give the same solution, and more effort
    /// never gives a longer one.
    #[must_use]
    pub fn solve(&self, cube: CubieCube, effort: u64) -> Vec<Move> {
        let mut search = Search {
            tables: self,
            cube,
            effort,
            path: Vec::new(),
            best: None,
        };
        let start = Phase1 {
            twist: coord::TWIST.of(&cube),
            flip: coord::FLIP.of(&cube),
            slice: coord::SLICE.of(&cube),
        };

        // Try every first phase of `depth` moves, then of one more. Shorter
        // first phases come first because they leave room for phase 2.
        let mut depth = 0;
        loop {
            let out_of_effort = search.phase1(start, depth).is_break();
            match search.best {
                // A shorter solution would need a longer first phase than
                // the ones tried so far, and that leaves no room for it.
                Some(best) if out_of_effort || depth + 1 >= best.len() => return best,
                _ => depth += 1,
            }
        }
    }

    /// A lower bound on the moves needed to reach the subgroup: each table
    /// knows two of the three coordinates, and the larger answer counts.
    fn phase1_distance(&self, at: Phase1) -> usize {
        let twist = self.twist_slice.distance(at.twist, at.slice);
        let flip = self.flip_slice.distance(at.flip, at.slice);
        twist.max(flip)
    }

    /// A lower bound on the moves needed to solve a cube of the subgroup.
    fn phase2_distance(&self, at: Phase2) -> usize {
        let corners = self.corner_slice.distance(at.corners, at.slice);
        let edges = self.ud_edge_slice.distance(at.ud_edges, at.slice);
        corners.max(edges)
    }
}

impl Default for Solver {
    fn default() -> Solver {
        Solver::new()
    }
}

/// The state of one call of [`Solver::solve`].
struct Search<'a> {
    tables: &'a Solver,
    /// The cube to solve.
    cube: CubieCube,
    /// Number of positions the search may still visit once it has a solution.
    effort: u64,
    /// The moves from `cube` to the position the search is at.
    path: Vec<Move>,
    /// The shortest solution found so far.
    best: Option<Vec<Move>>,
}

impl Search<'_> {
    /// Tries every way to reach the subgroup in exactly `remaining` more
    /// moves, and hands each one to phase 2.
    fn phase1(&mut self, at: Phase1, remaining: usize) -> ControlFlow<StopReason> {
        if self.tables.phase1_distance(at) > remaining {
            return ControlFlow::Continue(());
        }
        // No moves left and the bound is 0: the cube is in the subgroup.
        if remaining == 0 {
            return self.finish();
        }
        let tables = self.tables;
        for (number, &m) in PHASE1_MOVES.iter().enumerate() {
            let next = Phase1 {
                twist: tables.twist.next(at.twist, number),
                flip: tables.flip.next(at.flip, number),
                slice: tables.slice.next(at.slice, number),
            };
            self.step(m, |search| search.phase1(next, remaining - 1))?;
        }
        ControlFlow::Continue(())
    }

    /// Completes the phase-1 solution in `path` with the shortest phase 2
    /// that beats the best solution so far, if there is one.
    fn finish(&mut self) -> ControlFlow<StopReason> {
        // Only a solution shorter than the best one is of interest, which
        // caps the moves phase 2 may add to this first phase.
        let limit = match &self.best {
            Some(best) if best.len() <= self.path.len() => return ControlFlow::Continue(()),
            Some(best) => (best.len() - self.path.len() - 1).min(PHASE2_LIMIT),
            None => PHASE2_LIMIT,
        };
        // Phase 1 does not track the order of the pieces, so the real cube
        // is turned here, once per first phase.
        let cube = self.cube.apply_all(&self.path);
        let start = Phase2 {
            corners: coord::CORNER_PERM.of(&cube),
            ud_edges: coord::UD_EDGE_PERM.of(&cube),
            slice: coord::SLICE_PERM.of(&cube),
        };
        // Shortest first, starting at the bound: the first hit is the
        // shortest way to finish this first phase.
        for depth in self.tables.phase2_distance(start)..=limit {
            match self.phase2(start, depth) {
                ControlFlow::Continue(()) => {}
                ControlFlow::Break(StopReason::Solved) => break,
                out_of_effort @ ControlFlow::Break(StopReason::OutOfEffort) => {
                    return out_of_effort;
                }
            }
        }
        ControlFlow::Continue(())
    }

    /// Looks for a way to solve a cube of the subgroup in exactly `remaining`
    /// more moves, and records the first one as the best solution.
    fn phase2(&mut self, at: Phase2, remaining: usize) -> ControlFlow<StopReason> {
        if self.tables.phase2_distance(at) > remaining {
            return ControlFlow::Continue(());
        }
        // No moves left and the bound is 0: solved. `path` holds the moves
        // of both phases at this point, so this is where it is recorded.
        if remaining == 0 {
            self.best = Some(self.path.clone());
            return ControlFlow::Break(StopReason::Solved);
        }
        let tables = self.tables;
        for (number, &m) in PHASE2_MOVES.iter().enumerate() {
            let next = Phase2 {
                corners: tables.corner_perm.next(at.corners, number),
                ud_edges: tables.ud_edge_perm.next(at.ud_edges, number),
                slice: tables.slice_perm.next(at.slice, number),
            };
            self.step(m, |search| search.phase2(next, remaining - 1))?;
        }
        ControlFlow::Continue(())
    }

    /// Makes move `m`, searches on with `then`, and takes the move back.
    fn step(
        &mut self,
        m: Move,
        then: impl FnOnce(&mut Self) -> ControlFlow<StopReason>,
    ) -> ControlFlow<StopReason> {
        if is_redundant(self.path.last().copied(), m) {
            return ControlFlow::Continue(());
        }
        // Effort is only spent on improving a solution, never on finding
        // the first one.
        if self.best.is_some() {
            if self.effort == 0 {
                return ControlFlow::Break(StopReason::OutOfEffort);
            }
            self.effort -= 1;
        }
        self.path.push(m);
        let flow = then(self);
        // Taken back before an early exit is passed on, so `path` is always
        // the way to the position the search is at.
        self.path.pop();
        flow
    }
}
