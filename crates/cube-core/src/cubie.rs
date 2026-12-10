//! The cube as 8 corner pieces and 12 edge pieces: the model that turns act
//! on and that the solver searches.
//!
//! A *slot* is a place on the cube and a *piece* is the cubie currently
//! sitting in one. Both are named by the faces they touch, so the piece `URF`
//! is at home in the slot `URF`.

use std::array;
use std::error::Error;
use std::fmt;

use crate::face::Face::{self, B, D, F, L, R, U};
use crate::facelet::FaceletCube;
use crate::moves::Move;

use Corner::{DBL, DFR, DLF, DRB, UBR, UFL, ULB, URF};
use Edge::{BL, BR, DB, DF, DL, DR, FL, FR, UB, UF, UL, UR};

/// A corner piece, or the slot it occupies on a solved cube.
///
/// `corner as usize` is its position in [`Corner::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(clippy::upper_case_acronyms)] // the names every cube text uses
pub enum Corner {
    URF,
    UFL,
    ULB,
    UBR,
    DFR,
    DLF,
    DBL,
    DRB,
}

impl Corner {
    /// All corners in slot order, which is also their order on a solved cube.
    pub const ALL: [Corner; 8] = [URF, UFL, ULB, UBR, DFR, DLF, DBL, DRB];
}

/// An edge piece, or the slot it occupies on a solved cube.
///
/// `edge as usize` is its position in [`Edge::ALL`]. The last four are the
/// edges of the middle layer between U and D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edge {
    UR,
    UF,
    UL,
    UB,
    DR,
    DF,
    DL,
    DB,
    FR,
    FL,
    BL,
    BR,
}

impl Edge {
    /// All edges in slot order, which is also their order on a solved cube.
    pub const ALL: [Edge; 12] = [UR, UF, UL, UB, DR, DF, DL, DB, FR, FL, BL, BR];
}

/// A sticker position: a face and an index into its nine stickers.
type Sticker = (Face, usize);

/// The stickers of each corner slot, clockwise, starting with the one on the
/// U or D face. Read as colours, the same row lists the stickers of the piece
/// that belongs there.
const CORNER_SLOTS: [[Sticker; 3]; 8] = [
    [(U, 8), (R, 0), (F, 2)], // URF
    [(U, 6), (F, 0), (L, 2)], // UFL
    [(U, 0), (L, 0), (B, 2)], // ULB
    [(U, 2), (B, 0), (R, 2)], // UBR
    [(D, 2), (F, 8), (R, 6)], // DFR
    [(D, 0), (L, 8), (F, 6)], // DLF
    [(D, 6), (B, 8), (L, 6)], // DBL
    [(D, 8), (R, 8), (B, 6)], // DRB
];

/// The stickers of each edge slot, reference sticker first.
const EDGE_SLOTS: [[Sticker; 2]; 12] = [
    [(U, 5), (R, 1)], // UR
    [(U, 7), (F, 1)], // UF
    [(U, 3), (L, 1)], // UL
    [(U, 1), (B, 1)], // UB
    [(D, 5), (R, 7)], // DR
    [(D, 1), (F, 7)], // DF
    [(D, 3), (L, 7)], // DL
    [(D, 7), (B, 7)], // DB
    [(F, 5), (R, 3)], // FR
    [(F, 3), (L, 5)], // FL
    [(B, 5), (L, 3)], // BL
    [(B, 3), (R, 5)], // BR
];

/// One clockwise quarter turn of each face, in [`Face::ALL`] order.
///
/// Entry `i` of a permutation names the slot whose piece moves into slot `i`,
/// and entry `i` of an orientation is the twist or flip the piece picks up on
/// the way. A turn is therefore the same data as the cube it produces from
/// the solved one.
const TURNS: [CubieCube; 6] = [
    // U
    CubieCube {
        corner_permutation: [UBR, URF, UFL, ULB, DFR, DLF, DBL, DRB],
        corner_orientation: [0; 8],
        edge_permutation: [UB, UR, UF, UL, DR, DF, DL, DB, FR, FL, BL, BR],
        edge_orientation: [0; 12],
    },
    // R
    CubieCube {
        corner_permutation: [DFR, UFL, ULB, URF, DRB, DLF, DBL, UBR],
        corner_orientation: [2, 0, 0, 1, 1, 0, 0, 2],
        edge_permutation: [FR, UF, UL, UB, BR, DF, DL, DB, DR, FL, BL, UR],
        edge_orientation: [0; 12],
    },
    // F
    CubieCube {
        corner_permutation: [UFL, DLF, ULB, UBR, URF, DFR, DBL, DRB],
        corner_orientation: [1, 2, 0, 0, 2, 1, 0, 0],
        edge_permutation: [UR, FL, UL, UB, DR, FR, DL, DB, UF, DF, BL, BR],
        edge_orientation: [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0],
    },
    // D
    CubieCube {
        corner_permutation: [URF, UFL, ULB, UBR, DLF, DBL, DRB, DFR],
        corner_orientation: [0; 8],
        edge_permutation: [UR, UF, UL, UB, DF, DL, DB, DR, FR, FL, BL, BR],
        edge_orientation: [0; 12],
    },
    // L
    CubieCube {
        corner_permutation: [URF, ULB, DBL, UBR, DFR, UFL, DLF, DRB],
        corner_orientation: [0, 1, 2, 0, 0, 2, 1, 0],
        edge_permutation: [UR, UF, BL, UB, DR, DF, FL, DB, FR, UL, DL, BR],
        edge_orientation: [0; 12],
    },
    // B
    CubieCube {
        corner_permutation: [URF, UFL, UBR, DRB, DFR, DLF, ULB, DBL],
        corner_orientation: [0, 0, 1, 2, 0, 0, 2, 1],
        edge_permutation: [UR, UF, UL, BR, DR, DF, DL, BL, FR, FL, UB, DB],
        edge_orientation: [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 1],
    },
];

/// A cube state that turns can reach from the solved cube.
///
/// The fields are private so that this always holds: the only ways to get a
/// `CubieCube` are [`SOLVED`](Self::SOLVED), [`apply`](Self::apply) and the
/// checked conversion from a [`FaceletCube`]. The pieces can be read, but not
/// written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CubieCube {
    /// The piece in each corner slot.
    corner_permutation: [Corner; 8],
    /// The twist of the piece in each corner slot: how many places clockwise
    /// its U/D sticker sits from the slot's U/D sticker (0, 1 or 2).
    corner_orientation: [u8; 8],
    /// The piece in each edge slot.
    edge_permutation: [Edge; 12],
    /// The flip of the piece in each edge slot: 1 if its two stickers are
    /// exchanged relative to the slot's, else 0.
    edge_orientation: [u8; 12],
}

impl CubieCube {
    /// Every piece at home and unrotated.
    pub const SOLVED: CubieCube = CubieCube {
        corner_permutation: Corner::ALL,
        corner_orientation: [0; 8],
        edge_permutation: Edge::ALL,
        edge_orientation: [0; 12],
    };

    /// The cube after one more move.
    #[must_use]
    pub fn apply(self, m: Move) -> CubieCube {
        let turn = &TURNS[m.face as usize];
        (0..m.turn.quarter_turns()).fold(self, |cube, _| cube.turned(turn))
    }

    /// The cube after all of `moves`, in order.
    #[must_use]
    pub fn apply_all(self, moves: &[Move]) -> CubieCube {
        moves.iter().fold(self, |cube, &m| cube.apply(m))
    }

    /// Whether every piece is at home and unrotated.
    #[must_use]
    pub fn is_solved(&self) -> bool {
        *self == CubieCube::SOLVED
    }

    /// The piece in each corner slot, in [`Corner::ALL`] order.
    #[must_use]
    pub const fn corner_permutation(&self) -> [Corner; 8] {
        self.corner_permutation
    }

    /// The twist of the piece in each corner slot: how many places clockwise
    /// its U/D sticker sits from the slot's U/D sticker (0, 1 or 2).
    #[must_use]
    pub const fn corner_orientation(&self) -> [u8; 8] {
        self.corner_orientation
    }

    /// The piece in each edge slot, in [`Edge::ALL`] order.
    #[must_use]
    pub const fn edge_permutation(&self) -> [Edge; 12] {
        self.edge_permutation
    }

    /// The flip of the piece in each edge slot: 1 if its two stickers are
    /// exchanged relative to the slot's, else 0.
    #[must_use]
    pub const fn edge_orientation(&self) -> [u8; 12] {
        self.edge_orientation
    }

    /// Moves the pieces as `turn` says. Rotations add up: a piece that is
    /// already twisted keeps its twist and picks up the turn's on top.
    fn turned(self, turn: &CubieCube) -> CubieCube {
        let corner_from = |slot: usize| turn.corner_permutation[slot] as usize;
        let edge_from = |slot: usize| turn.edge_permutation[slot] as usize;
        CubieCube {
            corner_permutation: array::from_fn(|slot| self.corner_permutation[corner_from(slot)]),
            corner_orientation: array::from_fn(|slot| {
                (self.corner_orientation[corner_from(slot)] + turn.corner_orientation[slot]) % 3
            }),
            edge_permutation: array::from_fn(|slot| self.edge_permutation[edge_from(slot)]),
            edge_orientation: array::from_fn(|slot| {
                (self.edge_orientation[edge_from(slot)] + turn.edge_orientation[slot]) % 2
            }),
        }
    }
}

/// The stickers this cube shows.
impl From<CubieCube> for FaceletCube {
    fn from(cube: CubieCube) -> FaceletCube {
        // The centres never move, so the solved cube already has them right.
        let mut facelets = FaceletCube::SOLVED;

        let corners = cube.corner_permutation.iter().zip(&cube.corner_orientation);
        for (slot, (&piece, &twist)) in CORNER_SLOTS.iter().zip(corners) {
            paint(&mut facelets, slot, &CORNER_SLOTS[piece as usize], twist);
        }
        let edges = cube.edge_permutation.iter().zip(&cube.edge_orientation);
        for (slot, (&piece, &flip)) in EDGE_SLOTS.iter().zip(edges) {
            paint(&mut facelets, slot, &EDGE_SLOTS[piece as usize], flip);
        }
        facelets
    }
}

/// Paints the colours of one piece onto the stickers of one slot. `home` is
/// the piece's home slot, which names its colours, and `rotation` is its
/// twist or flip.
fn paint<const N: usize>(
    facelets: &mut FaceletCube,
    slot: &[Sticker; N],
    home: &[Sticker; N],
    rotation: u8,
) {
    for (n, &(colour, _)) in home.iter().enumerate() {
        let (face, index) = slot[(n + usize::from(rotation)) % N];
        facelets.face_mut(face)[index] = colour;
    }
}

/// Why a colouring is not a cube that turns can reach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubeError {
    /// The centre sticker of this face does not show the face's own colour.
    Centre(Face),
    /// This colour appears `count` times instead of nine.
    ColourCount { colour: Face, count: usize },
    /// The three stickers of some corner slot are not the colours of any
    /// corner piece, read clockwise.
    InvalidCorner,
    /// Every corner slot shows a real piece, but one piece shows up twice.
    DuplicateCorner,
    /// The two stickers of some edge slot are not the colours of any edge
    /// piece.
    InvalidEdge,
    /// Every edge slot shows a real piece, but one piece shows up twice.
    DuplicateEdge,
    /// All pieces are there, but the corner twists do not add up: it looks as
    /// if one corner was twisted in place.
    CornerTwist,
    /// The edge flips do not add up: it looks as if one edge was flipped.
    EdgeFlip,
    /// It looks as if exactly two pieces were exchanged.
    Parity,
}

impl fmt::Display for CubeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CubeError::Centre(face) => {
                write!(
                    f,
                    "the centre sticker of face {face} does not show its own colour"
                )
            }
            CubeError::ColourCount { colour, count } => {
                write!(f, "colour {colour} appears {count} times instead of 9")
            }
            CubeError::InvalidCorner => {
                f.write_str("the stickers of a corner slot are not the colours of any corner piece")
            }
            CubeError::DuplicateCorner => f.write_str("a corner piece appears more than once"),
            CubeError::InvalidEdge => {
                f.write_str("the stickers of an edge slot are not the colours of any edge piece")
            }
            CubeError::DuplicateEdge => f.write_str("an edge piece appears more than once"),
            CubeError::CornerTwist => {
                f.write_str("the corner twists do not add up to a multiple of 3")
            }
            CubeError::EdgeFlip => f.write_str("the edge flips do not add up to an even number"),
            CubeError::Parity => f.write_str("two pieces are exchanged"),
        }
    }
}

impl Error for CubeError {}

/// Reads the pieces off the stickers and checks that turns can reach the
/// result. This is what stands between a mis-scanned cube and the solver.
///
/// When several things are wrong, the error is the first one in the order of
/// the [`CubeError`] variants.
impl TryFrom<FaceletCube> for CubieCube {
    type Error = CubeError;

    fn try_from(facelets: FaceletCube) -> Result<CubieCube, CubeError> {
        if let Some(face) = Face::ALL
            .into_iter()
            .find(|&face| facelets.face(face)[4] != face)
        {
            return Err(CubeError::Centre(face));
        }
        for colour in Face::ALL {
            let count = facelets
                .stickers()
                .filter(|&sticker| sticker == colour)
                .count();
            if count != 9 {
                return Err(CubeError::ColourCount { colour, count });
            }
        }

        let (corners, corner_orientation) =
            read_slots(&facelets, &CORNER_SLOTS).ok_or(CubeError::InvalidCorner)?;
        if !is_permutation(&corners) {
            return Err(CubeError::DuplicateCorner);
        }
        let (edges, edge_orientation) =
            read_slots(&facelets, &EDGE_SLOTS).ok_or(CubeError::InvalidEdge)?;
        if !is_permutation(&edges) {
            return Err(CubeError::DuplicateEdge);
        }

        // The three laws every reachable state obeys.
        if !corner_orientation.iter().sum::<u8>().is_multiple_of(3) {
            return Err(CubeError::CornerTwist);
        }
        if !edge_orientation.iter().sum::<u8>().is_multiple_of(2) {
            return Err(CubeError::EdgeFlip);
        }
        if is_odd(&corners) != is_odd(&edges) {
            return Err(CubeError::Parity);
        }

        Ok(CubieCube {
            corner_permutation: corners.map(|piece| Corner::ALL[piece]),
            corner_orientation,
            edge_permutation: edges.map(|piece| Edge::ALL[piece]),
            edge_orientation,
        })
    }
}

/// Reads which piece sits in each slot and how it is rotated there. Pieces
/// are given by their index in `slots`. `None` if some slot shows colours
/// that belong to no piece.
fn read_slots<const N: usize, const M: usize>(
    facelets: &FaceletCube,
    slots: &[[Sticker; N]; M],
) -> Option<([usize; M], [u8; M])> {
    let mut pieces = [0; M];
    let mut rotations = [0; M];
    for (slot, stickers) in slots.iter().enumerate() {
        let colours = stickers.map(|(face, index)| facelets.face(face)[index]);
        (pieces[slot], rotations[slot]) = identify(colours, slots)?;
    }
    Some((pieces, rotations))
}

/// Finds the piece that shows `colours` when read around a slot, and how far
/// it is rotated in that slot.
fn identify<const N: usize>(colours: [Face; N], homes: &[[Sticker; N]]) -> Option<(usize, u8)> {
    homes.iter().enumerate().find_map(|(piece, home)| {
        (0u8..)
            .take(N)
            .find(|&rotation| {
                home.iter()
                    .enumerate()
                    .all(|(n, &(colour, _))| colours[(n + usize::from(rotation)) % N] == colour)
            })
            .map(|rotation| (piece, rotation))
    })
}

/// Whether every piece index appears, which for a full set of slots means
/// that none appears twice.
fn is_permutation(pieces: &[usize]) -> bool {
    (0..pieces.len()).all(|piece| pieces.contains(&piece))
}

/// Whether a permutation is odd, decided by counting its inversions.
fn is_odd(permutation: &[usize]) -> bool {
    let inversions = permutation
        .iter()
        .enumerate()
        .flat_map(|(i, a)| permutation[i + 1..].iter().map(move |b| (a, b)))
        .filter(|(a, b)| a > b)
        .count();
    !inversions.is_multiple_of(2)
}
