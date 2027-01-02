use pixanv::{AppContext, Image};

struct Bunny {
    color: usize,
    x: i32,
    y: i32,
    dx: i32,
    dy: i32,
}

#[derive(Default)]
pub struct TestBunnyMark {
    images: Vec<Image>,
    frame_width: i32,
    frame_height: i32,
    bunnies: Vec<Bunny>,
    bunny_width: i32,
    bunny_height: i32,
}

const SPAWN_BORDER: i32 = 10;

impl TestBunnyMark {
    pub fn load(&mut self, ctx: &AppContext) -> pixanv::Result<()> {
        for i in 1..=7 {
            self.images.push(ctx.content().load(&format!("bunny{}.pim", i))?);
        }
        self.bunny_width = self.images[0].width() as i32;
        self.bunny_height = self.images[0].height() as i32;

        for _ in 0..10 {
            self.add_bunny();
        }

        Ok(())
    }

    pub fn update(&mut self) {
        for bunny in self.bunnies.iter_mut() {
            if bunny.x + bunny.dx + self.bunny_width > self.frame_width || bunny.x + bunny.dx < 0 {
                bunny.dx = -bunny.dx;
            }
            bunny.x += bunny.dx;

            if bunny.y + bunny.dy + self.bunny_height > self.frame_height || bunny.y + bunny.dy < 0 {
                bunny.dy = -bunny.dy;
            }
            bunny.y += bunny.dy;
        }
    }

    pub fn draw(&self, ctx: &mut pixanv::AppContext) {
        for bunny in &self.bunnies {
            ctx.blit_simple(&self.images[bunny.color], bunny.x, bunny.y);
        }
    }

    pub fn set_frame(&mut self, frame_width: i32, frame_height: i32) {
        self.frame_width = frame_width;
        self.frame_height = frame_height;
    }

    pub fn bunny_count(&self) -> usize {
        self.bunnies.len()
    }

    pub fn add_bunny(&mut self) {
        let speed_x = rand::random_range(1..=3);
        let speed_y = rand::random_range(1..=3);
        self.bunnies.push(Bunny {
            color: rand::random_range(0..self.images.len()),
            x: rand::random_range(SPAWN_BORDER..self.frame_width - self.bunny_width - SPAWN_BORDER),
            y: rand::random_range(SPAWN_BORDER..self.frame_height - self.bunny_height - SPAWN_BORDER),
            dx: if rand::random_bool(0.5) { speed_x } else { -speed_x },
            dy: if rand::random_bool(0.5) { speed_y } else { -speed_y },
        });
    }

    pub fn remove_bunny(&mut self, count: usize) {
        self.bunnies.truncate(self.bunnies.len().saturating_sub(count));
    }
}
