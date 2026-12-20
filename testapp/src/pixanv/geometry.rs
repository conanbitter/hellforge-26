use std::cmp::{max, min};

use super::image::BlitOptions;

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

    pub fn intersect(rect1: Self, rect2: Self) -> Self {
        let left = max(rect1.x, rect2.x);
        let top = max(rect1.y, rect2.y);
        let right = min(rect1.x + rect1.width, rect2.x + rect2.width);
        let bottom = min(rect1.y + rect1.height, rect2.y + rect2.height);

        let width = right - left;
        let height = bottom - top;

        Self {
            x: left,
            y: top,
            width,
            height,
        }
    }
}

impl FRect {
    pub fn intersect(rect1: Self, rect2: Self) -> Self {
        let left = f32::max(rect1.x, rect2.x);
        let top = f32::max(rect1.y, rect2.y);
        let right = f32::min(rect1.x + rect1.width, rect2.x + rect2.width);
        let bottom = f32::min(rect1.y + rect1.height, rect2.y + rect2.height);

        let width = right - left;
        let height = bottom - top;

        Self {
            x: left,
            y: top,
            width,
            height,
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
) -> (IRect, FRect) {
    if window_width.is_multiple_of(frame_width)
        && window_height.is_multiple_of(frame_height)
        && window_width / frame_width == window_height / frame_height
    {
        let frame = FRect {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };

        let viewport = IRect {
            x: 0,
            y: 0,
            width: window_width as i32,
            height: window_height as i32,
        };

        (viewport, frame)
    } else if integer_scaling {
        let iscale = min(window_width / frame_width, window_height / frame_height);

        let view_width = (frame_width * iscale) as i32;
        let view_height = (frame_height * iscale) as i32;
        let viewport = IRect {
            x: (window_width as i32 - view_width) / 2,
            y: (window_height as i32 - view_height) / 2,
            width: view_width,
            height: view_height,
        };

        let x_offset = if (window_width as i32 - view_width) % 2 != 0 {
            -1.0 / window_width as f32
        } else {
            0.0
        };
        let y_offset = if (window_height as i32 - view_height) % 2 != 0 {
            -1.0 / window_height as f32
        } else {
            0.0
        };
        let frame = FRect {
            x: x_offset,
            y: y_offset,
            width: view_width as f32 / window_width as f32,
            height: view_height as f32 / window_height as f32,
        };

        (viewport, frame)
    } else {
        let window_ar = window_width as f32 / window_height as f32;
        let frame_ar = frame_width as f32 / frame_height as f32;
        if frame_ar < window_ar {
            let frame = FRect {
                x: 0.0,
                y: 0.0,
                width: frame_ar / window_ar,
                height: 1.0,
            };

            let view_width = (window_width as f32 * frame_ar) as i32;

            let viewport = IRect {
                x: (window_width as i32 - view_width) / 2,
                y: 0,
                width: view_width,
                height: window_height as i32,
            };

            (viewport, frame)
        } else {
            let frame = FRect {
                x: 0.0,
                y: 0.0,
                width: 1.0,
                height: window_ar / frame_ar,
            };

            let view_height = (window_height as f32 / frame_ar) as i32;

            let viewport = IRect {
                x: 0,
                y: (window_height as i32 - view_height) / 2,
                width: window_width as i32,
                height: view_height,
            };

            (viewport, frame)
        }
    }
}

pub fn transfer_changes(dst: &mut IRect, src_old: &IRect, src_new: &IRect, options: &BlitOptions) {
    if options.flip_x {
        dst.x += (src_old.width + src_old.x) - (src_new.width + src_new.x);
    } else {
        dst.x += src_new.x - src_old.x;
    }

    if options.flip_y {
        dst.y += (src_old.height + src_old.y) - (src_new.height + src_new.y);
    } else {
        dst.y += src_new.y - src_old.y;
    }

    dst.width += src_new.width - src_old.width;
    dst.height += src_new.height - src_old.height;
}

pub fn transfer_changes_scaled(
    dst: &mut FRect,
    src_old: &FRect,
    src_new: &FRect,
    options: &BlitOptions,
    orig_dst: &FRect,
    orig_src: &FRect,
) {
    let sx = orig_dst.width / orig_src.width;
    let sy = orig_dst.height / orig_src.height;
    if options.flip_x {
        dst.x += ((src_old.width + src_old.x) - (src_new.width + src_new.x)) * sx;
    } else {
        dst.x += (src_new.x - src_old.x) * sx;
    }

    if options.flip_y {
        dst.y += ((src_old.height + src_old.y) - (src_new.height + src_new.y)) * sy;
    } else {
        dst.y += (src_new.y - src_old.y) * sy;
    }

    dst.width += (src_new.width - src_old.width) * sx;
    dst.height += (src_new.height - src_old.height) * sx;
}
