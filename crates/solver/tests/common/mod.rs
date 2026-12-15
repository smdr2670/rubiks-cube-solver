//! Fixtures shared by the integration tests.

// Every test file is its own crate and uses only some of these.
#![allow(dead_code)]

use cube_core::{CubieCube, Move, parse_moves};

/// Flips all twelve edges in place. No cube is further from solved.
pub const SUPERFLIP: &str = "U R2 F B R B2 R U2 L B2 R U' D' R2 F R' L B2 U2 F2";

pub fn moves(s: &str) -> Vec<Move> {
    parse_moves(s).expect("test sequence must parse")
}

/// The solved cube after the moves in `s`.
pub fn cube(s: &str) -> CubieCube {
    CubieCube::SOLVED.apply_all(&moves(s))
}

/// Whether a sequence turns one face twice in a row, also with a turn of the
/// opposite face in between. Either way two of its moves could be merged.
pub fn has_mergeable_moves(sequence: &[Move]) -> bool {
    let adjacent = sequence.windows(2).any(|pair| pair[0].face == pair[1].face);
    let around_opposite = sequence.windows(3).any(|triple| {
        triple[0].face == triple[2].face && triple[1].face == triple[0].face.opposite()
    });
    adjacent || around_opposite
}

/// Small deterministic generator, so the tests need no `rand` crate.
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Rng {
        Rng(0x2545_F491_4F6C_DD1D)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// One of `moves`, each equally likely.
    #[allow(clippy::cast_possible_truncation)] // the remainder is an index
    pub fn pick(&mut self, moves: &[Move]) -> Move {
        moves[(self.next() % moves.len() as u64) as usize]
    }

    /// `len` moves out of `moves`, each equally likely.
    pub fn sequence(&mut self, moves: &[Move], len: usize) -> Vec<Move> {
        (0..len).map(|_| self.pick(moves)).collect()
    }

    /// The solved cube after `len` random moves.
    pub fn cube(&mut self, len: usize) -> CubieCube {
        self.cube_from(&Move::ALL, len)
    }

    /// The solved cube after `len` random moves out of `moves`.
    pub fn cube_from(&mut self, moves: &[Move], len: usize) -> CubieCube {
        CubieCube::SOLVED.apply_all(&self.sequence(moves, len))
    }
}
