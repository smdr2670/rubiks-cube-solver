//! The exhaustive solver: it finds the shortest solution, or reports that
//! there is none within the allowed length.

mod common;

use common::{Rng, cube, has_mergeable_moves};
use cube_core::{CubieCube, Move, format_moves};
use solver::solve_optimal;

#[test]
fn the_solved_cube_needs_no_moves() {
    assert_eq!(solve_optimal(CubieCube::SOLVED, 0), Some(vec![]));
    assert_eq!(solve_optimal(CubieCube::SOLVED, 5), Some(vec![]));
}

#[test]
fn a_single_move_is_undone_by_its_inverse() {
    for m in Move::ALL {
        let solution = solve_optimal(CubieCube::SOLVED.apply(m), 3);
        assert_eq!(solution, Some(vec![m.inverse()]), "{m}");
    }
}

#[test]
fn the_solution_is_the_shortest_one() {
    let cases = [
        ("R R", 1),
        ("R L R'", 1),
        ("U D U", 2),
        ("R U R' U'", 4),
        ("F R U' F2 D", 5),
        // Eight moves that cancel down to two.
        ("R U F F' U' L R' D", 2),
    ];
    for (scramble, shortest) in cases {
        let cube = cube(scramble);
        let solution = solve_optimal(cube, 5).expect("solvable within 5 moves");
        assert!(cube.apply_all(&solution).is_solved(), "{scramble}");
        assert_eq!(solution.len(), shortest, "{scramble}");
    }
}

#[test]
fn a_longer_solution_that_is_tried_first_does_not_win() {
    // Six times "B2 U2" changes nothing. So this cube is solved by its own
    // five moves, and also by the seven moves "U2 B2 U2 B2 U2 B2 U2", which
    // a search that goes deep before it goes wide meets first.
    let cube = cube("B2 U2 B2 U2 B2");
    assert!(
        cube.apply_all(&common::moves("U2 B2 U2 B2 U2 B2 U2"))
            .is_solved()
    );

    let solution = solve_optimal(cube, 7).expect("solvable within 7 moves");
    assert!(cube.apply_all(&solution).is_solved());
    assert_eq!(solution.len(), 5, "{}", format_moves(&solution));
}

#[test]
fn a_cube_that_needs_more_moves_than_allowed_has_no_solution() {
    let cube = cube("R U F");
    assert_eq!(solve_optimal(cube, 0), None);
    assert_eq!(solve_optimal(cube, 2), None);
    assert_eq!(
        solve_optimal(cube, 3).map(|solution| solution.len()),
        Some(3)
    );

    let cube = common::cube("F R U' F2 D");
    assert_eq!(solve_optimal(cube, 4), None);
}

#[test]
fn random_short_scrambles_are_solved_in_no_more_moves_than_they_took() {
    let mut rng = Rng::new();
    for len in (0..=5).cycle().take(30) {
        let scramble = rng.sequence(&Move::ALL, len);
        let cube = CubieCube::SOLVED.apply_all(&scramble);
        let solution = solve_optimal(cube, 5).expect("solvable within 5 moves");
        let (scramble, solution_text) = (format_moves(&scramble), format_moves(&solution));
        assert!(
            cube.apply_all(&solution).is_solved(),
            "{scramble}: {solution_text}"
        );
        assert!(solution.len() <= len, "{scramble}: {solution_text}");
        assert!(
            !has_mergeable_moves(&solution),
            "{scramble}: {solution_text}"
        );
    }
}
