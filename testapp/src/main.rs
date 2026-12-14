#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod pixanv;

struct TestApp {
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
}

impl pixanv::Application for TestApp {
    fn load(&mut self, ctx: &mut pixanv::AppContext) {
        ctx.frame().fill(pixanv::Color::from_rgba(100, 150, 200, 255));
    }

    fn update(&mut self, _dt: f32, ctx: &mut pixanv::AppContext) {
        self.x += self.dx;
        if self.x < 0 || self.x >= ctx.frame().width() as i32 {
            self.dx = -self.dx;
            self.x += self.dx * 2;
        }
        self.y += self.dy;
        if self.y < 0 || self.y >= ctx.frame().height() as i32 {
            self.dy = -self.dy;
            self.y += self.dy * 2;
        }
    }

    fn draw(&mut self, ctx: &mut pixanv::AppContext) {
        ctx.frame().put_pixel(self.x, self.y, pixanv::Color::WHITE);
    }
}

fn main() {
    let config = pixanv::AppConfig {
        initial_scale: 3,
        title: String::from("Test App"),
        ..Default::default()
    };

    let app = TestApp {
        x: 0,
        y: 0,
        dx: 1,
        dy: 1,
    };

    pixanv::AppWindow::run(config, app);
}
