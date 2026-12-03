//! Part A: face turns and move sequences in the usual notation
//! (`R`, `R2`, `R'`).

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use crate::face::Face;

/// How far a face is turned, seen from outside looking at that face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Turn {
    /// A quarter turn clockwise, written without suffix: `R`.
    Cw,
    /// A half turn: `R2`.
    Half,
    /// A quarter turn counter-clockwise: `R'`.
    Ccw,
}

impl Turn {
    /// `Cw`, `Half`, `Ccw`.
    pub const ALL: [Turn; 3] = [Turn::Cw, Turn::Half, Turn::Ccw];

    /// The turn that undoes this one.
    #[must_use]
    pub const fn inverse(self) -> Turn {
        match self {
            Turn::Cw => Turn::Ccw,
            Turn::Half => Turn::Half,
            Turn::Ccw => Turn::Cw,
        }
    }
}

/// One of the 18 face turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub face: Face,
    pub turn: Turn,
}

impl Move {
    /// All 18 moves, grouped by face in `Face::ALL` order, and within a face
    /// in `Turn::ALL` order: `U U2 U' R R2 R' F ...`. The solver's move tables
    /// will be indexed in this order.
    pub const ALL: [Move; 18] = [
        Move::new(Face::U, Turn::Cw),
        Move::new(Face::U, Turn::Half),
        Move::new(Face::U, Turn::Ccw),
        //
        Move::new(Face::R, Turn::Cw),
        Move::new(Face::R, Turn::Half),
        Move::new(Face::R, Turn::Ccw),
        //
        Move::new(Face::F, Turn::Cw),
        Move::new(Face::F, Turn::Half),
        Move::new(Face::F, Turn::Ccw),
        //
        Move::new(Face::D, Turn::Cw),
        Move::new(Face::D, Turn::Half),
        Move::new(Face::D, Turn::Ccw),
        //
        Move::new(Face::L, Turn::Cw),
        Move::new(Face::L, Turn::Half),
        Move::new(Face::L, Turn::Ccw),
        //
        Move::new(Face::B, Turn::Cw),
        Move::new(Face::B, Turn::Half),
        Move::new(Face::B, Turn::Ccw),
    ];

    #[must_use]
    pub const fn new(face: Face, turn: Turn) -> Move {
        Move { face, turn }
    }

    /// The move that undoes this one.
    #[must_use]
    pub const fn inverse(self) -> Move {
        match self {
            Move {
                face: Face::U,
                turn,
            } => Move::new(Face::U, turn.inverse()),
            Move {
                face: Face::R,
                turn,
            } => Move::new(Face::R, turn.inverse()),
            Move {
                face: Face::F,
                turn,
            } => Move::new(Face::F, turn.inverse()),
            Move {
                face: Face::D,
                turn,
            } => Move::new(Face::D, turn.inverse()),
            Move {
                face: Face::L,
                turn,
            } => Move::new(Face::L, turn.inverse()),
            Move {
                face: Face::B,
                turn,
            } => Move::new(Face::B, turn.inverse()),
        }
    }
}

/// Prints `R`, `R2` or `R'`.
impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Move {
                face,
                turn: Turn::Cw,
            } => write!(f, "{face}"),
            Move {
                face,
                turn: Turn::Half,
            } => write!(f, "{face}2"),
            Move {
                face,
                turn: Turn::Ccw,
            } => write!(f, "{face}'"),
        }
    }
}

/// Why a single move did not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseMoveError {
    /// The input was the empty string.
    Empty,
    /// The first character is not one of `URFDLB`.
    UnknownFace(char),
    /// Everything after the face letter, when it is not ``, `2` or `'`.
    BadSuffix(String),
}

impl fmt::Display for ParseMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "Empty string"),
            Self::UnknownFace(c) => write!(f, "Character {c} is not one of `URFDLB`"),
            Self::BadSuffix(s) => write!(f, "Bad suffix: {s}"),
        }
    }
}

impl Error for ParseMoveError {}

/// Parses exactly what `Display` prints. No trimming, no lower case.
impl FromStr for Move {
    type Err = ParseMoveError;

    fn from_str(s: &str) -> Result<Move, ParseMoveError> {
        let mut chars = s.chars();
        // 1. Parse the first character (Face)
        let first = chars.next().ok_or(ParseMoveError::Empty)?;
        let face = Face::try_from(first).map_err(|_| ParseMoveError::UnknownFace(first))?;

        // 2. Parse the rest of the string (Turn suffix)
        let turn = match chars.as_str() {
            "" => Turn::Cw,
            "'" => Turn::Ccw,
            "2" => Turn::Half,
            other => return Err(ParseMoveError::BadSuffix(other.to_string())),
        };

        Ok(Move { face, turn })
    }
}

/// Why a move sequence did not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseMovesError {
    /// Zero-based index of the offending move in the sequence.
    pub position: usize,
    pub cause: ParseMoveError,
}

/// Says which move is wrong. It does not repeat the cause's message; that is
/// what `source` is for.
impl fmt::Display for ParseMovesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Wrong move on position {}", self.position)
    }
}

impl Error for ParseMovesError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

/// Parses moves separated by any amount of whitespace. An empty or blank
/// string is the empty sequence.
pub fn parse_moves(s: &str) -> Result<Vec<Move>, ParseMovesError> {
    s.split_ascii_whitespace()
        .enumerate()
        .map(|(position, m)| {
            Move::from_str(m.trim()).map_err(|cause| ParseMovesError { position, cause })
        })
        .collect()
}

/// Prints the moves separated by single spaces.
#[must_use]
pub fn format_moves(moves: &[Move]) -> String {
    moves
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The sequence that undoes `moves`.
#[must_use]
pub fn invert_moves(moves: &[Move]) -> Vec<Move> {
    moves
        .iter()
        .map(|m| m.inverse())
        .rev()
        .collect::<Vec<Move>>()
}
