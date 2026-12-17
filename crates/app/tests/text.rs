//! The words the page uses for colours, moves and problems.

use std::collections::HashSet;

use app::editor::Problem;
use app::text::{colour, describe_length, describe_move, describe_problem};
use cube_core::{CubeError, Face, Move};

#[test]
fn colours_follow_the_usual_scheme() {
    let names = Face::ALL.map(colour);
    assert_eq!(names, ["white", "red", "green", "yellow", "orange", "blue"]);
}

#[test]
fn moves_are_described_by_face_and_direction() {
    let describe = |s: &str| describe_move(s.parse().expect("test move must parse"));
    assert_eq!(describe("U"), "upper face clockwise");
    assert_eq!(describe("R'"), "right face counter-clockwise");
    assert_eq!(describe("D2"), "lower face half a turn");
    let all: HashSet<String> = Move::ALL.into_iter().map(describe_move).collect();
    assert_eq!(all.len(), 18);
}

#[test]
fn solutions_are_described_by_their_length() {
    assert_eq!(describe_length(0), "This cube is solved already.");
    assert_eq!(describe_length(1), "Solved in 1 move.");
    assert_eq!(describe_length(20), "Solved in 20 moves.");
}

#[test]
fn problems_name_numbers_and_colours() {
    let describe = describe_problem;
    assert_eq!(describe(Problem::Unpainted(1)), "1 sticker left to paint.");
    assert_eq!(
        describe(Problem::Unpainted(48)),
        "48 stickers left to paint."
    );
    let count = CubeError::ColourCount {
        colour: Face::L,
        count: 10,
    };
    assert_eq!(
        describe(Problem::Impossible(count)),
        "There are 10 orange stickers instead of 9."
    );
}
