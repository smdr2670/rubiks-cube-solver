//! The lookup tables: move tables against turning real cubes, and the shape
//! and depth of the pruning tables.

mod common;

use std::sync::LazyLock;

use common::Rng;
use cube_core::{CubieCube, Move};
use solver::coord::{CORNER_PERM, Coordinate, FLIP, SLICE, SLICE_PERM, TWIST, UD_EDGE_PERM};
use solver::tables::{MoveTable, PHASE1_MOVES, PHASE2_MOVES, PruningTable};

static PHASE1: LazyLock<[(Coordinate, MoveTable); 3]> = LazyLock::new(|| {
    [TWIST, FLIP, SLICE].map(|coordinate| (coordinate, MoveTable::build(coordinate, &PHASE1_MOVES)))
});

static PHASE2: LazyLock<[(Coordinate, MoveTable); 3]> = LazyLock::new(|| {
    [CORNER_PERM, UD_EDGE_PERM, SLICE_PERM]
        .map(|coordinate| (coordinate, MoveTable::build(coordinate, &PHASE2_MOVES)))
});

/// The largest distance in the table and how many pairs are 0 or 1 away.
fn profile(table: &PruningTable, rows: usize, columns: usize) -> (usize, usize, usize) {
    let all = (0..rows).flat_map(|a| (0..columns).map(move |b| (a, b)));
    all.fold((0, 0, 0), |(deepest, zeros, ones), (a, b)| {
        let distance = table.distance(a, b);
        (
            deepest.max(distance),
            zeros + usize::from(distance == 0),
            ones + usize::from(distance == 1),
        )
    })
}

/// Whether the distance changes by at most one with every move, as a
/// distance must.
fn is_smooth(table: &PruningTable, first: &MoveTable, second: &MoveTable) -> bool {
    (0..first.size()).all(|a| {
        (0..second.size()).all(|b| {
            (0..first.moves()).all(|number| {
                let there = table.distance(first.next(a, number), second.next(b, number));
                table.distance(a, b).abs_diff(there) <= 1
            })
        })
    })
}

#[test]
fn phase_2_moves_are_the_ones_that_stay_in_the_subgroup() {
    let stays = |m: &Move| {
        let cube = CubieCube::SOLVED.apply(*m);
        (TWIST.of(&cube), FLIP.of(&cube), SLICE.of(&cube)) == (0, 0, 0)
    };
    let staying: Vec<Move> = Move::ALL.into_iter().filter(stays).collect();
    assert_eq!(staying, PHASE2_MOVES);
}

#[test]
fn move_tables_have_one_row_per_value() {
    let sizes = [2187, 2048, 495];
    for ((_, table), size) in PHASE1.iter().zip(sizes) {
        assert_eq!((table.size(), table.moves()), (size, 18));
    }
    let sizes = [40320, 40320, 24];
    for ((_, table), size) in PHASE2.iter().zip(sizes) {
        assert_eq!((table.size(), table.moves()), (size, 10));
    }
}

#[test]
fn phase_1_tables_agree_with_turning_the_cube() {
    let mut rng = Rng::new();
    for _ in 0..300 {
        let cube = rng.cube(40);
        for (coordinate, table) in PHASE1.iter() {
            for (number, &m) in PHASE1_MOVES.iter().enumerate() {
                let expected = coordinate.of(&cube.apply(m));
                assert_eq!(table.next(coordinate.of(&cube), number), expected, "{m}");
            }
        }
    }
}

#[test]
fn phase_2_tables_agree_with_turning_the_cube() {
    let mut rng = Rng::new();
    for _ in 0..300 {
        let cube = rng.cube_from(&PHASE2_MOVES, 40);
        for (coordinate, table) in PHASE2.iter() {
            for (number, &m) in PHASE2_MOVES.iter().enumerate() {
                let expected = coordinate.of(&cube.apply(m));
                assert_eq!(table.next(coordinate.of(&cube), number), expected, "{m}");
            }
        }
    }
}

#[test]
fn every_move_permutes_the_values_of_a_coordinate() {
    for (_, table) in PHASE1.iter().chain(PHASE2.iter()) {
        for number in 0..table.moves() {
            let mut reached = vec![false; table.size()];
            for coordinate in 0..table.size() {
                reached[table.next(coordinate, number)] = true;
            }
            assert!(reached.into_iter().all(|reached| reached));
        }
    }
}

#[test]
fn twist_and_slice_are_at_most_9_moves_from_the_subgroup() {
    let (twist, slice) = (&PHASE1[0].1, &PHASE1[2].1);
    let table = PruningTable::build(twist, slice);
    assert_eq!(profile(&table, TWIST.size(), SLICE.size()), (9, 1, 4));
    assert!(is_smooth(&table, twist, slice));
}

#[test]
fn flip_and_slice_are_at_most_9_moves_from_the_subgroup() {
    let (flip, slice) = (&PHASE1[1].1, &PHASE1[2].1);
    let table = PruningTable::build(flip, slice);
    assert_eq!(profile(&table, FLIP.size(), SLICE.size()), (9, 1, 4));
    assert!(is_smooth(&table, flip, slice));
}

#[test]
fn corners_and_slice_order_are_at_most_14_moves_from_solved() {
    let (corners, slice) = (&PHASE2[0].1, &PHASE2[2].1);
    let table = PruningTable::build(corners, slice);
    assert_eq!(
        profile(&table, CORNER_PERM.size(), SLICE_PERM.size()),
        (14, 1, 10)
    );
    assert!(is_smooth(&table, corners, slice));
}

#[test]
fn ud_edges_and_slice_order_are_at_most_12_moves_from_solved() {
    let (edges, slice) = (&PHASE2[1].1, &PHASE2[2].1);
    let table = PruningTable::build(edges, slice);
    assert_eq!(
        profile(&table, UD_EDGE_PERM.size(), SLICE_PERM.size()),
        (12, 1, 10)
    );
    assert!(is_smooth(&table, edges, slice));
}
