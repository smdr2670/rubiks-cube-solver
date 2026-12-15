//! The two-phase solver: it solves every cube, quickly, and gets closer to
//! the shortest solution the more effort it is given.

mod common;

use std::sync::LazyLock;

use common::{Rng, SUPERFLIP, cube, has_mergeable_moves, moves};
use cube_core::{CubieCube, Move, format_moves};
use solver::{Solver, solve_optimal};

/// Building the tables takes a moment, so all tests share one solver.
static SOLVER: LazyLock<Solver> = LazyLock::new(Solver::new);

/// Solves `cube` and checks that the result really is a solution.
fn solve(cube: CubieCube, effort: u64) -> Vec<Move> {
    let solution = SOLVER.solve(cube, effort);
    let text = format_moves(&solution);
    assert!(
        cube.apply_all(&solution).is_solved(),
        "not solved by {text}"
    );
    assert!(!has_mergeable_moves(&solution), "mergeable moves in {text}");
    solution
}

#[test]
fn the_solved_cube_needs_no_moves() {
    assert_eq!(solve(CubieCube::SOLVED, 0), vec![]);
    assert_eq!(solve(CubieCube::SOLVED, 10_000), vec![]);
}

#[test]
fn a_single_move_is_undone_by_its_inverse() {
    for m in Move::ALL {
        let solution = solve(CubieCube::SOLVED.apply(m), 1_000);
        assert_eq!(solution, vec![m.inverse()], "{m}");
    }
}

#[test]
fn random_cubes_are_solved_in_about_21_moves() {
    let mut rng = Rng::new();
    let lengths: Vec<usize> = (0..50).map(|_| solve(rng.cube(40), 0).len()).collect();
    assert!(lengths.iter().all(|&len| len <= 25), "{lengths:?}");
    // 22.5 moves on average.
    assert!(
        lengths.iter().sum::<usize>() * 2 <= 45 * lengths.len(),
        "{lengths:?}"
    );
}

#[test]
fn a_cube_close_to_solved_in_the_subgroup_is_solved_without_leaving_it() {
    let subgroup_moves = moves("U U2 U' D D2 D' R2 L2 F2 B2");
    let mut rng = Rng::new();
    for _ in 0..20 {
        let cube = CubieCube::SOLVED.apply_all(&rng.sequence(&subgroup_moves, 8));
        let solution = solve(cube, 0);
        assert!(solution.len() <= 8);
        assert!(solution.iter().all(|m| subgroup_moves.contains(m)));
    }
}

#[test]
fn more_effort_never_gives_a_longer_solution() {
    let mut rng = Rng::new();
    for _ in 0..5 {
        let cube = rng.cube(40);
        let lengths = [0, 1_000, 30_000, 300_000].map(|effort| solve(cube, effort).len());
        assert!(lengths.is_sorted_by(|a, b| a >= b), "{lengths:?}");
    }
}

#[test]
fn the_same_cube_and_effort_give_the_same_solution() {
    let cube = cube(SUPERFLIP);
    assert_eq!(solve(cube, 0), solve(cube, 0));
    assert_eq!(solve(cube, 5_000), solve(cube, 5_000));
}

#[test]
fn short_scrambles_are_solved_with_the_shortest_solution() {
    let mut rng = Rng::new();
    for len in (1..=5).cycle().take(25) {
        let cube = rng.cube(len);
        let shortest = solve_optimal(cube, 5).expect("solvable within 5 moves");
        // The search stops by itself once it knows that nothing shorter
        // exists, which for these cubes is long before the effort runs out.
        assert_eq!(solve(cube, u64::MAX).len(), shortest.len());
    }
}

#[test]
fn the_superflip_is_solved() {
    // Its shortest solution has 20 moves, and no cube needs more.
    let solution = solve(cube(SUPERFLIP), 0);
    assert!((20..=24).contains(&solution.len()), "{}", solution.len());
}
