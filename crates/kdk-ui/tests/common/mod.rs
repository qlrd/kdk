use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;

pub struct TestDisplay {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgb565>,
}

impl TestDisplay {
    pub fn new(width: u32, height: u32) -> Self {
        TestDisplay {
            width,
            height,
            pixels: vec![Rgb565::RED; (width * height) as usize],
        }
    }

    pub fn at(&self, x: u32, y: u32) -> Rgb565 {
        self.pixels[(y * self.width + x) as usize]
    }
}

impl OriginDimensions for TestDisplay {
    fn size(&self) -> Size {
        Size::new(self.width, self.height)
    }
}

impl DrawTarget for TestDisplay {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        for Pixel(p, c) in pixels {
            if p.x >= 0 && p.y >= 0 && (p.x as u32) < self.width && (p.y as u32) < self.height {
                self.pixels[(p.y as u32 * self.width + p.x as u32) as usize] = c;
            }
        }
        Ok(())
    }
}
