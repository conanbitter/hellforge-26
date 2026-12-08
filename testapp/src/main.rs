#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::num::NonZeroU32;

use anyhow::Context;
use glow::HasContext;
use glutin::{
    config::{ConfigTemplateBuilder, GlConfig},
    context::{ContextApi, ContextAttributesBuilder, NotCurrentGlContext, PossiblyCurrentContext},
    display::{GetGlDisplay, GlDisplay},
    surface::{GlSurface, Surface, SurfaceAttributesBuilder, SwapInterval, WindowSurface},
};
use glutin_winit::{DisplayBuilder, GlWindow};
use raw_window_handle::HasWindowHandle;
use rfd::{AsyncMessageDialog, MessageButtons, MessageLevel};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{Window, WindowId},
};

enum UserEvent {
    ExitRequested,
}

struct AppState {
    gl: glow::Context,
    surface: Surface<WindowSurface>,
    context: PossiblyCurrentContext,

    window: Window,
    event_proxy: EventLoopProxy<UserEvent>,
}

struct App {
    state: Option<AppState>,
    proxy: EventLoopProxy<UserEvent>,
}

impl AppState {
    fn render(&self) -> anyhow::Result<()> {
        unsafe {
            self.gl.clear_color(0.1, 0.4, 0.5, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT);
        }
        self.window.pre_present_notify();
        self.surface.swap_buffers(&self.context)?;
        self.window.request_redraw();
        Ok(())
    }

    fn resize(&self, new_width: u32, new_height: u32) {
        self.surface.resize(
            &self.context,
            NonZeroU32::new(new_width).unwrap(),
            NonZeroU32::new(new_height).unwrap(),
        );
        unsafe {
            self.gl.viewport(0, 0, new_width as i32, new_height as i32);
        }
    }

    fn error_nowindow(message: &str) {
        let dialog = AsyncMessageDialog::new()
            .set_title("Error")
            .set_description(message)
            .set_level(MessageLevel::Error)
            .set_buttons(MessageButtons::Ok)
            .show();

        std::thread::spawn(move || {
            futures::executor::block_on(dialog);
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
}

impl App {
    fn new_window(&mut self, event_loop: &ActiveEventLoop) -> anyhow::Result<AppState> {
        let attributes = Window::default_attributes()
            .with_title("HellForge")
            .with_inner_size(PhysicalSize::new(960, 540))
            .with_visible(false);

        //let window = event_loop.create_window(attributes)?;
        let template = ConfigTemplateBuilder::new();
        let display_builder = DisplayBuilder::new().with_window_attributes(Some(attributes));
        let (mut window, gl_config) = display_builder
            .build(event_loop, template, |configs| {
                configs
                    .reduce(|accum, config| {
                        if config.num_samples() > accum.num_samples() {
                            config
                        } else {
                            accum
                        }
                    })
                    .unwrap()
            })
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;

        let window = window.take().context("Window was not created")?;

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

        let raw_window_handle = window.window_handle().context("Failed to get window handle")?.as_raw();

        let gl_display = gl_config.display();
        let context_attrs = ContextAttributesBuilder::new()
            .with_context_api(ContextApi::OpenGl(Some(glutin::context::Version::new(3, 2))))
            .build(Some(raw_window_handle));

        let not_current_context = unsafe { gl_display.create_context(&gl_config, &context_attrs)? };

        let attrs = window.build_surface_attributes(SurfaceAttributesBuilder::new())?;

        let surface = unsafe { gl_display.create_window_surface(&gl_config, &attrs)? };

        let context = not_current_context.make_current(&surface)?;

        let _ = surface.set_swap_interval(&context, SwapInterval::Wait(NonZeroU32::new(1).unwrap()));

        let gl = unsafe { glow::Context::from_loader_function_cstr(|s| gl_display.get_proc_address(s) as *const _) };

        Ok(AppState {
            window,
            gl,
            context,
            surface,
            event_proxy: self.proxy.clone(),
        })
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            match self.new_window(event_loop) {
                Ok(state) => self.state = Some(state),
                Err(err) => AppState::error_nowindow(&err.to_string()),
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
}

fn main() -> anyhow::Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let proxy = event_loop.create_proxy();
    let mut app = App { state: None, proxy };
    event_loop.run_app(&mut app)?;
    Ok(())
}
