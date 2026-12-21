//! Hopper in Rust: the same screens as the OS repo's Lua test game `tests/ui/game/hopper.pda`
//! (pda.h revision 66): a Tiled map with a camera, a hero from a tileset with an animation and a
//! collision box, coins to pick up, a tune, sparks, a high score and a saved game.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::game::{self, Anim, Flip, GameBox, Layers, Map, Sheet, Sparks};
use pda::{menu, App, Color, Event, Font};

const SAVE: u16 = 1;

struct Hopper {
    map: Map,
    hero: Sheet,
    walk: Anim,
    p: GameBox,
    vx: i32,
    vy: i32,
    fx: i32,
    fy: i32,
    ground: bool,
    face: Flip,
    cam: (i32, i32),
    coins: i32,
    clock: u32,
    frame_box: GameBox,
}

impl Hopper {
    fn draw(&self) {
        pda::clear(Color::WHITE);
        self.map.draw(Layers::Below, self.cam);
        let frame = if !self.ground {
            3
        } else if self.vx != 0 {
            self.hero.anim_frame(self.walk, self.clock, true)
        } else {
            0
        };
        self.hero.draw(frame, self.p.x - self.frame_box.x - self.cam.0, self.p.y - self.frame_box.y - self.cam.1, self.face);
        self.map.draw(Layers::Above, self.cam);
        game::draw_particles(self.cam);
        pda::fill_rect(0, 0, 70, 12, Color::WHITE);
        pda::text(Font::Small, 2, 1, &format!("Coins: {}", self.coins), Color::BLACK);
    }

    fn frame(&mut self, dt: u32) {
        let dt = dt as i32;
        self.clock += dt as u32;
        let pad = game::pad();
        self.vx = pad.right as i32 - pad.left as i32;
        if self.vx != 0 {
            self.face = if self.vx < 0 { Flip::X } else { Flip::NONE };
        }
        if pad.a && self.ground {
            self.vy = -380; // pixels a second
            let _ = game::tune(1, "T200 O5 C16 G16", false);
        }
        self.vy = (self.vy + (900 * dt).div_euclid(1000)).min(300);
        // sub-pixel steps kept in 1/1000 pixel
        self.fx += self.vx * 80 * dt;
        self.fy += self.vy * dt;
        let (dx, dy) = (self.fx.div_euclid(1000), self.fy.div_euclid(1000));
        self.fx -= dx * 1000;
        self.fy -= dy * 1000;
        let hit = self.map.move_box(&mut self.p, dx, dy);
        if hit.bottom || hit.top {
            self.vy = 0;
        }
        self.ground = hit.bottom;
        for o in self.map.objects(Some("coin")) {
            let b = GameBox::new(o.x, o.y, o.w, o.h);
            if o.visible && self.p.overlaps(&b) {
                self.map.object_set(o.index, o.x, o.y, false);
                self.coins += 1;
                let sparks = Sparks { speed: 60, life_ms: 400, gravity: 120, size: 2, color: Color::BLACK, ..Sparks::default() };
                game::particles(o.x + 8, o.y + 8, 12, &sparks);
                let _ = game::tune(2, "T240 O6 E32 A32", false);
            }
        }
        game::step_particles(dt as u32);
        self.cam = self.map.camera(self.p.x + self.p.w / 2, self.p.y + self.p.h / 2, self.cam);
        self.draw();
    }
}

impl App for Hopper {
    fn start() -> Self {
        let map = Map::load("pkg:meadow.tmj").expect("meadow.tmj");
        let hero = Sheet::load("pkg:hero.tsj", 0, 0).expect("hero.tsj");
        let walk = hero.anim("walk").expect("walk");
        let frame_box = hero.frame_box(0);
        let start = map.objects(Some("player")).into_iter().next().expect("player");
        let p = GameBox::new(start.x, start.y - 15, 8, 15);
        let _ = menu::add("Game", SAVE, "Save", Some('S'));
        let app = Hopper { map, hero, walk, p, vx: 0, vy: 0, fx: 0, fy: 0, ground: false, face: Flip::NONE, cam: (0, 0), coins: 0, clock: 0, frame_box };
        let _ = game::frames(30);
        app.draw();
        app
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => self.draw(),
            Event::Frame { dt, .. } => self.frame(dt),
            Event::Menu(SAVE) => {
                // where the hero is, and the coins
                let _ = game::save(0, Some(format!("{} {} {}", self.p.x, self.p.y, self.coins).as_bytes()));
                game::add_score("coins", "Tester", self.coins, false);
            }
            _ => {}
        }
    }

    fn stop(&mut self) {
        let _ = game::frames(0);
    }
}

pda::app!(Hopper);
