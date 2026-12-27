// SPDX-License-Identifier: MIT

//! Desktop simulator backend for KDK.
//!
//! Runs `kdk-ui` pages in an SDL2 window (via `embedded-graphics-simulator`)
//! and turns keyboard and mouse events into [`kdk_platform::Event`]s.
//!
//! WARN: This crate uses `std` and links to SDL2 if running on online computer,
//! it is a development tool, never a the firmware that should be trusted like.

use std::collections::VecDeque;

use embedded_graphics_simulator::sdl2::{Keycode, MouseButton};
use embedded_graphics_simulator::SimulatorEvent;
use kdk_platform::{Event, Input};

mod config;
mod err;

pub use config::{parse_size, Cli, SIZE_RATIO};
pub use err::CliError;

/// Maps a key to an event.
///
/// - Down / Right: [`Event::Page`]
/// - Up / Left: [`Event::PagePrev`]
/// - Return / keypad Enter / Space: [`Event::Enter`]
pub fn map_key(key: Keycode) -> Option<Event> {
    match key {
        Keycode::DOWN | Keycode::RIGHT => Some(Event::Page),
        Keycode::UP | Keycode::LEFT => Some(Event::PagePrev),
        Keycode::RETURN | Keycode::KP_ENTER | Keycode::SPACE => Some(Event::Enter),
        _ => None,
    }
}

/// Maps a simulator event to a KDK event.
///
/// Key presses go through [`map_key`] (held keys repeat). A left-button
/// release becomes [`Event::Touch`] at the display coordinates, if they fit.
pub fn map_event(event: &SimulatorEvent) -> Option<Event> {
    match *event {
        SimulatorEvent::KeyDown { keycode, .. } => map_key(keycode),
        SimulatorEvent::MouseButtonUp {
            mouse_btn: MouseButton::Left,
            point,
        } => {
            let x = u16::try_from(point.x).ok()?;
            let y = u16::try_from(point.y).ok()?;
            Some(Event::Touch(x, y))
        }
        _ => None,
    }
}

/// [`Input`] fed from the simulator window's event loop.
///
/// The window owns the SDL event pump, so the loop pushes mapped events
/// here and pages read them back through [`Input::poll`].
#[derive(Default)]
pub struct SimInput {
    queue: VecDeque<Event>,
}

impl SimInput {
    pub fn push(&mut self, event: Event) {
        self.queue.push_back(event);
    }
}

impl Input for SimInput {
    fn poll(&mut self) -> Option<Event> {
        self.queue.pop_front()
    }
}
