//! Cube state, moves and validation, with no browser dependency.
//!
//! The cube has two models. A [`FaceletCube`] is 54 coloured stickers, the
//! way a camera or a UI sees it, and can hold any colouring. A [`CubieCube`]
//! is 8 corner and 12 edge pieces, the way turns act on it, and can only hold
//! states that turns can reach. Converting stickers to pieces is the check
//! that a scanned cube is real.
//!
//! ```
//! use cube_core::{CubieCube, FaceletCube, parse_moves};
//!
//! let scramble = parse_moves("R U R' U'")?;
//! let cube = CubieCube::SOLVED.apply_all(&scramble);
//! assert!(!cube.is_solved());
//!
//! let stickers = FaceletCube::from(cube);
//! assert_eq!(CubieCube::try_from(stickers)?, cube);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod cubie;
mod face;
mod facelet;
mod moves;

pub use cubie::{Corner, CubeError, CubieCube, Edge};
pub use face::{Face, UnknownFace};
pub use facelet::{FaceletCube, ParseFaceletError};
pub use moves::{
    Move, ParseMoveError, ParseMovesError, Turn, format_moves, invert_moves, parse_moves,
};

/// Placeholder that proves the workspace wiring (app -> cube-core -> WASM).
/// Delete it once the app uses the real cube model.
#[must_use]
pub fn wiring_check() -> &'static str {
    "cube-core is linked"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wiring_check_returns_text() {
        assert_ne!(wiring_check(), "");
    }
}
