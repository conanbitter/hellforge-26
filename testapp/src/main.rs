#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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
}

struct App {
    state: Option<AppState>,
    proxy: EventLoopProxy<UserEvent>,
}

impl AppState {
    fn render(&self) -> anyhow::Result<()> {
        self.graphics.update(&self.frame);
        self.window.pre_present_notify();
        self.graphics.present()?;
        self.window.request_redraw();
        Ok(())
    }

    fn resize(&self, new_width: u32, new_height: u32) {
        self.graphics.resize(new_width, new_height);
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
    fn new_window(&mut self, event_loop: &ActiveEventLoop, width: u32, height: u32) -> anyhow::Result<AppState> {
        let attributes = Window::default_attributes()
            .with_title("HellForge")
            .with_inner_size(PhysicalSize::new(width as i32, height as i32))
            .with_visible(false);

        let (window, graphics) = Graphics::new(attributes, event_loop)?;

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

        let mut frame = Image::new(320, 180);
        frame.fill(Color::from_rgba(100, 150, 200, 255));
        frame.put_pixel(200, 100, Color::WHITE);
        for x in 0..320 as i64 {
            let y = x % 180 as i64;
            frame.put_pixel(x, y, Color::WHITE);
        }

        Ok(AppState {
            graphics,
            window,
            event_proxy: self.proxy.clone(),
            frame,
        })
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            match self.new_window(event_loop, 960, 540) {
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
    let proxy = event_loop.create_proxy();
    let mut app = App { state: None, proxy };
    event_loop.run_app(&mut app)?;
    Ok(())
}
