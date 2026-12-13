//! Faces, moves and move sequences: order of the tables, printing, parsing
//! and the errors parsing reports.

mod common;

use std::collections::HashSet;
use std::error::Error;

use common::{SCRAMBLE, assert_error, moves};
use cube_core::{
    Face, Move, ParseMoveError, ParseMovesError, Turn, UnknownFace, format_moves, invert_moves,
    parse_moves,
};

#[test]
fn faces_are_listed_in_urfdlb_order() {
    use Face::{B, D, F, L, R, U};
    assert_eq!(Face::ALL, [U, R, F, D, L, B]);
}

#[test]
fn opposite_faces() {
    assert_eq!(Face::U.opposite(), Face::D);
    assert_eq!(Face::R.opposite(), Face::L);
    assert_eq!(Face::F.opposite(), Face::B);
    for face in Face::ALL {
        assert_ne!(face.opposite(), face);
        assert_eq!(face.opposite().opposite(), face);
    }
}

#[test]
fn face_to_and_from_char() {
    assert_eq!(Face::F.to_string(), "F");
    for (face, letter) in Face::ALL.into_iter().zip("URFDLB".chars()) {
        assert_eq!(face.to_string(), letter.to_string());
        assert_eq!(Face::try_from(letter), Ok(face));
    }
    assert_eq!(Face::try_from('X'), Err(UnknownFace('X')));
    assert_eq!(Face::try_from('u'), Err(UnknownFace('u')));
}

#[test]
fn all_eighteen_moves_in_table_order() {
    assert_eq!(Move::ALL.len(), 18);
    assert_eq!(Move::ALL[0], Move::new(Face::U, Turn::Cw));
    assert_eq!(Move::ALL[1], Move::new(Face::U, Turn::Half));
    assert_eq!(Move::ALL[2], Move::new(Face::U, Turn::Ccw));
    assert_eq!(Move::ALL[5], Move::new(Face::R, Turn::Ccw));
    assert_eq!(Move::ALL[9], Move::new(Face::D, Turn::Cw));
    assert_eq!(Move::ALL[17], Move::new(Face::B, Turn::Ccw));
    let distinct: HashSet<Move> = Move::ALL.into_iter().collect();
    assert_eq!(distinct.len(), 18);
}

#[test]
fn moves_are_usable_in_const_context() {
    const LAST: Move = Move::ALL[17];
    const BACK: Move = LAST.inverse();
    assert_eq!(BACK, Move::new(Face::B, Turn::Cw));
}

#[test]
fn move_display() {
    assert_eq!(Move::new(Face::R, Turn::Cw).to_string(), "R");
    assert_eq!(Move::new(Face::R, Turn::Half).to_string(), "R2");
    assert_eq!(Move::new(Face::R, Turn::Ccw).to_string(), "R'");
    assert_eq!(Move::new(Face::B, Turn::Ccw).to_string(), "B'");
}

#[test]
fn move_parses_what_it_prints() {
    for m in Move::ALL {
        assert_eq!(m.to_string().parse(), Ok(m));
    }
}

#[test]
fn move_parse_errors_are_precise() {
    let parse = |s: &str| s.parse::<Move>();
    let bad_suffix = |s: &str| Err(ParseMoveError::BadSuffix(s.to_owned()));
    assert_eq!(parse(""), Err(ParseMoveError::Empty));
    assert_eq!(parse("X"), Err(ParseMoveError::UnknownFace('X')));
    assert_eq!(parse("r"), Err(ParseMoveError::UnknownFace('r')));
    assert_eq!(parse(" R"), Err(ParseMoveError::UnknownFace(' ')));
    assert_eq!(parse("R3"), bad_suffix("3"));
    assert_eq!(parse("R2'"), bad_suffix("2'"));
    assert_eq!(parse("RU"), bad_suffix("U"));
    assert_eq!(parse("R "), bad_suffix(" "));
}

#[test]
fn inverse_of_turns_and_moves() {
    assert_eq!(Turn::Cw.inverse(), Turn::Ccw);
    assert_eq!(Turn::Half.inverse(), Turn::Half);
    assert_eq!(Turn::Ccw.inverse(), Turn::Cw);
    for m in Move::ALL {
        assert_eq!(m.inverse().face, m.face);
        assert_eq!(m.inverse().turn, m.turn.inverse());
        assert_eq!(m.inverse().inverse(), m);
    }
}

#[test]
fn parse_moves_splits_on_any_whitespace() {
    let expected = vec![
        Move::new(Face::R, Turn::Cw),
        Move::new(Face::U, Turn::Half),
        Move::new(Face::F, Turn::Ccw),
    ];
    assert_eq!(parse_moves("R U2 F'"), Ok(expected.clone()));
    // Sequences pasted from web pages often carry non-breaking spaces.
    assert_eq!(parse_moves("R\u{a0}U2\u{2003}F'"), Ok(expected.clone()));
    assert_eq!(parse_moves("  R\tU2\n F'  "), Ok(expected));
    assert_eq!(parse_moves(""), Ok(vec![]));
    assert_eq!(parse_moves("   "), Ok(vec![]));
}

#[test]
fn parse_moves_reports_which_move_failed_and_why() {
    let err = parse_moves("R U X2 F").unwrap_err();
    assert_eq!(err.position, 2);
    assert_eq!(err.cause, ParseMoveError::UnknownFace('X'));

    let err = parse_moves("R2' U").unwrap_err();
    assert_eq!(
        err,
        ParseMovesError {
            position: 0,
            cause: ParseMoveError::BadSuffix("2'".to_owned()),
        }
    );
}

#[test]
fn parse_moves_error_chains_to_its_cause() {
    let err = parse_moves("R U X2 F").unwrap_err();
    let source = err.source().expect("the cause must be the source");
    assert_eq!(source.to_string(), err.cause.to_string());
    // The outer message must not repeat the cause, or printing the chain
    // would say it twice.
    assert_ne!(err.to_string(), source.to_string());
    assert_ne!(err.to_string(), "");
}

#[test]
fn format_moves_joins_with_single_spaces() {
    assert_eq!(format_moves(&moves(" R  U2\tF' ")), "R U2 F'");
    assert_eq!(format_moves(&moves("B")), "B");
    assert_eq!(format_moves(&[]), "");
    assert_eq!(format_moves(&moves(SCRAMBLE)), SCRAMBLE);
}

#[test]
fn invert_moves_reverses_and_inverts() {
    assert_eq!(format_moves(&invert_moves(&moves("R U2 F'"))), "F U2 R'");
    assert_eq!(invert_moves(&[]), vec![]);
    let sequence = moves(SCRAMBLE);
    assert_eq!(invert_moves(&invert_moves(&sequence)), sequence);
}

#[test]
fn parse_errors_are_real_errors() {
    assert_error::<UnknownFace>();
    assert_error::<ParseMoveError>();
    assert_error::<ParseMovesError>();
    for err in [
        ParseMoveError::Empty,
        ParseMoveError::UnknownFace('X'),
        ParseMoveError::BadSuffix("3".to_owned()),
    ] {
        assert_ne!(err.to_string(), "");
    }
    assert!(UnknownFace('X').to_string().contains('X'));
}
