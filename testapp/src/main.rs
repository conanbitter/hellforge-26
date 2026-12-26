#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::{Duration, Instant};

use pixanv::{Color, CursorMode, Font, Image, InputAxis, InputButton};

use crate::rotozoom::TestRotoZoom;

mod rotozoom;

const FPS_PERIOD: Duration = Duration::from_millis(500);

enum Test {
    RotoZoom,
    BunnyMark,
}

struct TestApp {
    test_rz: TestRotoZoom,
    bunny_images: Vec<Image>,
    cursor_image: Image,

    gui_font: Font,

    frame_count: u64,
    fps_time: Instant,
    fps: u64,

    mx: f64,
    my: f64,

    current_test: Test,
}

const BG_COLOR: Color = Color::from_rgba(100, 150, 200, 255);
const FRAME_WIDTH: i32 = 640;
const FRAME_HEIGHT: i32 = 360;

impl pixanv::Application for TestApp {
    fn load(&mut self, _ctx: &mut pixanv::AppContext) -> anyhow::Result<()> {
        self.test_rz.load()?;
        self.test_rz.set_frame(FRAME_WIDTH, FRAME_HEIGHT);
        self.test_rz.update();

        for i in 1..=7 {
            self.bunny_images.push(Image::load(format!("assets/bunny{}.pim", i))?);
        }
        self.cursor_image = Image::load("assets/cursor.pim")?;
        self.gui_font = Font::load("assets/font.pfn")?;
        self.fps_time = Instant::now();
        _ctx.set_cursor_mode(CursorMode::Sticky);
        Ok(())
    }

    fn update(&mut self, _dt: f64, ctx: &mut pixanv::AppContext) -> anyhow::Result<()> {
        match self.current_test {
            Test::RotoZoom => self.test_rz.update(),
            Test::BunnyMark => {
                if ctx.is_button_down(InputButton::KbArrowDown) {}
                if ctx.is_button_down(InputButton::KbArrowUp) {}
            }
        };

        Ok(())
    }

    fn draw(&mut self, _a: f64, ctx: &mut pixanv::AppContext) -> anyhow::Result<()> {
        match self.current_test {
            Test::RotoZoom => self.test_rz.draw(ctx.frame()),
            Test::BunnyMark => {
                ctx.frame().fill(BG_COLOR);
            }
        };

        let (mut px, mut py) = (3 + 17, 2);
        (px, py) = ctx.frame().print(&self.gui_font, px, py, "Test: ");
        ctx.frame().print_color(
            &self.gui_font,
            px,
            py,
            match self.current_test {
                Test::RotoZoom => "RotoZoom",
                Test::BunnyMark => "BunnyMark",
            },
            Color::YELLOW,
        );
        py += 20;
        px = 3 + 24;

        (px, py) = ctx.frame().print(&self.gui_font, px, py, "FPS: ");
        ctx.frame()
            .print_color(&self.gui_font, px, py, &self.fps.to_string(), Color::YELLOW);
        py += 20;
        px = 3;

        (px, py) = ctx.frame().print(&self.gui_font, px, py, "V-sync: ");
        let vs = ctx.get_vsync();
        ctx.frame()
            .print_color(&self.gui_font, px, py, if vs { "ON" } else { "OFF" }, Color::YELLOW);

        match self.current_test {
            Test::RotoZoom => {
                ctx.frame().print_color(
                    &self.gui_font,
                    5,
                    FRAME_HEIGHT - 51,
                    "PgDn\nV\nAlt+Enter",
                    pixanv::Color::YELLOW,
                );
                ctx.frame().print(
                    &self.gui_font,
                    90,
                    FRAME_HEIGHT - 51,
                    "Next test\nToggle V-sync\nToggle fullscreen",
                );
            }
            Test::BunnyMark => {
                ctx.frame().print_color(
                    &self.gui_font,
                    5,
                    FRAME_HEIGHT - 115,
                    "Up\nShift+Up\nDown\nShift+Down\nPgDn\nV\nAlt+Enter",
                    pixanv::Color::YELLOW,
                );
                ctx.frame().print(
                    &self.gui_font,
                    90,
                    FRAME_HEIGHT - 115,
                    "Add 1 bunny\nAdd 10 bunnies\nRemove 1 bunny\nRemove 10 bunnies\nNext test\nToggle V-sync\nToggle fullscreen",
                );
            }
        }

        ctx.frame()
            .blit_simple(&self.cursor_image, self.mx as i32, self.my as i32);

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
        match btn {
            InputButton::KbEscape => ctx.request_exit(),
            InputButton::KbEnter if ctx.is_button_down(InputButton::KbAltLeft) => {
                ctx.toggle_fullscreen();
            }
            InputButton::KbKeyV => ctx.toggle_vsync(),
            InputButton::KbPageDown => match self.current_test {
                Test::RotoZoom => self.current_test = Test::BunnyMark,
                Test::BunnyMark => self.current_test = Test::RotoZoom,
            },
            _ => {}
        }
    }

    fn axis_move(&mut self, _axis: InputAxis, _dist: f64, _ctx: &mut pixanv::AppContext) {
        match _axis {
            InputAxis::MouseX => self.mx = (self.mx + _dist).clamp(0.0, FRAME_WIDTH as f64),
            InputAxis::MouseY => self.my = (self.my + _dist).clamp(0.0, FRAME_HEIGHT as f64),
            _ => {}
        };
    }
}

fn main() {
    let config = pixanv::AppConfig {
        width: FRAME_WIDTH as u32,
        height: FRAME_HEIGHT as u32,
        initial_scale: 2,
        title: String::from("Test App"),
        fullscreen: false,
        vsync: true,
        ..Default::default()
    };

    let app = TestApp {
        test_rz: Default::default(),
        bunny_images: vec![],
        cursor_image: Default::default(),
        gui_font: Default::default(),
        frame_count: 0,
        fps_time: Instant::now(),
        fps: 0,
        mx: 640.0 / 2.0,
        my: 360.0 / 2.0,
        current_test: Test::RotoZoom,
    };

    pixanv::AppWindow::run(config, app);
}
