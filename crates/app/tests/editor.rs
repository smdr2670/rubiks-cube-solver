//! Painting a cube: the brush, the centres, the counts, and when the result
//! is a cube that can be solved.

use app::editor::{CENTRE, Editor, Problem};
use cube_core::{CubeError, CubieCube, Face, FaceletCube, parse_moves};

fn scrambled() -> CubieCube {
    let moves = parse_moves("D2 L' U2 F R2 B' U F2").expect("test sequence must parse");
    CubieCube::SOLVED.apply_all(&moves)
}

/// Paints every sticker the way a user would: pick a colour, click.
fn paint_all(editor: &mut Editor, cube: CubieCube) {
    let facelets = FaceletCube::from(cube);
    for face in Face::ALL {
        for (index, &colour) in facelets.face(face).iter().enumerate() {
            editor.pick(colour);
            editor.paint(face, index);
        }
    }
}

#[test]
fn a_new_editor_has_only_its_centres_painted() {
    let editor = Editor::new();
    for face in Face::ALL {
        for index in 0..9 {
            let expected = (index == CENTRE).then_some(face);
            assert_eq!(editor.sticker(face, index), expected, "{face} {index}");
        }
    }
}

#[test]
fn paint_uses_the_picked_colour() {
    let mut editor = Editor::new();
    assert_eq!(editor.brush(), Face::U);
    editor.paint(Face::F, 0);
    editor.pick(Face::B);
    assert_eq!(editor.brush(), Face::B);
    editor.paint(Face::F, 1);
    assert_eq!(editor.sticker(Face::F, 0), Some(Face::U));
    assert_eq!(editor.sticker(Face::F, 1), Some(Face::B));
    assert_eq!(editor.sticker(Face::F, 2), None);
}

#[test]
fn a_painted_sticker_can_be_painted_over() {
    let mut editor = Editor::new();
    editor.paint(Face::D, 8);
    editor.pick(Face::L);
    editor.paint(Face::D, 8);
    assert_eq!(editor.sticker(Face::D, 8), Some(Face::L));
}

#[test]
fn centres_cannot_be_painted() {
    let mut editor = Editor::new();
    editor.pick(Face::R);
    for face in Face::ALL {
        editor.paint(face, CENTRE);
        assert_eq!(editor.sticker(face, CENTRE), Some(face));
    }
}

#[test]
fn count_includes_the_centre() {
    let mut editor = Editor::new();
    assert!(Face::ALL.iter().all(|&colour| editor.count(colour) == 1));
    editor.pick(Face::R);
    editor.paint(Face::U, 0);
    editor.paint(Face::D, 0);
    assert_eq!(editor.count(Face::R), 3);
    assert_eq!(editor.count(Face::U), 1);
}

#[test]
fn clear_leaves_the_centres_and_the_brush() {
    let mut editor = Editor::new();
    editor.show(scrambled());
    editor.pick(Face::L);
    editor.clear();
    assert_eq!(editor.brush(), Face::L);
    assert_eq!(editor.cube(), Err(Problem::Unpainted(48)));
    assert!(Face::ALL.iter().all(|&colour| editor.count(colour) == 1));
}

#[test]
fn show_paints_the_whole_cube_and_leaves_the_brush() {
    let mut editor = Editor::new();
    editor.pick(Face::D);
    editor.show(scrambled());
    assert_eq!(editor.brush(), Face::D);
    let facelets = FaceletCube::from(scrambled());
    for face in Face::ALL {
        for index in 0..9 {
            let expected = Some(facelets.face(face)[index]);
            assert_eq!(editor.sticker(face, index), expected, "{face} {index}");
        }
    }
}

#[test]
fn painting_every_sticker_gives_the_cube() {
    for cube in [CubieCube::SOLVED, scrambled()] {
        let mut editor = Editor::new();
        paint_all(&mut editor, cube);
        assert_eq!(editor.cube(), Ok(cube));
    }
}

#[test]
fn an_unfinished_cube_reports_how_many_stickers_are_left() {
    let mut editor = Editor::new();
    assert_eq!(editor.cube(), Err(Problem::Unpainted(48)));
    editor.paint(Face::R, 3);
    assert_eq!(editor.cube(), Err(Problem::Unpainted(47)));
    // Painting over a sticker does not bring the cube closer to complete.
    editor.paint(Face::R, 3);
    assert_eq!(editor.cube(), Err(Problem::Unpainted(47)));
}

#[test]
fn a_finished_cube_that_turns_cannot_reach_is_reported() {
    let mut editor = Editor::new();
    editor.show(CubieCube::SOLVED);
    editor.pick(Face::R);
    editor.paint(Face::U, 0);
    let wrong_count = CubeError::ColourCount {
        colour: Face::U,
        count: 8,
    };
    assert_eq!(editor.cube(), Err(Problem::Impossible(wrong_count)));

    // The two stickers of the UF edge, exchanged.
    editor.show(CubieCube::SOLVED);
    editor.pick(Face::F);
    editor.paint(Face::U, 7);
    editor.pick(Face::U);
    editor.paint(Face::F, 1);
    let flipped = Err(Problem::Impossible(CubeError::EdgeFlip));
    assert_eq!(editor.cube(), flipped);
}
