use embedded_graphics::prelude::Point;
use embedded_graphics_simulator::sdl2::{Keycode, Mod, MouseButton};
use embedded_graphics_simulator::SimulatorEvent;
use kdk_platform::{Event, Input};
use kdk_sim::{map_event, map_key, SimInput};

fn key_down(keycode: Keycode) -> SimulatorEvent {
    SimulatorEvent::KeyDown {
        keycode,
        keymod: Mod::NOMOD,
        repeat: false,
    }
}

#[test]
fn arrows_move_like_krux_buttons() {
    assert_eq!(map_key(Keycode::DOWN), Some(Event::Page));
    assert_eq!(map_key(Keycode::RIGHT), Some(Event::Page));
    assert_eq!(map_key(Keycode::UP), Some(Event::PagePrev));
    assert_eq!(map_key(Keycode::LEFT), Some(Event::PagePrev));
}

#[test]
fn return_keypad_enter_and_space_select() {
    assert_eq!(map_key(Keycode::RETURN), Some(Event::Enter));
    assert_eq!(map_key(Keycode::KP_ENTER), Some(Event::Enter));
    assert_eq!(map_key(Keycode::SPACE), Some(Event::Enter));
}

#[test]
fn other_keys_are_ignored() {
    assert_eq!(map_key(Keycode::A), None);
    assert_eq!(map_key(Keycode::ESCAPE), None);
}

#[test]
fn held_key_repeats() {
    let held = SimulatorEvent::KeyDown {
        keycode: Keycode::DOWN,
        keymod: Mod::NOMOD,
        repeat: true,
    };
    assert_eq!(map_event(&held), Some(Event::Page));
}

#[test]
fn key_up_is_ignored() {
    let up = SimulatorEvent::KeyUp {
        keycode: Keycode::DOWN,
        keymod: Mod::NOMOD,
        repeat: false,
    };
    assert_eq!(map_event(&up), None);
}

#[test]
fn left_click_is_a_touch() {
    let click = SimulatorEvent::MouseButtonUp {
        mouse_btn: MouseButton::Left,
        point: Point::new(12, 34),
    };
    assert_eq!(map_event(&click), Some(Event::Touch(12, 34)));
}

#[test]
fn right_click_and_off_screen_clicks_are_ignored() {
    let right = SimulatorEvent::MouseButtonUp {
        mouse_btn: MouseButton::Right,
        point: Point::new(1, 1),
    };
    let outside = SimulatorEvent::MouseButtonUp {
        mouse_btn: MouseButton::Left,
        point: Point::new(-1, 5),
    };
    assert_eq!(map_event(&right), None);
    assert_eq!(map_event(&outside), None);
}

#[test]
fn quit_and_mouse_move_are_not_events() {
    assert_eq!(map_event(&SimulatorEvent::Quit), None);
    let moved = SimulatorEvent::MouseMove {
        point: Point::new(1, 1),
    };
    assert_eq!(map_event(&moved), None);
}

#[test]
fn queue_is_first_in_first_out() {
    let mut input = SimInput::default();
    for key in [Keycode::DOWN, Keycode::UP, Keycode::RETURN] {
        if let Some(event) = map_event(&key_down(key)) {
            input.push(event);
        }
    }
    assert_eq!(input.poll(), Some(Event::Page));
    assert_eq!(input.poll(), Some(Event::PagePrev));
    assert_eq!(input.poll(), Some(Event::Enter));
    assert_eq!(input.poll(), None);
}
