use std::cmp::{max, min};

pub const EPSILON: f64 = 1e-10;

#[derive(Clone, Copy, Default, Debug)]
pub struct IRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy)]
pub struct FRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl IRect {
    pub fn move_to(self, x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            width: self.width,
            height: self.height,
        }
    }

    pub fn intersect(rect1: Self, rect2: Self) -> Option<Self> {
        let left = max(rect1.x, rect2.x);
        let top = max(rect1.y, rect2.y);
        let right = min(rect1.x + rect1.width, rect2.x + rect2.width);
        let bottom = min(rect1.y + rect1.height, rect2.y + rect2.height);

        let width = right - left;
        let height = bottom - top;

        if width > 0 && height > 0 {
            Some(Self {
                x: left,
                y: top,
                width,
                height,
            })
        } else {
            None
        }
    }
}

impl FRect {
    pub fn intersect(rect1: Self, rect2: Self) -> Option<Self> {
        let left = f32::max(rect1.x, rect2.x);
        let top = f32::max(rect1.y, rect2.y);
        let right = f32::min(rect1.x + rect1.width, rect2.x + rect2.width);
        let bottom = f32::min(rect1.y + rect1.height, rect2.y + rect2.height);

        let width = f32::max(right - left, 0.0);
        let height = f32::max(bottom - top, 0.0);

        if width > 0.0 && height > 0.0 {
            Some(Self {
                x: left,
                y: top,
                width,
                height,
            })
        } else {
            None
        }
    }
}

impl From<IRect> for FRect {
    fn from(value: IRect) -> Self {
        FRect {
            x: value.x as f32,
            y: value.y as f32,
            width: value.width as f32,
            height: value.height as f32,
        }
    }
}

pub fn adjust_frame(
    window_width: u32,
    window_height: u32,
    frame_width: u32,
    frame_height: u32,
    integer_scaling: bool,
) -> IRect {
    let scale_x = window_width as f64 / frame_width as f64;
    let scale_y = window_height as f64 / frame_height as f64;

    let mut scale = f64::min(scale_x, scale_y);

    if integer_scaling && scale > 1.0 {
        scale = scale.floor();
    }

    let width = (frame_width as f64 * scale).round() as i32;
    let height = (frame_height as f64 * scale).round() as i32;

    IRect {
        x: (window_width as i32 - width) / 2,
        y: (window_height as i32 - height) / 2,
        width,
        height,
    }
}
