//! Stickers to pieces: every way a colouring can fail to be a real cube, and
//! the states that look suspicious but are legal.

mod common;

use std::collections::HashSet;

use common::{Rng, SCRAMBLE, SCRAMBLED, SUPERFLIP, assert_error, facelets, scrambled};
use cube_core::Face::{self, B, D, F, L, R, U};
use cube_core::{CubeError, CubieCube, FaceletCube};

fn check(cube: FaceletCube) -> Result<CubieCube, CubeError> {
    CubieCube::try_from(cube)
}

/// Exchanges two stickers.
fn swap(cube: &mut FaceletCube, (face_a, a): (Face, usize), (face_b, b): (Face, usize)) {
    let sticker_a = cube.face(face_a)[a];
    let sticker_b = cube.face(face_b)[b];
    cube.face_mut(face_a)[a] = sticker_b;
    cube.face_mut(face_b)[b] = sticker_a;
}

/// Slot URF shows the UFL piece and slot DLF shows the DFR piece. Every
/// colour still appears nine times and every slot shows a real corner.
fn duplicate_two_corners(cube: &mut FaceletCube) {
    cube.face_mut(R)[0] = F;
    cube.face_mut(F)[2] = L;
    cube.face_mut(L)[8] = F;
    cube.face_mut(F)[6] = R;
}

/// Exchanges the pieces in slots URF and UBR.
fn swap_two_corners(cube: &mut FaceletCube) {
    cube.face_mut(R)[0] = B;
    cube.face_mut(F)[2] = R;
    cube.face_mut(B)[0] = R;
    cube.face_mut(R)[2] = F;
}

#[test]
fn solved_stickers_give_the_solved_cube() {
    assert_eq!(check(FaceletCube::SOLVED), Ok(CubieCube::SOLVED));
}

#[test]
fn known_stickers_give_the_known_scramble() {
    assert_eq!(check(facelets(SCRAMBLED)), Ok(scrambled(SCRAMBLE)));
}

#[test]
fn round_trip_for_random_scrambles() {
    let mut rng = Rng::new();
    for _ in 0..200 {
        let cube = CubieCube::SOLVED.apply_all(&rng.scramble(30));
        assert_eq!(check(FaceletCube::from(cube)), Ok(cube));
    }
}

#[test]
fn a_wrong_centre_is_rejected() {
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (U, 4), (D, 4));
    assert!(matches!(check(cube), Err(CubeError::Centre(U | D))));

    // The F centre exchanged with an R sticker: every colour still appears
    // nine times.
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (F, 4), (R, 3));
    assert_eq!(check(cube), Err(CubeError::Centre(F)));
}

#[test]
fn a_colour_must_appear_nine_times() {
    let mut cube = FaceletCube::SOLVED;
    cube.face_mut(U)[8] = R;
    let too_few = CubeError::ColourCount {
        colour: U,
        count: 8,
    };
    let too_many = CubeError::ColourCount {
        colour: R,
        count: 10,
    };
    let err = check(cube).unwrap_err();
    assert!(err == too_few || err == too_many, "{err:?}");

    let all_up = facelets(&"U".repeat(54));
    assert!(matches!(
        check(all_up),
        Err(CubeError::Centre(_) | CubeError::ColourCount { .. })
    ));
}

#[test]
fn a_mirrored_corner_is_not_a_corner() {
    // Exchange the U sticker of URF with the D sticker of DFR: both slots
    // now show the right three colours for a real corner, in the wrong
    // rotational order.
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (U, 8), (D, 2));
    assert_eq!(check(cube), Err(CubeError::InvalidCorner));
}

#[test]
fn an_edge_with_one_colour_twice_is_not_an_edge() {
    // U8 <-> F8: slot UF shows F/F, slot DF shows D/U.
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (U, 7), (F, 7));
    assert_eq!(check(cube), Err(CubeError::InvalidEdge));
}

#[test]
fn the_same_corner_twice_is_rejected() {
    let mut cube = FaceletCube::SOLVED;
    duplicate_two_corners(&mut cube);
    assert_eq!(check(cube), Err(CubeError::DuplicateCorner));
}

#[test]
fn the_same_edge_twice_is_rejected() {
    // F2 <-> R8: slot UF shows the UR piece, slot DR shows the DF piece.
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (F, 1), (R, 7));
    assert_eq!(check(cube), Err(CubeError::DuplicateEdge));
}

#[test]
fn an_impossible_piece_is_reported_before_a_duplicate() {
    // Duplicate corners in the first slots, a mirrored corner (U1 <-> D7) in
    // later ones. `CubeError` lists `InvalidCorner` first.
    let mut cube = FaceletCube::SOLVED;
    duplicate_two_corners(&mut cube);
    swap(&mut cube, (U, 0), (D, 6));
    assert_eq!(check(cube), Err(CubeError::InvalidCorner));

    // The same for edges: a duplicate in slots UF and DR, an impossible edge
    // (B4 <-> L4) in slots BL and BR.
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (F, 1), (R, 7));
    swap(&mut cube, (B, 3), (L, 3));
    assert_eq!(check(cube), Err(CubeError::InvalidEdge));
}

#[test]
fn a_single_twisted_corner_is_rejected() {
    let mut cube = FaceletCube::SOLVED;
    cube.face_mut(U)[8] = R;
    cube.face_mut(R)[0] = F;
    cube.face_mut(F)[2] = U;
    assert_eq!(check(cube), Err(CubeError::CornerTwist));

    // The same on a scrambled cube: rotate the three stickers of slot DBL.
    let mut cube = facelets(SCRAMBLED);
    let (d7, b9, l7) = (cube.face(D)[6], cube.face(B)[8], cube.face(L)[6]);
    cube.face_mut(D)[6] = b9;
    cube.face_mut(B)[8] = l7;
    cube.face_mut(L)[6] = d7;
    assert_eq!(check(cube), Err(CubeError::CornerTwist));
}

#[test]
fn a_single_flipped_edge_is_rejected() {
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (U, 7), (F, 1));
    assert_eq!(check(cube), Err(CubeError::EdgeFlip));

    let mut cube = facelets(SCRAMBLED);
    swap(&mut cube, (B, 3), (R, 5));
    assert_eq!(check(cube), Err(CubeError::EdgeFlip));
}

#[test]
fn two_swapped_pieces_are_rejected() {
    // Edges UR and UF exchanged.
    let mut cube = FaceletCube::SOLVED;
    swap(&mut cube, (R, 1), (F, 1));
    assert_eq!(check(cube), Err(CubeError::Parity));

    let mut cube = FaceletCube::SOLVED;
    swap_two_corners(&mut cube);
    assert_eq!(check(cube), Err(CubeError::Parity));
}

#[test]
fn two_opposite_corner_twists_are_legal() {
    // URF twisted one way, UFL the other.
    let mut stickers = FaceletCube::SOLVED;
    stickers.face_mut(U)[8] = R;
    stickers.face_mut(R)[0] = F;
    stickers.face_mut(F)[2] = U;
    stickers.face_mut(U)[6] = L;
    stickers.face_mut(F)[0] = U;
    stickers.face_mut(L)[2] = F;
    let cube = check(stickers).expect("two opposite twists are reachable");
    assert!(!cube.is_solved());
    assert_eq!(FaceletCube::from(cube), stickers);
}

#[test]
fn two_flipped_edges_are_legal() {
    let mut stickers = FaceletCube::SOLVED;
    swap(&mut stickers, (U, 7), (F, 1));
    swap(&mut stickers, (D, 7), (B, 7));
    let cube = check(stickers).expect("two flips are reachable");
    assert!(!cube.is_solved());
    assert_eq!(FaceletCube::from(cube), stickers);
}

#[test]
fn an_edge_swap_plus_a_corner_swap_is_legal() {
    let mut stickers = FaceletCube::SOLVED;
    swap(&mut stickers, (R, 1), (F, 1));
    swap_two_corners(&mut stickers);
    let cube = check(stickers).expect("two swaps are reachable");
    assert!(!cube.is_solved());
    assert_eq!(FaceletCube::from(cube), stickers);
}

#[test]
fn all_edges_flipped_is_the_superflip() {
    let edge_slots = [
        ((U, 5), (R, 1)),
        ((U, 7), (F, 1)),
        ((U, 3), (L, 1)),
        ((U, 1), (B, 1)),
        ((D, 5), (R, 7)),
        ((D, 1), (F, 7)),
        ((D, 3), (L, 7)),
        ((D, 7), (B, 7)),
        ((F, 5), (R, 3)),
        ((F, 3), (L, 5)),
        ((B, 5), (L, 3)),
        ((B, 3), (R, 5)),
    ];
    let mut stickers = FaceletCube::SOLVED;
    for (a, b) in edge_slots {
        swap(&mut stickers, a, b);
    }
    assert_eq!(check(stickers), Ok(scrambled(SUPERFLIP)));
}

#[test]
fn cube_error_is_a_real_error_with_distinct_messages() {
    assert_error::<CubeError>();
    let all = [
        CubeError::Centre(U),
        CubeError::ColourCount {
            colour: R,
            count: 10,
        },
        CubeError::InvalidCorner,
        CubeError::DuplicateCorner,
        CubeError::InvalidEdge,
        CubeError::DuplicateEdge,
        CubeError::CornerTwist,
        CubeError::EdgeFlip,
        CubeError::Parity,
    ];
    let messages: HashSet<String> = all.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), all.len());
    assert!(messages.iter().all(|message| !message.is_empty()));
}
