//! Part B: the cube as 54 coloured stickers. This is what the camera sees and
//! what the UI paints. It can hold any colouring, including impossible ones.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use crate::face::Face;

/// 54 stickers. The numbering is in `docs/milestone-02.md`.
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

    /// Builds a cube from six faces in `Face::ALL` order, each with its nine
    /// stickers in reading order. Nothing is checked.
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
}

/// Prints the 54 letters: U1..U9, R1..R9, F1..F9, D1..D9, L1..L9, B1..B9.
impl fmt::Display for FaceletCube {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for face in self.faces {
            for fa in face {
                write!(f, "{}", fa)?;
            }
        }
        Ok(())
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

/// The message must contain the length, or the offending character.
impl fmt::Display for ParseFaceletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseFaceletError::Length(len) => write!(f, "Invalid length {len}"),
            ParseFaceletError::UnknownFace { index, ch } => {
                write!(f, "Invalid char `{ch}` at index {index}")
            }
        }
    }
}

impl Error for ParseFaceletError {}

/// Parses exactly what `Display` prints. The length is checked first. Whether
/// the colouring is a possible cube is not this type's business.
impl FromStr for FaceletCube {
    type Err = ParseFaceletError;

    fn from_str(s: &str) -> Result<FaceletCube, ParseFaceletError> {
        // 1. Validate exact length (54 ASCII characters)
        let count = s.chars().count();
        if count != 54 {
            return Err(ParseFaceletError::Length(count));
        }

        // 2. Parse each character with its index
        let mut flat = [Face::U; 54];
        for (i, ch) in s.chars().enumerate() {
            flat[i] = Face::try_from(ch)
                .map_err(|_| ParseFaceletError::UnknownFace { index: i, ch: ch })?;
        }

        // 3. Reshape into [[Face; 9]; 6] without heap allocation
        let faces = std::array::from_fn(|face_idx| {
            std::array::from_fn(|sticker_idx| flat[face_idx * 9 + sticker_idx])
        });

        Ok(FaceletCube { faces })
    }
}
