use std::cmp::min;

#[derive(Clone, Copy)]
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
