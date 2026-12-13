//! The sticker model: text form, access to single faces, and parse errors.

mod common;

use common::{SCRAMBLED, SOLVED, assert_error, facelets};
use cube_core::{Face, FaceletCube, ParseFaceletError};

#[test]
fn solved_prints_as_the_54_letter_string() {
    assert_eq!(FaceletCube::SOLVED.to_string(), SOLVED);
}

#[test]
fn face_returns_the_nine_stickers_of_one_face() {
    use Face::{B, D, F, L, R, U};
    for face in Face::ALL {
        assert_eq!(FaceletCube::SOLVED.face(face), &[face; 9]);
    }
    let cube = facelets(SCRAMBLED);
    assert_eq!(cube.face(U), &[F, U, D, R, U, D, D, B, D]);
    assert_eq!(cube.face(L), &[R, F, B, B, L, F, F, F, U]);
    assert_eq!(cube.face(B), &[B, L, D, B, B, R, R, R, U]);
}

#[test]
fn new_takes_the_faces_in_urfdlb_order_and_is_const() {
    use Face::{B, D, F, L, R, U};
    const CUBE: FaceletCube = FaceletCube::new([[U; 9], [R; 9], [F; 9], [D; 9], [L; 9], [B; 9]]);
    assert_eq!(CUBE, FaceletCube::SOLVED);
    assert_eq!(CUBE.to_string(), SOLVED);
}

#[test]
fn parses_what_it_prints() {
    assert_eq!(SOLVED.parse(), Ok(FaceletCube::SOLVED));
    assert_eq!(facelets(SCRAMBLED).to_string(), SCRAMBLED);
}

#[test]
fn parsing_does_not_judge_solvability() {
    let cube = facelets(&"U".repeat(54));
    for face in Face::ALL {
        assert_eq!(cube.face(face), &[Face::U; 9]);
    }
}

#[test]
fn wrong_length_is_reported_first() {
    let parse = |s: &str| s.parse::<FaceletCube>();
    assert_eq!(parse(""), Err(ParseFaceletError::Length(0)));
    assert_eq!(parse(&SOLVED[..53]), Err(ParseFaceletError::Length(53)));
    assert_eq!(
        parse(&format!("{SOLVED}U")),
        Err(ParseFaceletError::Length(55))
    );
    assert_eq!(parse("x"), Err(ParseFaceletError::Length(1)));
    assert_eq!(
        parse(&format!(" {SOLVED}")),
        Err(ParseFaceletError::Length(55))
    );
}

#[test]
fn unknown_letter_is_reported_with_its_index() {
    let mut text = SOLVED.to_owned();
    text.replace_range(10..11, "x");
    assert_eq!(
        text.parse::<FaceletCube>(),
        Err(ParseFaceletError::UnknownFace { index: 10, ch: 'x' })
    );
}

#[test]
fn length_counts_characters_not_bytes() {
    // 54 characters, but 55 bytes.
    let text = format!("{}é", &SOLVED[..53]);
    assert_eq!(
        text.parse::<FaceletCube>(),
        Err(ParseFaceletError::UnknownFace {
            index: 53, ch: 'é'
        })
    );
}

#[test]
fn face_mut_repaints_single_stickers() {
    let mut cube = FaceletCube::SOLVED;
    cube.face_mut(Face::F)[0] = Face::B;
    cube.face_mut(Face::B)[8] = Face::U;
    let text = cube.to_string();
    assert_eq!(&text[18..19], "B");
    assert_eq!(&text[53..54], "U");
    assert_eq!(text.matches('F').count(), 8);
    assert_ne!(cube, FaceletCube::SOLVED);
}

#[test]
fn parse_error_is_a_real_error() {
    assert_error::<ParseFaceletError>();
    assert!(ParseFaceletError::Length(53).to_string().contains("53"));
    let err = ParseFaceletError::UnknownFace { index: 10, ch: 'x' };
    assert!(err.to_string().contains('x'));
}
