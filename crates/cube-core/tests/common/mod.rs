//! Fixtures shared by the integration tests.
//!
//! Sticker indices are zero-based, so `face(Face::U)[8]` is the sticker the
//! `FaceletCube` docs call U9.

// Every test file is its own crate and uses only some of these.
#![allow(dead_code)]

use std::error::Error;

use cube_core::{CubieCube, FaceletCube, Move, parse_moves};

pub const SOLVED: &str = "UUUUUUUUURRRRRRRRRFFFFFFFFFDDDDDDDDDLLLLLLLLLBBBBBBBBB";

/// A scramble and the stickers it produces from the solved cube.
pub const SCRAMBLE: &str = "D2 L' U2 F R2 B' U F2 D' R' B2 L U' F' D R2 U2 B L2 F' U R' D2 B2 L";
pub const SCRAMBLED: &str = "FUDRUDDBDLBLLRUBRURLFDFFLDUBLRUDDLUFRFBBLFFFUBLDBBRRRU";

/// Flips all twelve edges in place and leaves everything else alone.
pub const SUPERFLIP: &str = "U R2 F B R B2 R U2 L B2 R U' D' R2 F R' L B2 U2 F2";

pub fn moves(s: &str) -> Vec<Move> {
    parse_moves(s).expect("test sequence must parse")
}

pub fn scrambled(s: &str) -> CubieCube {
    CubieCube::SOLVED.apply_all(&moves(s))
}

pub fn facelets(s: &str) -> FaceletCube {
    s.parse().expect("test sticker string must parse")
}

/// Compiles only for types that are usable as errors across threads.
pub fn assert_error<E: Error + Send + Sync + 'static>() {}

/// Small deterministic generator, so the tests need no `rand` crate.
pub struct Rng(u64);

impl Rng {
    pub fn new() -> Rng {
        Rng(0x2545_F491_4F6C_DD1D)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn random_move(&mut self) -> Move {
        Move::ALL[(self.next() % 18) as usize]
    }

    pub fn scramble(&mut self, len: usize) -> Vec<Move> {
        (0..len).map(|_| self.random_move()).collect()
    }
}
