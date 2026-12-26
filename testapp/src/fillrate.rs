use pixanv::{Color, Image};

#[derive(Default)]
pub struct TestFillrate {
    frame_width: i32,
    frame_height: i32,
    color: u16,
}

const COLOR_MAX: u16 = Color::WHITE.to_raw() + 1;

impl TestFillrate {
    pub fn load(&mut self) -> anyhow::Result<()> {
        self.color = rand::random_range(0..COLOR_MAX);
        Ok(())
    }

    pub fn update(&mut self) {
        self.color = (self.color + 1) % COLOR_MAX;
    }

    pub fn draw(&self, image: &mut Image) {
        let mut color = self.color;
        for y in 0..self.frame_height {
            for x in 0..self.frame_width {
                image.put_pixel(x, y, Color::from_raw(color));
                color = (color + 1) % COLOR_MAX;
            }
        }
    }

    pub fn set_frame(&mut self, frame_width: i32, frame_height: i32) {
        self.frame_width = frame_width;
        self.frame_height = frame_height;
    }
}
