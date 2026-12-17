//! The page: builds the net, listens for clicks and shows the result.
//!
//! Every click goes the same way. A listener calls [`Ui::update`], which
//! changes the state and then draws all of it. Nothing else writes to the
//! page, so what it shows always follows from the state.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::LazyLock;

use cube_core::{CubieCube, Face, Move};
use solver::Solver;
use wasm_bindgen::prelude::*;
use web_sys::js_sys::Math;
use web_sys::{Document, Element, HtmlButtonElement};

use crate::editor::{CENTRE, Editor};
use crate::text;

/// Positions the solver may visit to shorten its first solution.
const EFFORT: u64 = 1_000_000;

/// Built on first use and kept, because building the tables takes a moment.
static SOLVER: LazyLock<Solver> = LazyLock::new(Solver::new);

/// What the page shows.
struct State {
    editor: Editor,
    /// The solution of the painted cube, once asked for.
    solution: Option<Vec<Move>>,
}

/// The state and the elements that show it.
///
/// The listeners share one `Ui` through an [`Rc`]. They only get a shared
/// reference from it, so the state sits in a [`RefCell`].
struct Ui {
    document: Document,
    stickers: Vec<(Face, usize, Element)>,
    palette: Vec<(Face, Element)>,
    status: Element,
    solution: Element,
    solve: HtmlButtonElement,
    state: RefCell<State>,
}

/// Sets up the page.
///
/// # Errors
///
/// If the page lacks an element the app needs.
pub fn start() -> Result<(), JsValue> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or("no document available")?;
    let ui = Rc::new(Ui::new(document)?);
    ui.listen()?;
    ui.draw()
}

impl Ui {
    /// Creates the stickers and palette buttons and looks up the rest.
    fn new(document: Document) -> Result<Ui, JsValue> {
        let mut stickers: Vec<(Face, usize, Element)> = Vec::new();
        let mut palette: Vec<(Face, Element)> = Vec::new();

        let palette_el = element_by_id(&document, "palette")?;
        let status = element_by_id(&document, "status")?;
        let solution = element_by_id(&document, "solution")?;

        // Only a button can be disabled, so this needs the more specific type.
        let solve = element_by_id(&document, "solve")?
            .dyn_into::<HtmlButtonElement>()
            .map_err(|_| JsValue::from_str("#solve is not a button"))?;

        for face in Face::ALL {
            let swatch = append(&document, &palette_el, "button")?;
            palette.push((face, swatch));

            let face_el = element_by_id(&document, &format!("face-{face}"))?;
            for idx in 0..9 {
                let sticker = append(&document, &face_el, "button")?;
                if idx == CENTRE {
                    sticker.set_attribute("disabled", "")?;
                }
                stickers.push((face, idx, sticker));
            }
        }

        Ok(Ui {
            document,
            stickers,
            palette,
            status,
            solution,
            solve,
            state: RefCell::new(State {
                editor: Editor::new(),
                solution: None,
            }),
        })
    }

    /// Connects every button to the change it makes.
    fn listen(self: &Rc<Self>) -> Result<(), JsValue> {
        for (colour, element) in &self.palette {
            let colour = *colour;
            self.on_click(element, move |state| state.editor.pick(colour))?;
        }

        for (face, index, element) in &self.stickers {
            let face = *face;
            let index = *index;
            self.on_click(element, move |state| {
                state.editor.paint(face, index);
                state.solution = None;
            })?;
        }

        self.on_click(&self.solve, |state| {
            if let Ok(cube) = state.editor.cube() {
                state.solution = Some(SOLVER.solve(cube, EFFORT));
            }
        })?;

        self.on_click(&element_by_id(&self.document, "clear")?, |state| {
            state.editor.clear();
            state.solution = None;
        })?;

        self.on_click(&element_by_id(&self.document, "random")?, |state| {
            state.editor.show(random_cube());
            state.solution = None;
        })
    }

    /// Makes a click on `element` change the state with `change`.
    fn on_click(
        self: &Rc<Self>,
        element: &Element,
        change: impl Fn(&mut State) + 'static,
    ) -> Result<(), JsValue> {
        // The listener outlives this call, so it needs its own handle.
        let ui = Rc::clone(self);
        let listener = Closure::<dyn Fn() -> Result<(), JsValue>>::new(move || ui.update(&change));
        element.add_event_listener_with_callback("click", listener.as_ref().unchecked_ref())?;
        // JS only holds a handle to the closure. It is leaked on purpose: it
        // has to live as long as the page does.
        listener.forget();
        Ok(())
    }

    /// Changes the state and shows the result.
    fn update(&self, change: impl Fn(&mut State)) -> Result<(), JsValue> {
        change(&mut self.state.borrow_mut());
        self.draw()
    }

    /// Writes the whole state to the page.
    fn draw(&self) -> Result<(), JsValue> {
        let state = self.state.borrow();

        for (face, index, element) in &self.stickers {
            let colour = state.editor.sticker(*face, *index);
            let name = colour.map_or("unpainted", text::colour);
            element.set_attribute("data-colour", name)?;
            element.set_attribute("aria-label", &format!("{face}{}, {name}", index + 1))?;
        }

        for (colour, element) in &self.palette {
            let name = text::colour(*colour);
            let count = state.editor.count(*colour);
            let picked = *colour == state.editor.brush();
            element.set_attribute("data-colour", name)?;
            element.set_attribute("aria-label", &format!("{name}, {count} of 9"))?;
            element.set_attribute("aria-pressed", &picked.to_string())?;
            element.set_text_content(Some(&count.to_string()));
        }

        let cube = state.editor.cube();
        self.solve.set_disabled(cube.is_err());
        let status = match (cube, &state.solution) {
            (Err(problem), _) => text::describe_problem(problem),
            (Ok(_), None) => "This cube can be solved.".to_owned(),
            (Ok(_), Some(moves)) => text::describe_length(moves.len()),
        };
        self.status.set_text_content(Some(&status));

        self.solution.set_text_content(None);
        for m in state.solution.iter().flatten() {
            let item = append(&self.document, &self.solution, "li")?;
            item.set_text_content(Some(&m.to_string()));
            item.set_attribute("title", &text::describe_move(*m))?;
        }

        Ok(())
    }
}

/// A cube after enough random moves that nothing of the solved one is left.
fn random_cube() -> CubieCube {
    let mut cube = CubieCube::SOLVED;
    for _ in 0..50 {
        // `random` is at least 0 and below 1, so this is a valid index.
        let index = (Math::random() * Move::ALL.len() as f64) as usize;
        cube = cube.apply(Move::ALL[index]);
    }
    cube
}

fn element_by_id(document: &Document, id: &str) -> Result<Element, JsValue> {
    document
        .get_element_by_id(id)
        .ok_or_else(|| format!("missing element #{id}").into())
}

/// Creates an element and adds it to the end of `parent`.
fn append(document: &Document, parent: &Element, tag: &str) -> Result<Element, JsValue> {
    let element = document.create_element(tag)?;
    parent.append_child(&element)?;
    Ok(element)
}
