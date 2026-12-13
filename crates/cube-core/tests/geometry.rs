//! Cross-check against a second, independent model of the cube.
//!
//! The crate turns the cube by permuting pieces with hand-written tables.
//! This file knows nothing about pieces: it places every sticker in space,
//! turns a face by rotating the stickers of that layer about the face's
//! axis, and reads off where they land. If the two models agree on long
//! random sequences, the tables and the sticker numbering are right.
//!
//! Axes: +x points out of R, +y out of U, +z out of F.

mod common;

use common::Rng;
use cube_core::{CubieCube, Face, FaceletCube, Move};

type Vector = [i32; 3];

/// Position and outward normal of sticker `index` (0..9) of `face`.
fn place(face: Face, index: usize) -> (Vector, Vector) {
    // Column and row in the unfolded net, each as -1, 0 or 1.
    const OFFSETS: [i32; 3] = [-1, 0, 1];
    let column = OFFSETS[index % 3];
    let row = OFFSETS[index / 3];
    match face {
        Face::U => ([column, 1, row], [0, 1, 0]),
        Face::D => ([column, -1, -row], [0, -1, 0]),
        Face::F => ([column, -row, 1], [0, 0, 1]),
        Face::B => ([-column, -row, -1], [0, 0, -1]),
        Face::R => ([1, -row, -column], [1, 0, 0]),
        Face::L => ([-1, -row, column], [-1, 0, 0]),
    }
}

/// The sticker at a position, facing a direction.
fn locate(position: Vector, normal: Vector) -> (Face, usize) {
    Face::ALL
        .into_iter()
        .flat_map(|face| (0..9).map(move |index| (face, index)))
        .find(|&(face, index)| place(face, index) == (position, normal))
        .expect("every rotated sticker lands on a sticker")
}

/// A quarter turn about the axis of `face`, clockwise seen from outside.
fn rotate(face: Face, [x, y, z]: Vector) -> Vector {
    match face {
        Face::R => [x, z, -y],
        Face::L => [x, -z, y],
        Face::U => [-z, y, x],
        Face::D => [z, y, -x],
        Face::F => [y, -x, z],
        Face::B => [-y, x, z],
    }
}

/// Whether a position belongs to the layer that turns with `face`.
fn in_layer(face: Face, [x, y, z]: Vector) -> bool {
    match face {
        Face::R => x == 1,
        Face::L => x == -1,
        Face::U => y == 1,
        Face::D => y == -1,
        Face::F => z == 1,
        Face::B => z == -1,
    }
}

fn quarter_turn(cube: &FaceletCube, turning: Face) -> FaceletCube {
    let mut turned = *cube;
    for face in Face::ALL {
        for index in 0..9 {
            let (position, normal) = place(face, index);
            if in_layer(turning, position) {
                let (to_face, to_index) =
                    locate(rotate(turning, position), rotate(turning, normal));
                turned.face_mut(to_face)[to_index] = cube.face(face)[index];
            }
        }
    }
    turned
}

fn apply(cube: &FaceletCube, m: Move) -> FaceletCube {
    let quarter_turns = Move::ALL
        .iter()
        .position(|&candidate| candidate == m)
        .expect("every move is in the table")
        % 3
        + 1;
    (0..quarter_turns).fold(*cube, |cube, _| quarter_turn(&cube, m.face))
}

#[test]
fn stickers_of_a_corner_meet_in_one_point() {
    // URF is U9, R1, F3 and DBL is D7, B9, L7.
    for sticker in [(Face::U, 8), (Face::R, 0), (Face::F, 2)] {
        assert_eq!(place(sticker.0, sticker.1).0, [1, 1, 1]);
    }
    for sticker in [(Face::D, 6), (Face::B, 8), (Face::L, 6)] {
        assert_eq!(place(sticker.0, sticker.1).0, [-1, -1, -1]);
    }
}

#[test]
fn piece_model_agrees_with_geometry_on_random_sequences() {
    let mut rng = Rng::new();
    for _ in 0..200 {
        let mut pieces = CubieCube::SOLVED;
        let mut stickers = FaceletCube::SOLVED;
        for _ in 0..40 {
            let m = rng.random_move();
            pieces = pieces.apply(m);
            stickers = apply(&stickers, m);
            assert_eq!(FaceletCube::from(pieces), stickers, "after {m}");
            assert_eq!(CubieCube::try_from(stickers), Ok(pieces), "after {m}");
        }
    }
}
