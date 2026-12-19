// SPDX-License-Identifier: MIT

//! Board traits that every KDK backend implements (desktop simulator,
//! a Linux handheld or a microcontroller board).

#![no_std]
#![doc(html_logo_url = "https://qlrd.github.io/kdk/logo.png")]

mod event;

pub use event::{Event, Swipe};

/// Source of user input events.
///
/// [`Input::poll`] must return `None` when nothing happened, so
/// the backend's main loop could keeps running.
///
/// Debouncing and long-press detection must belong to the implementation.
pub trait Input {
    /// Next pending event, if any.
    fn poll(&mut self) -> Option<Event>;
}
