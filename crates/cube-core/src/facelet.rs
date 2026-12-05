//! The cube as 54 coloured stickers: what the camera sees and what the UI
//! paints. It can hold any colouring, including impossible ones.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use crate::face::Face;

/// The 54 stickers of a cube, six faces of nine.
///
/// The cube is held still, so the centres never move and a colour is named
/// after the face whose centre shows it. Unfolded, with each face's stickers
/// numbered in reading order:
///
/// ```text
///              +----------+
///              | U1 U2 U3 |
///              | U4 U5 U6 |
///              | U7 U8 U9 |
///   +----------+----------+----------+----------+
///   | L1 L2 L3 | F1 F2 F3 | R1 R2 R3 | B1 B2 B3 |
///   | L4 L5 L6 | F4 F5 F6 | R4 R5 R6 | B4 B5 B6 |
///   | L7 L8 L9 | F7 F8 F9 | R7 R8 R9 | B7 B8 B9 |
///   +----------+----------+----------+----------+
///              | D1 D2 D3 |
///              | D4 D5 D6 |
///              | D7 D8 D9 |
///              +----------+
/// ```
///
/// As text, a cube is the 54 face letters in the order U1..U9, R1..R9,
/// F1..F9, D1..D9, L1..L9, B1..B9. In code the indices are zero-based, so U9
/// is `cube.face(Face::U)[8]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FaceletCube {
    faces: [[Face; 9]; 6],
}

impl FaceletCube {
    /// Every face shows its own colour.
    pub const SOLVED: FaceletCube = FaceletCube {
        faces: [
            [Face::U; 9],
            [Face::R; 9],
            [Face::F; 9],
            [Face::D; 9],
            [Face::L; 9],
            [Face::B; 9],
        ],
    };

    /// Builds a cube from six faces in [`Face::ALL`] order, each with its
    /// nine stickers in reading order. Nothing is checked.
    #[must_use]
    pub const fn new(faces: [[Face; 9]; 6]) -> FaceletCube {
        FaceletCube { faces }
    }

    /// The nine stickers of one face in reading order.
    #[must_use]
    pub fn face(&self, face: Face) -> &[Face; 9] {
        &self.faces[face as usize]
    }

    /// Mutable access to the nine stickers of one face.
    pub fn face_mut(&mut self, face: Face) -> &mut [Face; 9] {
        &mut self.faces[face as usize]
    }

    /// All 54 stickers in text order.
    pub(crate) fn stickers(&self) -> impl Iterator<Item = Face> {
        self.faces.as_flattened().iter().copied()
    }
}

/// Prints the 54 face letters.
impl fmt::Display for FaceletCube {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.stickers()
            .try_for_each(|sticker| write!(f, "{sticker}"))
    }
}

/// Why a sticker string did not parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseFaceletError {
    /// The string has this many characters instead of 54.
    Length(usize),
    /// The character at this zero-based index is not one of `URFDLB`.
    UnknownFace { index: usize, ch: char },
}

impl fmt::Display for ParseFaceletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseFaceletError::Length(len) => write!(f, "expected 54 stickers, found {len}"),
            ParseFaceletError::UnknownFace { index, ch } => {
                write!(f, "unknown face {ch:?} at sticker {index}")
            }
        }
    }
}

impl Error for ParseFaceletError {}

/// Parses exactly what `Display` prints. Whether the colouring is a possible
/// cube is not checked here; that is what converting to a
/// [`CubieCube`](crate::CubieCube) does.
impl FromStr for FaceletCube {
    type Err = ParseFaceletError;

    fn from_str(s: &str) -> Result<FaceletCube, ParseFaceletError> {
        // Characters, not bytes: a stray non-ASCII character must be reported
        // as an unknown face at its position, not as a wrong length.
        let count = s.chars().count();
        if count != 54 {
            return Err(ParseFaceletError::Length(count));
        }

        let mut faces = [[Face::U; 9]; 6];
        for (index, ch) in s.chars().enumerate() {
            faces[index / 9][index % 9] =
                Face::try_from(ch).map_err(|_| ParseFaceletError::UnknownFace { index, ch })?;
        }
        Ok(FaceletCube { faces })
    }
}
