#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cmp::min;

use rfd::{AsyncMessageDialog, MessageButtons, MessageLevel};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};

use crate::{color::Color, gfx::Graphics, image::Image};

mod color;
mod gfx;
mod image;

enum UserEvent {
    ExitRequested,
}

struct AppState {
    graphics: Graphics,
    window: Window,
    event_proxy: EventLoopProxy<UserEvent>,
    frame: Image,
    integer_scaling: bool,
    viewport: IRect,
}

struct App {
    state: Option<AppState>,
    proxy: EventLoopProxy<UserEvent>,
    title: String,
    config: AppConfig,
}

struct AppConfig {
    width: u32,
    height: u32,
    initial_scale: u32,
    integer_scaling: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            width: 320,
            height: 200,
            initial_scale: 1,
            integer_scaling: true,
        }
    }
}

impl AppState {
    fn render(&self) -> anyhow::Result<()> {
        self.graphics.update(&self.frame);
        self.window.pre_present_notify();
        self.graphics.present()?;
        self.window.request_redraw();
        Ok(())
    }

    fn resize(&mut self, new_width: u32, new_height: u32) {
        let (viewport, frame_rect) = adjust_frame(
            new_width,
            new_height,
            self.frame.width,
            self.frame.height,
            self.integer_scaling,
        );
        self.graphics.resize(new_width, new_height, frame_rect);
        self.viewport = viewport;
    }

    fn error_nowindow(message: &str, proxy: &EventLoopProxy<UserEvent>) {
        let dialog = AsyncMessageDialog::new()
            .set_title("Error")
            .set_description(message)
            .set_level(MessageLevel::Error)
            .set_buttons(MessageButtons::Ok)
            .show();

        let proxy = proxy.clone();

        std::thread::spawn(move || {
            futures::executor::block_on(dialog);
            let _ = proxy.send_event(UserEvent::ExitRequested);
        });
    }

    fn error_exit(&self, message: &str) {
        let dialog = AsyncMessageDialog::new()
            .set_parent(&self.window)
            .set_title("Error")
            .set_description(message)
            .set_level(MessageLevel::Error)
            .set_buttons(MessageButtons::Ok)
            .show();

        let proxy = self.event_proxy.clone();

        std::thread::spawn(move || {
            futures::executor::block_on(dialog);
            let _ = proxy.send_event(UserEvent::ExitRequested);
        });
    }

    fn finish(&self) {
        self.graphics.finish();
    }
}

impl App {
    fn new(event_loop: &EventLoop<UserEvent>, title: &str, config: AppConfig) -> App {
        App {
            state: None,
            proxy: event_loop.create_proxy(),
            title: String::from(title),
            config,
        }
    }

    fn new_window(&mut self, event_loop: &ActiveEventLoop) -> anyhow::Result<AppState> {
        let window_width = (self.config.width * self.config.initial_scale) as i32;
        let window_height = (self.config.height * self.config.initial_scale) as i32;
        let frame_width = self.config.width;
        let frame_height = self.config.height;

        let attributes = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(PhysicalSize::new(window_width, window_height))
            .with_min_inner_size(PhysicalSize::new(frame_width, frame_height))
            .with_visible(false);

        let (window, graphics) = Graphics::new(attributes, event_loop, self.config.width, self.config.height)?;

        let target_monitor = window.current_monitor().or_else(|| window.available_monitors().next());

        if let Some(monitor) = target_monitor {
            let monitor_size = monitor.size();
            let window_size = window.outer_size();

            let x = (monitor_size.width.saturating_sub(window_size.width) / 2) as i32;
            let y = (monitor_size.height.saturating_sub(window_size.height) / 2) as i32;

            let monitor_pos = monitor.position();
            let centered_pos = PhysicalPosition::new(x + monitor_pos.x, y + monitor_pos.y);

            window.set_outer_position(centered_pos);
        }

        let mut frame = Image::new(frame_width, frame_height);
        frame.fill(Color::from_rgba(100, 120, 150, 255));
        for x in 0..frame_width as i64 {
            let y = x % frame_height as i64;
            frame.put_pixel(x, y, Color::WHITE);
        }

        Ok(AppState {
            graphics,
            window,
            event_proxy: self.proxy.clone(),
            frame,
            integer_scaling: self.config.integer_scaling,
            viewport: IRect {
                x: 0,
                y: 0,
                width: window_width,
                height: window_height,
            },
        })
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            match self.new_window(event_loop) {
                Ok(state) => self.state = Some(state),
                Err(err) => AppState::error_nowindow(&err.to_string(), &self.proxy),
            }
        }

        if let Some(state) = &mut self.state {
            let size = state.window.inner_size();
            state.resize(size.width, size.height);
            if let Err(err) = state.render() {
                state.error_exit(&err.to_string())
            };
            state.window.set_visible(true);
            state.window.request_redraw();
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ExitRequested => event_loop.exit(),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    state.resize(size.width, size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(err) = state.render() {
                    state.error_exit(&err.to_string())
                };
            }

            _ => (),
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        let Some(state) = self.state.take() else {
            return;
        };
        state.finish();
    }
}

fn main() -> anyhow::Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let config = AppConfig {
        initial_scale: 3,
        ..Default::default()
    };

    let mut app = App::new(&event_loop, "HellForge", config);
    event_loop.run_app(&mut app)?;
    Ok(())
}

#[derive(Clone, Copy)]
struct IRect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

#[derive(Clone, Copy)]
struct FRect {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

fn adjust_frame(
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
