//! Part A: the six faces. A `Face` doubles as a colour: "the colour U" means
//! the colour of the centre sticker of the U face.

use std::error::Error;
use std::fmt;

/// Up, Right, Front, Down, Left, Back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Face {
    U,
    R,
    F,
    D,
    L,
    B,
}

/// A character that is not one of `URFDLB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownFace(pub char);

impl Face {
    /// All faces in the order U, R, F, D, L, B. Every table in this crate
    /// (sticker strings, move tables) uses this order.
    pub const ALL: [Face; 6] = [Face::U, Face::R, Face::F, Face::D, Face::L, Face::B];

    /// The face on the other side of the cube.
    #[must_use]
    pub const fn opposite(self) -> Face {
        match self {
            Face::U => Face::D,
            Face::R => Face::L,
            Face::F => Face::B,
            Face::D => Face::U,
            Face::L => Face::R,
            Face::B => Face::F,
        }
    }
}

/// Prints the single letter, e.g. `F`.
impl fmt::Display for Face {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Face::U => write!(f, "U"),
            Face::R => write!(f, "R"),
            Face::F => write!(f, "F"),
            Face::D => write!(f, "D"),
            Face::L => write!(f, "L"),
            Face::B => write!(f, "B"),
        }
    }
}

/// Accepts exactly the upper-case letters `URFDLB`.
impl TryFrom<char> for Face {
    type Error = UnknownFace;

    fn try_from(c: char) -> Result<Face, UnknownFace> {
        match c {
            'U' => Ok(Face::U),
            'R' => Ok(Face::R),
            'F' => Ok(Face::F),
            'D' => Ok(Face::D),
            'L' => Ok(Face::L),
            'B' => Ok(Face::B),
            _ => Err(UnknownFace(c)),
        }
    }
}

/// The message must contain the offending character.
impl fmt::Display for UnknownFace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unknown letter '{}'", self.0)
    }
}

impl Error for UnknownFace {}
