#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rfd::MessageDialogResult::No;
use smol_str::SmolStr;

use crate::pixanv::{BlitOptions, IRect, Image, InputButton};

mod pixanv;

struct TestApp {
    rect: IRect,
    test_image: pixanv::Image,
}

impl pixanv::Application for TestApp {
    fn load(&mut self, _ctx: &mut pixanv::AppContext) {
        self.test_image = Image::load("assets/calib.pim").unwrap();
        self.rect.x = 10;
        self.rect.y = 10;
        self.rect.width = self.test_image.width() as i32;
        self.rect.height = self.test_image.height() as i32;
    }

    fn update(&mut self, _dt: f32, ctx: &mut pixanv::AppContext) {
        if ctx.is_button_down(InputButton::KbArrowRight) {
            self.rect.width += 1;
        }
        if ctx.is_button_down(InputButton::KbArrowLeft) {
            self.rect.width -= 1;
        }
        if ctx.is_button_down(InputButton::KbArrowDown) {
            self.rect.height += 1;
        }
        if ctx.is_button_down(InputButton::KbArrowUp) {
            self.rect.height -= 1;
        }
    }

    fn draw(&mut self, ctx: &mut pixanv::AppContext) {
        //ctx.frame().put_pixel(self.x, self.y, pixanv::Color::WHITE);
        ctx.frame().fill(pixanv::Color::from_rgba(100, 150, 200, 255));
        let opt = BlitOptions {
            //tint: pixanv::Color::from_rgba(100, 150, 200, 255),
            ..Default::default()
        };
        ctx.frame().blit_scaled(&self.test_image, self.rect, None, Some(opt));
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
        rect: Default::default(),
        test_image: Default::default(),
    };

    pixanv::AppWindow::run(config, app);
}
