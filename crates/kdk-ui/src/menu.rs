use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::mono_font::ascii::FONT_6X10;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Line, PrimitiveStyle, Rectangle};
use embedded_graphics::text::{Alignment, Baseline, Text, TextStyleBuilder};
use kdk_platform::Event;

use crate::{Action, Page};

/// krux dark theme `frame` (`GREY`).
pub const FRAME_COLOR: Rgb565 = Rgb565::new(20, 40, 20);

/// A vertical list of labels.
pub struct Menu<'a> {
    items: &'a [&'a str],
    index: Option<usize>,
}

impl<'a> Menu<'a> {
    pub fn new(items: &'a [&'a str]) -> Self {
        Menu { items, index: None }
    }

    /// The selected item, or `None` until the user pages.
    pub fn index(&self) -> Option<usize> {
        self.index
    }

    pub fn visible_rows(height: u32) -> usize {
        let rows = height / (2 * FONT_6X10.character_size.height);
        if rows == 0 {
            1
        } else {
            rows as usize
        }
    }

    fn first_row(&self, rows: usize) -> usize {
        match self.index {
            Some(index) if index >= rows => index + 1 - rows,
            _ => 0,
        }
    }
}

impl Page for Menu<'_> {
    fn handle(&mut self, event: Event) -> Action {
        if self.items.is_empty() {
            return Action::None;
        }
        match event {
            Event::Page => {
                self.index = Some(match self.index {
                    Some(index) => (index + 1) % self.items.len(),
                    None => 0,
                });
                Action::Redraw
            }
            Event::PagePrev => {
                self.index = Some(match self.index {
                    Some(index) => (index + self.items.len() - 1) % self.items.len(),
                    None => self.items.len() - 1,
                });
                Action::Redraw
            }
            Event::Enter => match self.index {
                Some(index) => Action::Selected(index),
                None => Action::None,
            },
            Event::Touch(..) | Event::Swipe(..) => Action::None,
        }
    }

    fn draw<D>(&self, target: &mut D) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = Rgb565>,
    {
        target.clear(Rgb565::BLACK)?;
        let area = target.bounding_box();
        let rows = Self::visible_rows(area.size.height);
        let first = self.first_row(rows);
        let shown = self.items.len().saturating_sub(first).min(rows) as u32;
        let left = area.top_left.x;
        let right = left + area.size.width as i32 - 1;
        let center_x = left + (area.size.width / 2) as i32;
        let text_style = TextStyleBuilder::new()
            .alignment(Alignment::Center)
            .baseline(Baseline::Middle)
            .build();

        let items = self.items.iter().enumerate().skip(first).take(rows);
        for (row, (i, label)) in (0u32..).zip(items) {
            let y0 = area.top_left.y + (area.size.height * row / shown) as i32;
            let y1 = area.top_left.y + (area.size.height * (row + 1) / shown) as i32;

            if row > 0 {
                Line::new(Point::new(left, y0), Point::new(right, y0))
                    .into_styled(PrimitiveStyle::with_stroke(FRAME_COLOR, 1))
                    .draw(target)?;
            }

            let top = if row > 0 { y0 + 1 } else { y0 };
            let fg = if Some(i) == self.index {
                let height = (y1 - top) as u32;
                let point = Point::new(left, top);
                let size = Size::new(area.size.width, height);
                Rectangle::new(point, size)
                    .into_styled(PrimitiveStyle::with_fill(Rgb565::WHITE))
                    .draw(target)?;
                Rgb565::BLACK
            } else {
                Rgb565::WHITE
            };

            Text::with_text_style(
                label,
                Point::new(center_x, (top + y1) / 2),
                MonoTextStyle::new(&FONT_6X10, fg),
                text_style,
            )
            .draw(target)?;
        }
        Ok(())
    }
}
