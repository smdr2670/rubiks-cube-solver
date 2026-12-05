//! Face turns and move sequences in the usual notation (`R`, `R2`, `R'`).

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

    /// How many clockwise quarter turns add up to this turn.
    pub(crate) const fn quarter_turns(self) -> u8 {
        match self {
            Turn::Cw => 1,
            Turn::Half => 2,
            Turn::Ccw => 3,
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
        Move::new(self.face, self.turn.inverse())
    }
}

/// Prints `R`, `R2` or `R'`.
impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let suffix = match self.turn {
            Turn::Cw => "",
            Turn::Half => "2",
            Turn::Ccw => "'",
        };
        write!(f, "{}{suffix}", self.face)
    }
}

/// Why a single move did not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseMoveError {
    /// The input was the empty string.
    Empty,
    /// The first character is not one of `URFDLB`.
    UnknownFace(char),
    /// The text after the face letter, when it is neither empty, `2` nor `'`.
    BadSuffix(String),
}

impl fmt::Display for ParseMoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("empty move"),
            Self::UnknownFace(c) => write!(f, "unknown face {c:?}, expected one of URFDLB"),
            Self::BadSuffix(s) => write!(f, "unknown turn suffix {s:?}"),
        }
    }
}

impl Error for ParseMoveError {}

/// Parses exactly what `Display` prints. No trimming, no lower case.
impl FromStr for Move {
    type Err = ParseMoveError;

    fn from_str(s: &str) -> Result<Move, ParseMoveError> {
        let mut chars = s.chars();
        let first = chars.next().ok_or(ParseMoveError::Empty)?;
        let face = Face::try_from(first).map_err(|_| ParseMoveError::UnknownFace(first))?;
        let turn = match chars.as_str() {
            "" => Turn::Cw,
            "2" => Turn::Half,
            "'" => Turn::Ccw,
            other => return Err(ParseMoveError::BadSuffix(other.to_owned())),
        };
        Ok(Move::new(face, turn))
    }
}

/// Why a move sequence did not parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseMovesError {
    /// Zero-based index of the offending move in the sequence.
    pub position: usize,
    pub cause: ParseMoveError,
}

/// Says which move is wrong, counting from one. The reason is left to
/// [`source`](Error::source), so that printing the whole chain does not say
/// it twice.
impl fmt::Display for ParseMovesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "move {} is not valid", self.position + 1)
    }
}

impl Error for ParseMovesError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

/// Parses moves separated by any amount of whitespace. An empty or blank
/// string is the empty sequence.
///
/// # Errors
///
/// Returns the position and cause of the first move that does not parse.
pub fn parse_moves(s: &str) -> Result<Vec<Move>, ParseMovesError> {
    s.split_whitespace()
        .enumerate()
        .map(|(position, m)| {
            m.parse()
                .map_err(|cause| ParseMovesError { position, cause })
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
    moves.iter().rev().map(|m| m.inverse()).collect()
}
