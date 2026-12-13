//! Turning the piece model: single turns against known stickers, and the
//! group laws that any correct cube must obey.

mod common;

use std::collections::HashSet;

use common::{Rng, SCRAMBLE, SCRAMBLED, SUPERFLIP, moves, scrambled};
use cube_core::{CubieCube, Face, FaceletCube, Move, Turn, invert_moves};

fn turn(cube: CubieCube, s: &str) -> CubieCube {
    cube.apply_all(&moves(s))
}

/// Number of repetitions of `s` until the cube is solved again.
fn order(s: &str) -> usize {
    let sequence = moves(s);
    let mut cube = CubieCube::SOLVED;
    for n in 1..=2000 {
        cube = cube.apply_all(&sequence);
        if cube.is_solved() {
            return n;
        }
    }
    panic!("{s} did not return to solved within 2000 repetitions");
}

#[test]
fn solved_cube_is_solved_and_every_move_changes_it() {
    assert!(CubieCube::SOLVED.is_solved());
    assert!(CubieCube::SOLVED.apply_all(&[]).is_solved());
    for m in Move::ALL {
        assert!(!CubieCube::SOLVED.apply(m).is_solved(), "{m}");
    }
}

#[test]
fn the_solved_cube_shows_solved_stickers() {
    assert_eq!(FaceletCube::from(CubieCube::SOLVED), FaceletCube::SOLVED);
}

#[test]
fn quarter_turns_match_the_net() {
    let expected = [
        (
            "U",
            "UUUUUUUUUBBBRRRRRRRRRFFFFFFDDDDDDDDDFFFLLLLLLLLLBBBBBB",
        ),
        (
            "R",
            "UUFUUFUUFRRRRRRRRRFFDFFDFFDDDBDDBDDBLLLLLLLLLUBBUBBUBB",
        ),
        (
            "F",
            "UUUUUULLLURRURRURRFFFFFFFFFRRRDDDDDDLLDLLDLLDBBBBBBBBB",
        ),
        (
            "D",
            "UUUUUUUUURRRRRRFFFFFFFFFLLLDDDDDDDDDLLLLLLBBBBBBBBBRRR",
        ),
        (
            "L",
            "BUUBUUBUURRRRRRRRRUFFUFFUFFFDDFDDFDDLLLLLLLLLBBDBBDBBD",
        ),
        (
            "B",
            "RRRUUUUUURRDRRDRRDFFFFFFFFFDDDDDDLLLULLULLULLBBBBBBBBB",
        ),
    ];
    for (m, stickers) in expected {
        assert_eq!(FaceletCube::from(scrambled(m)).to_string(), stickers, "{m}");
    }
}

#[test]
fn half_and_counter_turns_are_repeated_quarter_turns() {
    let start = scrambled(SCRAMBLE);
    for face in Face::ALL {
        let quarter = Move::new(face, Turn::Cw);
        let twice = start.apply(quarter).apply(quarter);
        let thrice = twice.apply(quarter);
        assert_eq!(start.apply(Move::new(face, Turn::Half)), twice, "{face}2");
        assert_eq!(start.apply(Move::new(face, Turn::Ccw)), thrice, "{face}'");
        assert_eq!(thrice.apply(quarter), start, "{face} four times");
    }
}

#[test]
fn a_move_and_its_inverse_cancel() {
    let start = scrambled(SCRAMBLE);
    for m in Move::ALL {
        assert_ne!(start.apply(m), start, "{m}");
        assert_eq!(start.apply(m).apply(m.inverse()), start, "{m}");
    }
}

#[test]
fn apply_does_not_touch_the_original() {
    let start = scrambled(SCRAMBLE);
    let copy = start;
    let _next = start.apply(Move::ALL[3]);
    assert_eq!(start, copy);
}

#[test]
fn opposite_faces_commute_and_neighbours_do_not() {
    let start = scrambled(SCRAMBLE);
    assert_eq!(turn(start, "U D"), turn(start, "D U"));
    assert_eq!(turn(start, "R L'"), turn(start, "L' R"));
    assert_eq!(turn(start, "F2 B"), turn(start, "B F2"));
    assert_ne!(turn(start, "U R"), turn(start, "R U"));
    assert_ne!(turn(start, "F L"), turn(start, "L F"));
}

#[test]
fn a_known_scramble_shows_the_known_stickers() {
    let cube = scrambled(SCRAMBLE);
    assert_eq!(FaceletCube::from(cube).to_string(), SCRAMBLED);
    let short = scrambled("R U R' U'");
    assert_eq!(
        FaceletCube::from(short).to_string(),
        "UULUUFUUFRRUBRRURRFFDFFUFFFDDRDDDDDDBLLLLLLLLBRRBBBBBB"
    );
}

#[test]
fn sequences_have_their_known_orders() {
    assert_eq!(order("R"), 4);
    assert_eq!(order("R2"), 2);
    assert_eq!(order("R U R' U'"), 6);
    assert_eq!(order("R U"), 105);
    // The largest order any sequence can have.
    assert_eq!(order("R U2 D' B D'"), 1260);
}

#[test]
fn a_scramble_is_undone_by_its_inverse() {
    let mut rng = Rng::new();
    for _ in 0..100 {
        let sequence = rng.scramble(30);
        let cube = CubieCube::SOLVED.apply_all(&sequence);
        assert!(cube.apply_all(&invert_moves(&sequence)).is_solved());
    }
}

#[test]
fn equal_states_are_equal_and_hash_equal() {
    let a = scrambled("R2 L2 U D'");
    let b = scrambled("L2 R2 D' U");
    assert_eq!(a, b);
    let set: HashSet<CubieCube> = [a, b, CubieCube::SOLVED].into_iter().collect();
    assert_eq!(set.len(), 2);
}

#[test]
fn superflip_flips_every_edge_and_nothing_else() {
    let cube = scrambled(SUPERFLIP);
    assert_eq!(
        FaceletCube::from(cube).to_string(),
        "UBULURUFURURFRBRDRFUFLFRFDFDFDLDRDBDLULBLFLDLBUBRBLBDB"
    );
    assert!(turn(cube, SUPERFLIP).is_solved());
    // The superflip is the one scramble that commutes with every move.
    for m in Move::ALL {
        assert_eq!(
            cube.apply(m),
            CubieCube::SOLVED.apply(m).apply_all(&moves(SUPERFLIP))
        );
    }
}

#[test]
fn turned_cubes_keep_centres_and_nine_stickers_per_colour() {
    let mut rng = Rng::new();
    for _ in 0..50 {
        let stickers = FaceletCube::from(CubieCube::SOLVED.apply_all(&rng.scramble(25)));
        for face in Face::ALL {
            assert_eq!(stickers.face(face)[4], face);
            let count = stickers.to_string().matches(&face.to_string()).count();
            assert_eq!(count, 9);
        }
    }
}
