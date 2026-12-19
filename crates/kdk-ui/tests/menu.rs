mod common;

use common::TestDisplay;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use kdk_platform::{Event, Swipe};
use kdk_ui::{Action, Menu, Page, FRAME_COLOR};

const ITEMS: &[&str] = &["Load Mnemonic", "New Mnemonic", "Settings", "Tools"];

#[test]
fn page_moves_down_and_wraps() {
    let mut menu = Menu::new(ITEMS);
    for expected in [0, 1, 2, 3, 0] {
        assert_eq!(menu.handle(Event::Page), Action::Redraw);
        assert_eq!(menu.index(), Some(expected));
    }
}

#[test]
fn page_prev_wraps_to_last() {
    let mut menu = Menu::new(ITEMS);
    assert_eq!(menu.handle(Event::PagePrev), Action::Redraw);
    assert_eq!(menu.index(), Some(3));
    assert_eq!(menu.handle(Event::PagePrev), Action::Redraw);
    assert_eq!(menu.index(), Some(2));
}

#[test]
fn enter_selects_current() {
    let mut menu = Menu::new(ITEMS);
    menu.handle(Event::Page);
    menu.handle(Event::Page);
    menu.handle(Event::Page);
    assert_eq!(menu.handle(Event::Enter), Action::Selected(2));
}

#[test]
fn starts_with_nothing_selected() {
    let mut menu = Menu::new(ITEMS);
    assert_eq!(menu.index(), None);
    assert_eq!(menu.handle(Event::Enter), Action::None);
    let mut display = TestDisplay::new(120, 80);
    assert!(menu.draw(&mut display).is_ok());
    for y in [0, 10, 19, 21, 30, 39, 41, 59, 61, 79] {
        assert_eq!(display.at(119, y), Rgb565::BLACK, "y {y}");
    }
}

#[test]
fn touch_and_swipe_are_ignored() {
    let mut menu = Menu::new(ITEMS);
    assert_eq!(menu.handle(Event::Touch(5, 5)), Action::None);
    assert_eq!(menu.handle(Event::Swipe(Swipe::Up)), Action::None);
    assert_eq!(menu.index(), None);
}

#[test]
fn empty_menu_does_nothing() {
    let mut menu = Menu::new(&[]);
    assert_eq!(menu.handle(Event::Page), Action::None);
    assert_eq!(menu.handle(Event::Enter), Action::None);
    let mut display = TestDisplay::new(64, 32);
    assert!(menu.draw(&mut display).is_ok());
    assert!(display.pixels.iter().all(|&p| p == Rgb565::BLACK));
}

#[test]
fn visible_rows_scale_with_height() {
    assert_eq!(Menu::visible_rows(240), 12);
    assert_eq!(Menu::visible_rows(480), 24);
    assert_eq!(Menu::visible_rows(5), 1);
}

#[test]
fn items_split_the_screen_with_lines_between() {
    let menu = Menu::new(ITEMS);
    let mut display = TestDisplay::new(120, 80);
    assert!(menu.draw(&mut display).is_ok());
    for y in [20, 40, 60] {
        assert_eq!(display.at(0, y), FRAME_COLOR, "line at {y}");
        assert_eq!(display.at(119, y), FRAME_COLOR, "line at {y}");
    }
    assert_ne!(display.at(0, 0), FRAME_COLOR);
    assert!(display.pixels.iter().all(|&p| p != Rgb565::RED));
}

#[test]
fn few_items_stretch_to_fill_the_screen() {
    let menu = Menu::new(&ITEMS[..2]);
    let mut display = TestDisplay::new(120, 80);
    assert!(menu.draw(&mut display).is_ok());
    assert_eq!(display.at(0, 40), FRAME_COLOR);
    assert!((0..80)
        .filter(|&y| y != 40)
        .all(|y| display.at(0, y) != FRAME_COLOR));
}

#[test]
fn labels_are_centered() {
    let menu = Menu::new(ITEMS);
    let mut display = TestDisplay::new(120, 80);
    assert!(menu.draw(&mut display).is_ok());
    let lit = |x: u32| (61..80).any(|y| display.at(x, y) == Rgb565::WHITE);
    assert!((45..75).any(lit));
    assert!(!(0..45).any(lit));
    assert!(!(75..120).any(lit));
    assert!((61..65).all(|y| (0..120).all(|x| display.at(x, y) != Rgb565::WHITE)));
}

#[test]
fn selected_row_is_inverted() {
    let mut menu = Menu::new(ITEMS);
    menu.handle(Event::Page);
    menu.handle(Event::Page); // select row 1
    let mut display = TestDisplay::new(120, 80);
    assert!(menu.draw(&mut display).is_ok());
    assert_eq!(display.at(119, 10), Rgb565::BLACK);
    assert_eq!(display.at(119, 30), Rgb565::WHITE);
    assert_eq!(display.at(119, 50), Rgb565::BLACK);
    assert_eq!(display.at(119, 40), FRAME_COLOR);
}

#[test]
fn selection_scrolls_into_view() {
    let mut menu = Menu::new(ITEMS);
    menu.handle(Event::PagePrev); // last item, index 3
    let mut display = TestDisplay::new(120, 40); // two items fit
    assert!(menu.draw(&mut display).is_ok());
    assert_eq!(display.at(119, 10), Rgb565::BLACK);
    assert_eq!(display.at(119, 30), Rgb565::WHITE);
}

#[test]
fn selected_fill_whole_region() {
    let mut menu = Menu::new(ITEMS);
    menu.handle(Event::Page);
    menu.handle(Event::Page);
    let mut display = TestDisplay::new(120, 160);
    assert!(menu.draw(&mut display).is_ok());

    let regions = vec![(0, 41), (119, 41), (0, 79), (119, 79)];

    for (x, y) in regions {
        assert_eq!(display.at(x, y), Rgb565::WHITE);
    }

    assert_eq!(display.at(0, 40), FRAME_COLOR);
    assert_eq!(display.at(0, 80), FRAME_COLOR);
}

#[test]
fn same_page_draws_on_both_resolutions() {
    let mut menu = Menu::new(ITEMS);
    menu.handle(Event::Page);
    for (w, h) in [(240, 320), (640, 480)] {
        let mut display = TestDisplay::new(w, h);
        assert!(menu.draw(&mut display).is_ok());
        assert_eq!(display.at(w - 1, h / 8), Rgb565::WHITE);
        assert_eq!(display.at(w - 1, h / 4), FRAME_COLOR);
    }
}

#[test]
fn draws_inside_an_offset_sub_area() {
    let mut menu = Menu::new(ITEMS);
    menu.handle(Event::Page);
    let mut display = TestDisplay::new(100, 60);
    let area = Rectangle::new(Point::new(0, 20), Size::new(100, 40));
    assert!(menu.draw(&mut display.cropped(&area)).is_ok());
    assert_eq!(display.at(99, 5), Rgb565::RED);
    assert_eq!(display.at(99, 25), Rgb565::WHITE);
    assert_eq!(display.at(99, 40), FRAME_COLOR);
}
