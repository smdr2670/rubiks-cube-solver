//! What the page calls things. The model names colours and turns by face
//! letters; a person holding a cube sees white, red and green.

use cube_core::{CubeError, Face, Move, Turn};

use crate::editor::Problem;

/// The colour of a face's centre in the usual colour scheme.
#[must_use]
pub const fn colour(face: Face) -> &'static str {
    match face {
        Face::U => "white",
        Face::R => "green",
        Face::F => "orange",
        Face::D => "yellow",
        Face::L => "blue",
        Face::B => "red",
    }
}

/// A move in words, such as "right face counter-clockwise".
#[must_use]
pub fn describe_move(m: Move) -> String {
    let face = match m.face {
        Face::U => "upper",
        Face::R => "right",
        Face::F => "front",
        Face::D => "lower",
        Face::L => "left",
        Face::B => "back",
    };
    let turn = match m.turn {
        Turn::Cw => "clockwise",
        Turn::Half => "half a turn",
        Turn::Ccw => "counter-clockwise",
    };
    format!("{face} face {turn}")
}

/// How long a solution is.
#[must_use]
pub fn describe_length(moves: usize) -> String {
    match moves {
        0 => "This cube is solved already.".to_owned(),
        1 => "Solved in 1 move.".to_owned(),
        _ => format!("Solved in {moves} moves."),
    }
}

/// What is wrong with the painted cube, and what to look for.
#[must_use]
pub fn describe_problem(problem: Problem) -> String {
    let text = match problem {
        Problem::Unpainted(1) => "1 sticker left to paint.",
        Problem::Unpainted(count) => return format!("{count} stickers left to paint."),
        Problem::Impossible(CubeError::ColourCount { colour: c, count }) => {
            return format!("There are {count} {} stickers instead of 9.", colour(c));
        }
        Problem::Impossible(CubeError::Centre(face)) => {
            return format!("The {} centre has the wrong colour.", colour(face));
        }
        Problem::Impossible(CubeError::InvalidCorner) => {
            "One corner has colours that never meet on a cube."
        }
        Problem::Impossible(CubeError::DuplicateCorner) => "The same corner appears twice.",
        Problem::Impossible(CubeError::InvalidEdge) => {
            "One edge has colours that never meet on a cube."
        }
        Problem::Impossible(CubeError::DuplicateEdge) => "The same edge appears twice.",
        Problem::Impossible(CubeError::CornerTwist) => {
            "No turns lead to this cube: a corner seems to be twisted in place."
        }
        Problem::Impossible(CubeError::EdgeFlip) => {
            "No turns lead to this cube: an edge seems to be flipped in place."
        }
        Problem::Impossible(CubeError::Parity) => {
            "No turns lead to this cube: two pieces seem to be exchanged."
        }
    };
    text.to_owned()
}
