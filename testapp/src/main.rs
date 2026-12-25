#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::{Duration, Instant};

use smol_str::SmolStr;

use pixanv::{BlitOptions, CursorMode, Font, IRect, Image, InputAxis, InputButton};

const FPS_PERIOD: Duration = Duration::from_millis(500);

struct TestApp {
    dst_rect: IRect,
    src_rect: IRect,
    test_image: Image,
    cursor_image: Image,
    test_font: Option<Font>,
    frame_count: u64,
    fps_time: Instant,
    fps: u64,
    mx: f64,
    my: f64,
}

impl pixanv::Application for TestApp {
    fn load(&mut self, _ctx: &mut pixanv::AppContext) -> anyhow::Result<()> {
        self.test_image = Image::load("assets/bunny1.pim")?;
        self.cursor_image = Image::load("assets/cursor.pim")?;
        self.dst_rect.x = 10;
        self.dst_rect.y = 10;
        self.dst_rect.width = self.test_image.width() as i32;
        self.dst_rect.height = self.test_image.height() as i32;
        self.src_rect = self.test_image.bounds();
        self.test_font = Some(Font::load("assets/font.pfn")?);
        self.fps_time = Instant::now();
        _ctx.set_cursor_mode(CursorMode::Sticky);
        Ok(())
    }

    fn update(&mut self, _dt: f64, ctx: &mut pixanv::AppContext) -> anyhow::Result<()> {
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
        Ok(())
    }

    fn draw(&mut self, _a: f64, ctx: &mut pixanv::AppContext) -> anyhow::Result<()> {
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
        ctx.frame()
            .print(self.test_font.as_ref().unwrap(), 10, 10, &format!("FPS: {}", self.fps));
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

        ctx.frame()
            .blit(&self.cursor_image, self.mx as i32, self.my as i32, None, None);

        self.frame_count += 1;
        if self.fps_time.elapsed() > FPS_PERIOD {
            if self.frame_count == 0 {
                self.fps = 0;
            } else {
                self.fps = (self.frame_count as f64 / self.fps_time.elapsed().as_secs_f64()).round() as u64;
            }
            self.frame_count = 0;
            self.fps_time = Instant::now();
        }
        Ok(())
    }

    fn button_down(&mut self, btn: InputButton, ctx: &mut pixanv::AppContext) {
        //println!("btn down \"{}\"", SmolStr::from(btn));
        match btn {
            InputButton::KbEscape => ctx.request_exit(),
            InputButton::KbEnter if ctx.is_button_down(InputButton::KbAltLeft) => {
                ctx.toggle_fullscreen();
            }
            InputButton::KbKeyV => ctx.toggle_vsync(),
            _ => {}
        }
    }

    fn button_up(&mut self, _btn: InputButton, _ctx: &mut pixanv::AppContext) {
        //println!("btn up \"{}\"", SmolStr::from(_btn));
    }

    fn axis_pos_change(&mut self, _axis: InputAxis, _pos: f64, _ctx: &mut pixanv::AppContext) {
        //println!("pos change {:?} {}", _axis, _pos);
    }

    fn axis_move(&mut self, _axis: InputAxis, _dist: f64, _ctx: &mut pixanv::AppContext) {
        match _axis {
            InputAxis::MouseX => self.mx = (self.mx + _dist).clamp(0.0, 640.0),
            InputAxis::MouseY => self.my = (self.my + _dist).clamp(0.0, 360.0),
            _ => {}
        };
        //println!("move {:?} {}", _axis, _dist);
    }
}

fn main() {
    let config = pixanv::AppConfig {
        width: 640,
        height: 360,
        initial_scale: 2,
        title: String::from("Test App"),
        fullscreen: false,
        vsync: true,
        ..Default::default()
    };

    let app = TestApp {
        dst_rect: Default::default(),
        src_rect: Default::default(),
        test_image: Default::default(),
        cursor_image: Default::default(),
        test_font: None,
        frame_count: 0,
        fps_time: Instant::now(),
        fps: 0,
        mx: 640.0 / 2.0,
        my: 360.0 / 2.0,
    };

    pixanv::AppWindow::run(config, app);
}
