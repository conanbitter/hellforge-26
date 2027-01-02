use std::time::{Duration, Instant};

use rfd::{AsyncMessageDialog, MessageButtons, MessageLevel};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::{DeviceEvent, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy},
    window::{CursorGrabMode, Fullscreen, Window, WindowId},
};

use super::{
    color::Color,
    content::Content,
    font::{Font, TextCursor},
    geometry::{EPSILON, IRect, adjust_frame},
    gfx::Graphics,
    image::{BlitOptions, Image},
    input::{CursorMode, InputButton},
};

enum UserEvent {
    ExitRequested,
}

pub struct AppConfig {
    pub width: u32,
    pub height: u32,
    pub initial_scale: u32,
    pub integer_scaling: bool,
    pub title: String,
    pub border_color: Color,
    pub vsync: bool,
    pub fullscreen: bool,
    pub timestep: f64,
    pub content_root: String,
}

pub struct AppContext {
    graphics: Graphics,
    window: Window,
    frame: Image,
    integer_scaling: bool,
    viewport: IRect,
    buttons: [bool; InputButton::BUTTON_COUNT],
    event_proxy: EventLoopProxy<UserEvent>,
    mouse_pos: Option<(f64, f64)>,
    cursor_mode: CursorMode,
    content: Content,
}

enum AppState {
    Config(AppConfig),
    Ready(Box<AppContext>),
    Exiting,
}

pub trait Application {
    fn load(&mut self, _ctx: &mut AppContext) -> anyhow::Result<()> {
        Ok(())
    }
    fn update(&mut self, _dt: f64, _ctx: &mut AppContext) -> anyhow::Result<()> {
        Ok(())
    }
    fn draw(&mut self, _a: f64, _ctx: &mut AppContext) -> anyhow::Result<()> {
        Ok(())
    }
    fn button_down(&mut self, _btn: InputButton, _ctx: &mut AppContext) {}
    fn button_up(&mut self, _btn: InputButton, _ctx: &mut AppContext) {}
    fn mouse_move(&mut self, _x: f64, _y: f64, _dx: f64, _dy: f64, _ctx: &mut AppContext) {}
}

pub struct AppWindow<A: Application> {
    state: AppState,
    proxy: EventLoopProxy<UserEvent>,
    window_width: u32,
    window_height: u32,
    app: A,
    last_time: Instant,
    time_dt: Duration,
    time_acc: Duration,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            width: 320,
            height: 200,
            initial_scale: 1,
            integer_scaling: true,
            title: String::from("Pixel Anvil"),
            border_color: Color::SIGNATURE_BLUE,
            vsync: true,
            fullscreen: false,
            timestep: 1.0 / 60.0,
            content_root: String::from("assets"),
        }
    }
}

impl AppContext {
    fn render(&self) -> anyhow::Result<()> {
        self.graphics.update(&self.frame);
        self.window.pre_present_notify();
        self.graphics.present()?;
        Ok(())
    }

    fn resize(&mut self, new_width: u32, new_height: u32) {
        let viewport = adjust_frame(
            new_width,
            new_height,
            self.frame.width(),
            self.frame.height(),
            self.integer_scaling,
        );
        self.graphics.resize(new_width, new_height, viewport);
        self.viewport = viewport;
    }

    #[inline]
    pub fn content(&self) -> &Content {
        &self.content
    }

    fn button_down(&mut self, btn: InputButton) {
        self.buttons[btn as usize] = true;
    }

    fn button_up(&mut self, btn: InputButton) {
        self.buttons[btn as usize] = false;
    }

    #[inline]
    pub fn is_button_down(&self, btn: InputButton) -> bool {
        self.buttons[btn as usize]
    }

    pub fn get_mouse_pos(&self) -> (f64, f64) {
        self.mouse_pos.unwrap_or((0.0, 0.0))
    }

    pub fn is_fullscreen(&self) -> bool {
        self.window.fullscreen().is_some()
    }

    pub fn set_fullscreen(&self, fs: bool) {
        self.window
            .set_fullscreen(if fs { Some(Fullscreen::Borderless(None)) } else { None });
    }

    pub fn toggle_fullscreen(&self) {
        let next = match self.window.fullscreen() {
            Some(_) => None,
            None => Some(Fullscreen::Borderless(None)),
        };
        self.window.set_fullscreen(next);
    }

    pub fn request_exit(&self) {
        let _ = self.event_proxy.send_event(UserEvent::ExitRequested);
    }

    #[inline]
    pub fn get_vsync(&self) -> bool {
        self.graphics.get_vsync()
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        self.graphics.set_vsync(vsync);
    }

    pub fn toggle_vsync(&mut self) {
        self.graphics.toggle_vsync();
    }

    pub fn set_cursor_mode(&mut self, mode: CursorMode) {
        match mode {
            CursorMode::Normal => {
                if self.window.set_cursor_grab(CursorGrabMode::None).is_ok() {
                    self.window.set_cursor_visible(true);
                    self.cursor_mode = mode;
                }
            }
            CursorMode::Hidden => {
                if self.window.set_cursor_grab(CursorGrabMode::None).is_ok() {
                    self.window.set_cursor_visible(false);
                    self.cursor_mode = mode;
                }
            }
            CursorMode::Sticky => {
                if self
                    .window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined))
                    .is_ok()
                {
                    self.window.set_cursor_visible(false);
                    self.mouse_pos = None;
                    self.cursor_mode = mode;
                }
            }
        }
    }

    #[inline]
    pub fn get_cursor_mode(&self) -> CursorMode {
        self.cursor_mode
    }

    // from frame
    pub fn put_pixel(&mut self, x: i32, y: i32, color: Color) {
        self.frame.put_pixel(x, y, color);
    }

    pub fn fill(&mut self, color: Color) {
        self.frame.fill(color);
    }

    pub fn blit_simple(&mut self, src: &Image, x: i32, y: i32) {
        self.frame.blit_simple(src, x, y);
    }

    pub fn blit(&mut self, src: &Image, x: i32, y: i32, fragment: Option<IRect>, options: Option<BlitOptions>) {
        self.frame.blit(src, x, y, fragment, options);
    }

    pub fn blit_scaled(&mut self, src: &Image, dst_rect: IRect, fragment: Option<IRect>, options: Option<BlitOptions>) {
        self.frame.blit_scaled(src, dst_rect, fragment, options);
    }

    pub fn print_color(&mut self, font: &Font, cursor: &mut TextCursor, text: &str, color: Color) {
        self.frame.print_color(font, cursor, text, color);
    }

    pub fn print(&mut self, font: &Font, cursor: &mut TextCursor, text: &str) {
        self.frame.print(font, cursor, text);
    }
}

fn try_get_timestep(config: f64) -> anyhow::Result<Duration> {
    let res = Duration::try_from_secs_f64(config)?;
    anyhow::ensure!(!res.is_zero(), "Update interval must be positive");
    Ok(res)
}

impl<A: Application> AppWindow<A> {
    pub fn run(config: AppConfig, app: A) {
        let event_loop = match EventLoop::<UserEvent>::with_user_event().build() {
            Ok(result) => result,
            Err(error) => {
                error_message(&error.to_string(), None);
                return;
            }
        };
        event_loop.set_control_flow(ControlFlow::Poll);

        let time_dt = match try_get_timestep(config.timestep) {
            Ok(val) => val,
            Err(err) => {
                error_message(&err.to_string(), None);
                return;
            }
        };

        let mut app = AppWindow {
            last_time: Instant::now(),
            time_dt,
            time_acc: Duration::ZERO,
            state: AppState::Config(config),
            proxy: event_loop.create_proxy(),
            window_width: 0,
            window_height: 0,
            app,
        };

        match event_loop.run_app(&mut app) {
            Ok(_) => {}
            Err(error) => {
                app.state = AppState::Exiting;
                error_message(&error.to_string(), Some(&app.proxy));
            }
        };
    }

    fn render(&mut self) -> anyhow::Result<()> {
        let AppState::Ready(state) = &mut self.state else {
            return Ok(());
        };

        let alpha = self.time_acc.as_secs_f64() / self.time_dt.as_secs_f64();
        self.app.draw(alpha, state)?;
        state.render()?;
        Ok(())
    }

    fn exit_on_error(&mut self, result: anyhow::Result<()>) -> bool {
        if let Err(err) = result {
            self.state = AppState::Exiting;
            error_message(&format!("{err:#}"), Some(&self.proxy));
            return true;
        };
        false
    }
}

impl<A: Application> ApplicationHandler<UserEvent> for AppWindow<A> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let AppState::Config(config) = &self.state else {
            return;
        };

        let mut app_data = match new_window(event_loop, config, &self.proxy) {
            Ok(res) => res,
            Err(err) => {
                self.state = AppState::Exiting;
                error_message(&format!("{err:#}"), Some(&self.proxy));
                return;
            }
        };

        // Resize and render first frame
        let size = app_data.window.inner_size();
        app_data.resize(size.width, size.height);
        if let Err(err) = app_data.render() {
            self.state = AppState::Exiting;
            error_message(&format!("{err:#}"), Some(&self.proxy));
        };
        app_data.window.set_visible(true);

        let load_res = self.app.load(&mut app_data);
        if self.exit_on_error(load_res) {
            return;
        }

        self.last_time = Instant::now();

        self.state = AppState::Ready(Box::new(app_data));
        self.window_width = size.width;
        self.window_height = size.height;
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ExitRequested => event_loop.exit(),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let AppState::Ready(state) = &mut self.state else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            WindowEvent::Resized(size) => {
                if size.width > 0
                    && size.height > 0
                    && (size.width != self.window_width || size.height != self.window_height)
                {
                    state.resize(size.width, size.height);
                    self.window_width = size.width;
                    self.window_height = size.height;
                }
            }

            WindowEvent::RedrawRequested => {
                let draw_res = self.render();
                self.exit_on_error(draw_res);
            }

            WindowEvent::MouseInput {
                state: mouse_state,
                button,
                ..
            } => {
                let input = match button {
                    winit::event::MouseButton::Left => InputButton::MouseLeft,
                    winit::event::MouseButton::Right => InputButton::MouseRight,
                    winit::event::MouseButton::Middle => InputButton::MouseMiddle,
                    winit::event::MouseButton::Back => InputButton::MouseBack,
                    winit::event::MouseButton::Forward => InputButton::MouseForward,
                    winit::event::MouseButton::Other(_) => return,
                };
                match mouse_state {
                    winit::event::ElementState::Pressed => {
                        state.button_down(input);
                        self.app.button_down(input, state);
                    }
                    winit::event::ElementState::Released => {
                        state.button_up(input);
                        self.app.button_up(input, state);
                    }
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                let new_x =
                    (position.x - state.viewport.x as f64) * state.frame.width() as f64 / state.viewport.width as f64;
                let new_y =
                    (position.y - state.viewport.y as f64) * state.frame.height() as f64 / state.viewport.height as f64;

                let (dx, dy) = if let Some((old_x, old_y)) = state.mouse_pos {
                    (new_x - old_x, new_y - old_y)
                } else {
                    (0.0, 0.0)
                };

                state.mouse_pos = Some((new_x, new_y));

                self.app.mouse_move(new_x, new_y, dx, dy, state);
            }

            WindowEvent::MouseWheel { delta, phase, .. } => {
                if phase == TouchPhase::Moved {
                    let (x, y) = match delta {
                        MouseScrollDelta::LineDelta(x, y) => (x as f64, y as f64),
                        MouseScrollDelta::PixelDelta(PhysicalPosition { x, y }) => (x, y),
                    };
                    if x.abs() > EPSILON {
                        if x > 0.0 {
                            self.app.button_down(InputButton::WheelRight, state);
                            self.app.button_up(InputButton::WheelRight, state);
                        } else {
                            self.app.button_down(InputButton::WheelLeft, state);
                            self.app.button_up(InputButton::WheelLeft, state);
                        }
                    }
                    if y.abs() > EPSILON {
                        if y > 0.0 {
                            self.app.button_down(InputButton::WheelUp, state);
                            self.app.button_up(InputButton::WheelUp, state);
                        } else {
                            self.app.button_down(InputButton::WheelDown, state);
                            self.app.button_up(InputButton::WheelDown, state);
                        }
                    }
                }
            }

            WindowEvent::KeyboardInput { event, .. } => {
                if event.repeat {
                    return;
                }
                let winit::keyboard::PhysicalKey::Code(key_code) = event.physical_key else {
                    return;
                };
                let Ok(button) = InputButton::try_from(key_code) else {
                    return;
                };
                match event.state {
                    winit::event::ElementState::Pressed => {
                        state.button_down(button);
                        self.app.button_down(button, state);
                    }
                    winit::event::ElementState::Released => {
                        state.button_up(button);
                        self.app.button_up(button, state);
                    }
                }
            }

            WindowEvent::Focused(false) => state.buttons.fill(false),

            _ => (),
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        let AppState::Ready(state) = &mut self.state else {
            return;
        };

        if state.cursor_mode == CursorMode::Sticky
            && let DeviceEvent::MouseMotion { delta: (dx, dy) } = event
        {
            self.app.mouse_move(0.0, 0.0, dx, dy, state);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        let AppState::Ready(state) = &mut self.state else {
            return;
        };

        let now = Instant::now();
        self.time_acc += now
            .saturating_duration_since(self.last_time)
            .min(Duration::from_millis(250));
        self.last_time = now;

        let mut res: anyhow::Result<()> = Ok(());

        while self.time_acc >= self.time_dt {
            match self.app.update(self.time_dt.as_secs_f64(), state) {
                Ok(_) => {}
                Err(err) => {
                    res = Err(err);
                    break;
                }
            }
            self.time_acc -= self.time_dt;
        }

        if res.is_ok() {
            state.window.request_redraw();
        }

        self.exit_on_error(res);
    }
}

fn error_message(message: &str, proxy: Option<&EventLoopProxy<UserEvent>>) {
    let dialog = AsyncMessageDialog::new()
        .set_title("Error")
        .set_description(message)
        .set_level(MessageLevel::Error)
        .set_buttons(MessageButtons::Ok)
        .show();

    let proxy = proxy.cloned();

    std::thread::spawn(move || {
        futures::executor::block_on(dialog);
        if let Some(proxy) = proxy {
            let _ = proxy.send_event(UserEvent::ExitRequested);
        }
    });
}

fn new_window(
    event_loop: &ActiveEventLoop,
    config: &AppConfig,
    proxy: &EventLoopProxy<UserEvent>,
) -> anyhow::Result<AppContext> {
    let window_width = (config.width * config.initial_scale) as i32;
    let window_height = (config.height * config.initial_scale) as i32;
    let frame_width = config.width;
    let frame_height = config.height;

    let mut attributes = Window::default_attributes()
        .with_title(&config.title)
        .with_inner_size(PhysicalSize::new(window_width, window_height))
        .with_min_inner_size(PhysicalSize::new(frame_width, frame_height))
        .with_visible(false); // window is hidden until first frame rendered

    if config.fullscreen {
        attributes = attributes.with_fullscreen(Some(Fullscreen::Borderless(None)));
    }

    let (window, graphics) = Graphics::new(
        attributes,
        event_loop,
        config.width,
        config.height,
        config.border_color,
        config.vsync,
    )?;

    // Center window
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
    frame.fill(Color::BLACK);

    Ok(AppContext {
        graphics,
        window,
        frame,
        integer_scaling: config.integer_scaling,
        viewport: IRect {
            x: 0,
            y: 0,
            width: window_width,
            height: window_height,
        },
        buttons: [false; InputButton::BUTTON_COUNT],
        event_proxy: proxy.clone(),
        mouse_pos: None,
        cursor_mode: CursorMode::Normal,
        content: Content::new(&config.content_root),
    })
}
