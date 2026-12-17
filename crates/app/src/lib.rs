//! The browser app. This crate is the only one that knows about the DOM; all
//! cube logic lives in the pure crates it depends on.
//!
//! [`editor`] holds what the user has painted and [`text`] puts it into
//! words. Neither touches the browser, so both are tested natively. The `ui`
//! module connects them to the page.

pub mod editor;
pub mod text;

mod ui;

pub use ui::start;
