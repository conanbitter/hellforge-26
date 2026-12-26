use std::f32::consts::PI;

use pixanv::Image;
use vector2d::Vector2D;

const ANGLE_SPEED: f32 = 0.01;

const ZOOM_SPEED: f32 = 0.015;
const ZOOM_MIN: f32 = 0.1;
const ZOOM_MAX: f32 = 1.2;
const ZOOM_ZERO: f32 = (ZOOM_MAX + ZOOM_MIN) / 2.0;
const ZOOM_RADIUS: f32 = ZOOM_ZERO - ZOOM_MIN;

const FLY_SPEED: f32 = 0.007;
const FLY_RADIUS: f32 = 100.0;

fn rotate_vector(vec: Vector2D<f32>, sin: f32, cos: f32) -> Vector2D<f32> {
    Vector2D {
        x: vec.x * cos + vec.y * sin,
        y: -vec.x * sin + vec.y * cos,
    }
}

fn wrap_angle(val: &mut f32) {
    if *val > PI * 2.0 {
        *val -= PI * 2.0;
    }
}

#[derive(Default)]
pub struct TestRotoZoom {
    src_image: Image,
    image_origin: Vector2D<f32>,

    angle: f32,
    zoom_phase: f32,
    fly_phase: f32,

    center: Vector2D<f32>,
    zoom: f32,
    fly_offset: Vector2D<f32>,
    frame_width: i32,
    frame_height: i32,
}

impl TestRotoZoom {
    pub fn load(&mut self) -> anyhow::Result<()> {
        self.src_image = Image::load("assets/rotozoom.pim")?;
        self.image_origin = Vector2D::new(
            self.src_image.width() as f32 / 2.0,
            self.src_image.height() as f32 / 2.0,
        );
        Ok(())
    }

    pub fn update(&mut self) {
        self.angle += ANGLE_SPEED;
        wrap_angle(&mut self.angle);

        self.zoom_phase += ZOOM_SPEED;
        wrap_angle(&mut self.zoom_phase);
        self.zoom = self.zoom_phase.sin() * ZOOM_RADIUS + ZOOM_ZERO;

        self.fly_phase += FLY_SPEED;
        wrap_angle(&mut self.fly_phase);
        self.fly_offset = Vector2D::new(self.fly_phase.sin() * FLY_RADIUS, self.fly_phase.cos() * FLY_RADIUS);
    }

    pub fn draw(&self, image: &mut Image) {
        let sin = self.angle.sin();
        let cos = self.angle.cos();
        let total_offset = self.center + self.fly_offset;

        for y in 0..self.frame_height {
            for x in 0..self.frame_width {
                let mut point = Vector2D::new(x as f32, y as f32);

                point -= total_offset;
                point = rotate_vector(point, sin, cos);
                point *= self.zoom;
                point += self.image_origin;

                let color = self.src_image.sample(
                    point.x / self.src_image.width() as f32,
                    point.y / self.src_image.height() as f32,
                );
                image.put_pixel(x, y, color);
            }
        }
    }

    pub fn set_frame(&mut self, frame_width: i32, frame_height: i32) {
        self.center = Vector2D::new(frame_width as f32 / 2.0, frame_height as f32 / 2.0);
        self.frame_width = frame_width;
        self.frame_height = frame_height;
    }
}
