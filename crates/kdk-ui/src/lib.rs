// SPDX-License-Identifier: MIT

//! Backend traits for UI pages on KDK.
//!
//! [`Page::handle`] turns a [`kdk_platform::Event`] into an [`Action`] and
//! [`Page::draw`] could renders the current state on any `embedded_graphics`
//! `DrawTarget`.
//!
//! Pages should never read hardware, block, sleep or allocate a framebuffer so
//! the backend owns the loop.
//!
//! ```text
//! loop {
//!     if let Some(ev) = input.poll() {
//!         match page.handle(ev) { Action::Redraw => page.draw(&mut display)?, .. }
//!     }
//! }
//! ```

#![no_std]
#![doc(html_logo_url = "https://qlrd.github.io/kdk/logo.png")]

use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::pixelcolor::Rgb565;
use kdk_platform::Event;

mod menu;

pub use menu::{Menu, FRAME_COLOR};

/// What the backend should do after a page handled an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Nothing changed.
    None,

    /// The page state changed.
    Redraw,

    /// The user confirmed an item.
    Selected(usize),
}

/// A screen of the UI.
pub trait Page {
    /// Update state for one input event.
    fn handle(&mut self, event: Event) -> Action;

    /// Render the current state on `target`. Errors come from the target only.
    fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>;
}
