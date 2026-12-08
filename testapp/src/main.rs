use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

enum UserEvent {
    ExitRequested,
}

struct App {
    state: Option<Window>,
}

impl App {
    fn new_window(&mut self, event_loop: &ActiveEventLoop) -> anyhow::Result<Window> {
        let attributes = Window::default_attributes()
            .with_title("HellForge")
            .with_inner_size(PhysicalSize::new(960, 540))
            .with_visible(false);

        let window = event_loop.create_window(attributes)?;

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

        window.set_visible(true);

        Ok(window)
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            match self.new_window(event_loop) {
                Ok(state) => self.state = Some(state),
                Err(err) => println!("Error: {}", err),
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::ExitRequested => event_loop.exit(),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(app_state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }

            _ => (),
        }
    }
}

fn main() -> anyhow::Result<()> {
    let event_loop = EventLoop::<UserEvent>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App { state: None };
    event_loop.run_app(&mut app)?;
    Ok(())
}
