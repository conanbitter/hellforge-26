#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rfd::MessageDialogResult::No;
use smol_str::SmolStr;

use crate::pixanv::{BlitOptions, Image, InputButton};

mod pixanv;

struct TestApp {
    x: i32,
    y: i32,
    test_image: pixanv::Image,
}

impl pixanv::Application for TestApp {
    fn load(&mut self, _ctx: &mut pixanv::AppContext) {
        self.test_image = Image::load("assets/test1.pim").unwrap();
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
    }

    fn draw(&mut self, ctx: &mut pixanv::AppContext) {
        //ctx.frame().put_pixel(self.x, self.y, pixanv::Color::WHITE);
        ctx.frame().fill(pixanv::Color::from_rgba(100, 150, 200, 255));
        let opt = BlitOptions {
            flip_x: true,
            flip_y: true,
            ..Default::default()
        };
        ctx.frame().blit(&self.test_image, self.x, self.y, None, Some(opt));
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
        test_image: Default::default(),
    };

    pixanv::AppWindow::run(config, app);
}
