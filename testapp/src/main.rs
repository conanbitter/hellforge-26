#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use smol_str::SmolStr;

use crate::pixanv::{Image, InputButton};

mod pixanv;

struct TestApp {
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
    test_image: pixanv::Image,
}

impl pixanv::Application for TestApp {
    fn load(&mut self, ctx: &mut pixanv::AppContext) {
        self.test_image = Image::load("assets/test2.pim").unwrap();
        /*for y in 0..self.test_image.height() as i32 {
            for x in 0..self.test_image.width() as i32 {
                let c = self.test_image.get_pixel(x, y);
                if !c.is_transparent() {
                    ctx.frame().put_pixel(x + 10, y + 10, c);
                }
            }
        }*/
        self.x = 10;
        self.y = 10;
    }

    fn update(&mut self, _dt: f32, ctx: &mut pixanv::AppContext) {
        if ctx.is_button_down(InputButton::KbArrowRight) {
            self.x += 1;
        }
        if ctx.is_button_down(InputButton::KbArrowLeft) {
            self.x -= 1;
        }
        if ctx.is_button_down(InputButton::KbArrowDown) {
            self.y += 1;
        }
        if ctx.is_button_down(InputButton::KbArrowUp) {
            self.y -= 1;
        }
        /*self.x += self.dx;
        if self.x < 0 || self.x >= ctx.frame().width() as i32 {
            self.dx = -self.dx;
            self.x += self.dx * 2;
        }
        self.y += self.dy;
        if self.y < 0 || self.y >= ctx.frame().height() as i32 {
            self.dy = -self.dy;
            self.y += self.dy * 2;
        }*/
    }

    fn draw(&mut self, ctx: &mut pixanv::AppContext) {
        //ctx.frame().put_pixel(self.x, self.y, pixanv::Color::WHITE);
        ctx.frame().fill(pixanv::Color::from_rgba(100, 150, 200, 255));
        ctx.frame().blit(&self.test_image, self.x, self.y, None);
    }

    fn button_down(&mut self, btn: InputButton, _ctx: &mut pixanv::AppContext) {
        println!("btn down \"{}\"", SmolStr::from(btn));
    }

    fn button_up(&mut self, btn: InputButton, _ctx: &mut pixanv::AppContext) {
        println!("btn up \"{}\"", SmolStr::from(btn));
    }
}

fn main() {
    let config = pixanv::AppConfig {
        width: 640,
        height: 360,
        initial_scale: 2,
        title: String::from("Test App"),
        ..Default::default()
    };

    let app = TestApp {
        x: 0,
        y: 0,
        dx: 1,
        dy: 1,
        test_image: Default::default(),
    };

    pixanv::AppWindow::run(config, app);
}
