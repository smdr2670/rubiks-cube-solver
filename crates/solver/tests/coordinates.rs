//! The coordinates: each one against values worked out by hand, its range,
//! and the cubes for which it is 0.

mod common;

use std::collections::HashSet;

use common::{Rng, SUPERFLIP, cube};
use cube_core::{CubieCube, Move};
use solver::coord::{CORNER_PERM, Coordinate, FLIP, SLICE, SLICE_PERM, TWIST, UD_EDGE_PERM};
use solver::tables::PHASE2_MOVES;

const PHASE1: [Coordinate; 3] = [TWIST, FLIP, SLICE];
const PHASE2: [Coordinate; 3] = [CORNER_PERM, UD_EDGE_PERM, SLICE_PERM];

#[test]
fn every_coordinate_of_the_solved_cube_is_zero() {
    for coordinate in PHASE1.into_iter().chain(PHASE2) {
        assert_eq!(coordinate.of(&CubieCube::SOLVED), 0);
    }
}

#[test]
fn twist_reads_the_first_seven_corners_as_base_3() {
    // R twists the corners to [2, 0, 0, 1, 1, 0, 0, 2].
    assert_eq!(TWIST.of(&cube("R")), 2 * 729 + 27 + 9);
    // F twists them to [1, 2, 0, 0, 2, 1, 0, 0].
    assert_eq!(TWIST.of(&cube("F")), 729 + 2 * 243 + 2 * 9 + 3);
    assert_eq!(TWIST.of(&cube("U")), 0);
    assert_eq!(TWIST.of(&cube("R2")), 0);
}

#[test]
fn flip_reads_the_first_eleven_edges_as_base_2() {
    // F flips the edges to [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0].
    assert_eq!(FLIP.of(&cube("F")), 512 + 32 + 4 + 2);
    // B flips them to [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1].
    assert_eq!(FLIP.of(&cube("B")), 128 + 8 + 1);
    assert_eq!(FLIP.of(&cube("R")), 0);
    assert_eq!(FLIP.of(&cube(SUPERFLIP)), FLIP.size() - 1);
}

#[test]
fn slice_ranks_where_the_middle_layer_edges_are() {
    // R leaves them in slots UR, DR, FL and BL (0, 4, 9 and 10).
    assert_eq!(SLICE.of(&cube("R")), 330 + 35 + 1 + 1);
    // F leaves them in slots UF, DF, BL and BR (1, 5, 10 and 11).
    assert_eq!(SLICE.of(&cube("F")), 210 + 20);
    // Their order does not matter, only where they are.
    assert_eq!(SLICE.of(&cube("R2")), 0);
    assert_eq!(SLICE.of(&cube("R2 F2 U D'")), 0);
    // All four in the first four slots is the last set.
    assert_eq!(SLICE.of(&cube("R L D F2 B2")), SLICE.size() - 1);
}

#[test]
fn permutation_coordinates_rank_the_order_of_the_pieces() {
    // U leaves the corners as [UBR, URF, UFL, ULB, ..]: the first is
    // larger than three later ones, and nothing else is out of order.
    assert_eq!(CORNER_PERM.of(&cube("U")), 3 * 5040);
    assert_eq!(UD_EDGE_PERM.of(&cube("U")), 3 * 5040);
    assert_eq!(SLICE_PERM.of(&cube("U")), 0);
    // D leaves [.., DLF, DBL, DRB, DFR]: three pieces precede a smaller
    // one, each by one place.
    assert_eq!(CORNER_PERM.of(&cube("D")), 6 + 2 + 1);
    assert_eq!(UD_EDGE_PERM.of(&cube("D")), 6 + 2 + 1);
    // R2 exchanges FR with BR, which leaves [BR, FL, BL, FR], and UR
    // with DR, which leaves [DR, UF, UL, UB, UR, ..].
    assert_eq!(SLICE_PERM.of(&cube("R2")), 3 * 6 + 2 + 1);
    assert_eq!(UD_EDGE_PERM.of(&cube("R2")), 4 * 5040 + 720 + 120 + 24);
}

#[test]
fn coordinates_stay_in_range() {
    let mut rng = Rng::new();
    for _ in 0..500 {
        let cube = rng.cube(40);
        for coordinate in PHASE1.into_iter().chain(PHASE2) {
            assert!(coordinate.of(&cube) < coordinate.size());
        }
    }
}

#[test]
fn phase_1_coordinates_take_every_value() {
    let mut rng = Rng::new();
    let mut cube = CubieCube::SOLVED;
    let mut seen: [HashSet<usize>; 3] = Default::default();
    for _ in 0..200_000 {
        cube = cube.apply(rng.pick(&Move::ALL));
        for (seen, coordinate) in seen.iter_mut().zip(PHASE1) {
            seen.insert(coordinate.of(&cube));
        }
    }
    for (seen, coordinate) in seen.iter().zip(PHASE1) {
        assert_eq!(seen.len(), coordinate.size());
    }
}

#[test]
fn phase_1_coordinates_are_zero_exactly_in_the_subgroup() {
    let mut rng = Rng::new();
    let mut cube = CubieCube::SOLVED;
    for _ in 0..2000 {
        cube = cube.apply(rng.pick(&PHASE2_MOVES));
        assert_eq!(
            (TWIST.of(&cube), FLIP.of(&cube), SLICE.of(&cube)),
            (0, 0, 0)
        );
    }
    for quarter_turn in ["R", "R'", "F", "F'", "L", "L'", "B", "B'"] {
        let left = cube.apply(quarter_turn.parse().expect("test move must parse"));
        assert_ne!(
            (TWIST.of(&left), FLIP.of(&left), SLICE.of(&left)),
            (0, 0, 0)
        );
    }
}

#[test]
fn phase_2_coordinates_identify_a_cube_of_the_subgroup() {
    let mut rng = Rng::new();
    let mut cube = CubieCube::SOLVED;
    for _ in 0..2000 {
        cube = cube.apply(rng.pick(&PHASE2_MOVES));
        let all_zero = PHASE2.iter().all(|coordinate| coordinate.of(&cube) == 0);
        assert_eq!(all_zero, cube.is_solved());
    }
}
