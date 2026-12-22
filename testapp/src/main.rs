#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use smol_str::SmolStr;

use crate::pixanv::{BlitOptions, Font, IRect, Image, InputButton};

mod pixanv;

struct TestApp {
    dst_rect: IRect,
    src_rect: IRect,
    test_image: pixanv::Image,
    test_font: Option<pixanv::Font>,
}

impl pixanv::Application for TestApp {
    fn load(&mut self, _ctx: &mut pixanv::AppContext) {
        self.test_image = Image::load("assets/test1.pim").unwrap();
        self.dst_rect.x = 10;
        self.dst_rect.y = 10;
        self.dst_rect.width = self.test_image.width() as i32;
        self.dst_rect.height = self.test_image.height() as i32;
        self.src_rect = self.test_image.bounds();
        self.test_font = Some(Font::load("assets/font.pfn").unwrap());
    }

    fn update(&mut self, _dt: f32, ctx: &mut pixanv::AppContext) {
        if ctx.is_button_down(InputButton::KbArrowRight) {
            self.dst_rect.x += 1;
        }
        if ctx.is_button_down(InputButton::KbArrowLeft) {
            self.dst_rect.x -= 1;
        }
        if ctx.is_button_down(InputButton::KbArrowDown) {
            self.dst_rect.y += 1;
        }
        if ctx.is_button_down(InputButton::KbArrowUp) {
            self.dst_rect.y -= 1;
        }

        if ctx.is_button_down(InputButton::KbPageDown) {
            self.dst_rect.width += 1;
        }
        if ctx.is_button_down(InputButton::KbDelete) {
            self.dst_rect.width -= 1;
        }
        if ctx.is_button_down(InputButton::KbEnd) {
            self.dst_rect.height += 1;
        }
        if ctx.is_button_down(InputButton::KbHome) {
            self.dst_rect.height -= 1;
        }

        if ctx.is_button_down(InputButton::KbKeyD) {
            self.src_rect.x += 1;
        }
        if ctx.is_button_down(InputButton::KbKeyA) {
            self.src_rect.x -= 1;
        }
        if ctx.is_button_down(InputButton::KbKeyS) {
            self.src_rect.y += 1;
        }
        if ctx.is_button_down(InputButton::KbKeyW) {
            self.src_rect.y -= 1;
        }

        if ctx.is_button_down(InputButton::KbKeyL) {
            self.src_rect.width += 1;
        }
        if ctx.is_button_down(InputButton::KbKeyJ) {
            self.src_rect.width -= 1;
        }
        if ctx.is_button_down(InputButton::KbKeyK) {
            self.src_rect.height += 1;
        }
        if ctx.is_button_down(InputButton::KbKeyI) {
            self.src_rect.height -= 1;
        }
    }

    fn draw(&mut self, ctx: &mut pixanv::AppContext) {
        //ctx.frame().put_pixel(self.x, self.y, pixanv::Color::WHITE);
        ctx.frame().fill(pixanv::Color::from_rgba(100, 150, 200, 255));
        let opt = BlitOptions {
            //tint: pixanv::Color::from_rgba(100, 150, 200, 255),
            //flip_y: true,
            //flip_x: true,
            ..Default::default()
        };
        ctx.frame()
            .blit_scaled(&self.test_image, self.dst_rect, Some(self.src_rect), Some(opt));
        /*ctx.frame().blit(
            &self.test_image,
            self.dst_rect.x,
            self.dst_rect.y,
            Some(self.src_rect),
            Some(opt),
        );*/
        ctx.frame().print(
            self.test_font.as_ref().unwrap(),
            10,
            250,
            "Hello, world!\nThis is a next line.",
        );
        ctx.frame().print_color(
            self.test_font.as_ref().unwrap(),
            10,
            300,
            "This is a colored text",
            pixanv::Color::YELLOW,
        );
    }

    fn button_down(&mut self, btn: InputButton, _ctx: &mut pixanv::AppContext) {
        //println!("btn down \"{}\"", SmolStr::from(btn));
    }

    fn button_up(&mut self, btn: InputButton, _ctx: &mut pixanv::AppContext) {
        //println!("btn up \"{}\"", SmolStr::from(btn));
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
        dst_rect: Default::default(),
        src_rect: Default::default(),
        test_image: Default::default(),
        test_font: None,
    };

    pixanv::AppWindow::run(config, app);
}
