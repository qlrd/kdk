// SPDX-License-Identifier: MIT

//! `kdk-sim` running a KDK menu in a desktop window.
//!
//! Keys: arrows move, Return/Space select, Esc quits. A mouse click is a touch.

use std::process::ExitCode;

use clap::Parser;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics_simulator::{
    OutputSettingsBuilder, SimulatorDisplay, SimulatorEvent, Window,
};
use kdk_platform::Input;
use kdk_sim::{map_event, Cli, SimInput};
use kdk_ui::{Action, Menu, Page};

const MENU_ITEMS: &[&str] = &[
    "Load Mnemonic",
    "New Mnemonic",
    "Settings",
    "Tools",
    "Shutdown",
];

fn redraw(page: &impl Page, display: &mut SimulatorDisplay<Rgb565>) {
    // SimulatorDisplay never fails to draw (its error type is Infallible).
    if let Err(never) = page.draw(display) {
        match never {}
    }
}

fn main() -> ExitCode {
    let config = Cli::parse();

    let mut display = SimulatorDisplay::<Rgb565>::new(config.size);
    let mut menu = Menu::new(MENU_ITEMS);
    let mut input = SimInput::default();
    let settings = OutputSettingsBuilder::new().scale(config.scale).build();
    let mut window = Window::new("KDK simulator", &settings);
    redraw(&menu, &mut display);

    'run: loop {
        window.update(&display); // also caps the loop at 60 fps
        for event in window.events() {
            if event == SimulatorEvent::Quit {
                break 'run;
            }
            if let Some(event) = map_event(&event) {
                input.push(event);
            }
        }
        while let Some(event) = input.poll() {
            match menu.handle(event) {
                Action::Redraw => redraw(&menu, &mut display),
                Action::Selected(i) => {
                    if let Some(label) = MENU_ITEMS.get(i) {
                        println!("selected: {label}");
                    }
                }
                Action::None => {}
            }
        }
    }
    ExitCode::SUCCESS
}
