//! The cube as the user paints it, sticker by sticker.

use cube_core::{CubeError, CubieCube, Face, FaceletCube};

/// Index of the centre sticker in a face.
pub const CENTRE: usize = 4;

/// A cube that may be only partly painted, and the colour to paint with.
///
/// The centres are painted from the start and cannot be changed: they never
/// move, and a colour is named after the face whose centre has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    /// In [`Face::ALL`] order, nine stickers each. `None` is unpainted.
    faces: [[Option<Face>; 9]; 6],
    brush: Face,
}

/// Why the painted stickers cannot be solved yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Problem {
    /// This many stickers have no colour.
    Unpainted(usize),
    /// Everything is painted, but turns cannot reach this cube.
    Impossible(CubeError),
}

impl Editor {
    /// A cube with only its centres painted, and the colour U to paint with.
    #[must_use]
    pub fn new() -> Editor {
        let faces = Face::ALL.map(|face| {
            let mut stickers = [None; 9];
            stickers[CENTRE] = Some(face);
            stickers
        });
        Editor {
            faces,
            brush: Face::U,
        }
    }

    /// The colour [`paint`](Editor::paint) uses.
    #[must_use]
    pub fn brush(&self) -> Face {
        self.brush
    }

    /// Chooses the colour to paint with.
    pub fn pick(&mut self, colour: Face) {
        self.brush = colour;
    }

    /// The colour of one sticker, or `None` while it is unpainted.
    ///
    /// # Panics
    ///
    /// If `index` is not below 9.
    #[must_use]
    pub fn sticker(&self, face: Face, index: usize) -> Option<Face> {
        self.faces[face as usize][index]
    }

    /// Gives one sticker the colour of the brush. Painting a centre does
    /// nothing.
    ///
    /// # Panics
    ///
    /// If `index` is not below 9.
    pub fn paint(&mut self, face: Face, index: usize) {
        if index != CENTRE {
            self.faces[face as usize][index] = Some(self.brush);
        }
    }

    /// Removes all paint except the centres. The brush stays.
    pub fn clear(&mut self) {
        self.faces = Editor::new().faces;
    }

    /// Paints all stickers to show `cube`. The brush stays.
    pub fn show(&mut self, cube: CubieCube) {
        let facelets = FaceletCube::from(cube);
        self.faces = Face::ALL.map(|face| facelets.face(face).map(Some));
    }

    /// How many stickers have this colour, the centre included.
    #[must_use]
    pub fn count(&self, colour: Face) -> usize {
        self.faces
            .iter()
            .flatten()
            .filter(|&&sticker| sticker == Some(colour))
            .count()
    }

    /// The painted cube, if it is complete and one that turns can reach.
    ///
    /// # Errors
    ///
    /// [`Problem::Unpainted`] as long as a sticker has no colour, otherwise
    /// [`Problem::Impossible`] with the first thing that is wrong.
    pub fn cube(&self) -> Result<CubieCube, Problem> {
        let unpainted = self
            .faces
            .iter()
            .flatten()
            .filter(|sticker| sticker.is_none())
            .count();
        if unpainted > 0 {
            return Err(Problem::Unpainted(unpainted));
        }

        let faces = self
            .faces
            .map(|stickers| stickers.map(|sticker| sticker.expect("every sticker is painted")));
        CubieCube::try_from(FaceletCube::new(faces)).map_err(Problem::Impossible)
    }
}

impl Default for Editor {
    fn default() -> Editor {
        Editor::new()
    }
}
