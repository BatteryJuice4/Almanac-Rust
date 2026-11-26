//! Hedgerow: an original maze-chase game. A hedgehog eats the berries in a garden maze
//! while three foxes hunt it; an acorn scares the foxes for a while, and a scared fox can
//! be caught. The direction buttons steer (or tap towards where to go).
//!
//! The game ticks on a timer only while play is on; the title, pause and game-over
//! screens wait for a button, so the device can sleep.
//!
//! The guide docs/ ("Making a game") quotes this file between the ANCHOR lines: keep them
//! when editing, and check the guide still reads right.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::{AlertKind, App, Color, Event, Font, Key};

// ---- The maze ------------------------------------------------------------------------

// ANCHOR: maze
const COLS: usize = 19;
const ROWS: usize = 17;
const T: i32 = 12; // tile size in pixels
const OX: i32 = 6; // the maze's top-left corner on the screen
const OY: i32 = 24;
const TICK_MS: u32 = 50;

/// '#' hedge, '.' berry, 'o' acorn, '-' the den's gate, 'W' the den, 'P' the hedgehog's
/// start, ' ' open ground. Row 8 runs off both sides (a tunnel through the hedge).
const MAZE: [&str; ROWS] = [
    "###################",
    "#o.......#.......o#",
    "#.##.###.#.###.##.#",
    "#.................#",
    "#.##.#.#####.#.##.#",
    "#....#...#...#....#",
    "####.###.#.###.####",
    "####.#.......#.####",
    "    ...##-##...    ",
    "####.#.#WWW#.#.####",
    "#....#.#####.#....#",
    "#.##.###.#.###.##.#",
    "#o.#.....P.....#.o#",
    "##.#.#.#####.#.#.##",
    "#....#...#...#....#",
    "#.................#",
    "###################",
];

const GATE: (i32, i32) = (9, 7); // the tile just outside the gate
const DEN: (i32, i32) = (9, 9);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Hedge,
    Open,
    Berry,
    Acorn,
    Gate,
    Den,
}
// ANCHOR_END: maze

// ---- Pictures (12 x 12, 1 bit) ---------------------------------------------------------

// ANCHOR: sprite
const fn sprite(rows: [&str; 12]) -> [u8; 24] {
    let mut out = [0u8; 24];
    let mut r = 0;
    while r < 12 {
        let b = rows[r].as_bytes();
        let mut c = 0;
        while c < 12 {
            if b[c] == b'#' {
                out[r * 2 + c / 8] |= 0x80 >> (c % 8);
            }
            c += 1;
        }
        r += 1;
    }
    out
}
// ANCHOR_END: sprite

const fn mirror(s: [u8; 24]) -> [u8; 24] {
    let mut out = [0u8; 24];
    let mut r = 0;
    while r < 12 {
        let mut c = 0;
        while c < 12 {
            if s[r * 2 + c / 8] & (0x80 >> (c % 8)) != 0 {
                let m = 11 - c;
                out[r * 2 + m / 8] |= 0x80 >> (m % 8);
            }
            c += 1;
        }
        r += 1;
    }
    out
}

/// Leaves inside a hedge; its edges along the paths are drawn as lines (draw_tile).
const HEDGE: [u8; 24] = sprite([
    "............",
    "..#.....#...",
    ".###...###..",
    "..#.....#...",
    "......#.....",
    ".....###....",
    "......#.....",
    "..#.......#.",
    ".###.....###",
    "..#.......#.",
    "......#.....",
    "............",
]);

// ANCHOR: hog
const HOG_RIGHT: [u8; 24] = sprite([
    "...#.#.#....",
    ".#.#.#.#.#..",
    "..#######...",
    "#.########..",
    ".##########.",
    "#######.###.",
    ".###########",
    "###########.",
    ".#########..",
    "..#.....#...",
    "..#.....#...",
    "............",
]);
const HOG_LEFT: [u8; 24] = mirror(HOG_RIGHT);
// ANCHOR_END: hog

const FOX: [u8; 24] = sprite([
    "##........##",
    "###......###",
    "############",
    "############",
    "##..####..##",
    "##..####..##",
    "############",
    ".##########.",
    "..###..###..",
    "...######...",
    "....####....",
    ".....##.....",
]);

const FOX_SCARED: [u8; 24] = sprite([
    "##........##",
    "#.#......#.#",
    "#..######..#",
    "#..........#",
    "#.##....##.#",
    "#..........#",
    "#.#.#..#.#.#",
    "#..#.##.#..#",
    ".#........#.",
    "..#......#..",
    "...#....#...",
    "....####....",
]);

const FOX_EYES: [u8; 24] = sprite([
    "............",
    "............",
    "............",
    "............",
    "..##....##..",
    ".####..####.",
    ".####..####.",
    "..##....##..",
    "............",
    "............",
    "............",
    "............",
]);

const ACORN: [u8; 24] = sprite([
    "............",
    ".....##.....",
    "...######...",
    "..########..",
    "..#.#.#.#.#.",
    "..########..",
    "...#....#...",
    "...#....#...",
    "....#..#....",
    ".....##.....",
    "............",
    "............",
]);

// ---- Actors ---------------------------------------------------------------------------

// ANCHOR: actor
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    None,
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Left, Dir::Down, Dir::Right]; // tie-break order

    fn delta(self) -> (i32, i32) {
        match self {
            Dir::None => (0, 0),
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    fn reverse(self) -> Dir {
        match self {
            Dir::None => Dir::None,
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

/// Position: the centre pixel in maze coordinates (a tile's centre is col * 12 + 6).
#[derive(Clone, Copy)]
struct Actor {
    x: i32,
    y: i32,
    dir: Dir,
}

impl Actor {
    fn at(col: i32, row: i32) -> Actor {
        Actor {
            x: col * T + T / 2,
            y: row * T + T / 2,
            dir: Dir::None,
        }
    }
    fn tile(&self) -> (i32, i32) {
        (self.x.div_euclid(T), self.y.div_euclid(T))
    }
    fn centred(&self) -> bool {
        self.x.rem_euclid(T) == T / 2 && self.y.rem_euclid(T) == T / 2
    }
    fn step(&mut self) {
        let (dx, dy) = self.dir.delta();
        self.x += dx;
        self.y += dy;
        // Through the tunnel.
        let width = COLS as i32 * T;
        if self.x < -T / 2 {
            self.x += width;
        } else if self.x >= width + T / 2 {
            self.x -= width;
        }
    }
}
// ANCHOR_END: actor

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    InDen(u32), // waits until this tick of the round
    Leaving,
    Roam,
    Eyes, // caught: back to the den
}

#[derive(Clone, Copy)]
struct Fox {
    a: Actor,
    mode: Mode,
    scared: bool,
    corner: (i32, i32),
}

// ANCHOR: state
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Title,
    Starting(u32),
    Playing,
    Dying(u32),
    Cleared(u32),
    Paused,
    Over,
}
// ANCHOR_END: state

const MENU_NEW: u16 = 10;
const MENU_PAUSE: u16 = 11;
const MENU_ABOUT: u16 = 12;

// ---- The game -------------------------------------------------------------------------

struct Hedgerow {
    tiles: [[Tile; COLS]; ROWS],
    hog: Actor,
    facing_left: bool,
    want: Dir,
    foxes: [Fox; 3],
    score: u32,
    best: u32,
    lives: u32,
    level: u32,
    berries: u32,
    fright: u32,
    chain: u32,
    tick: u32,  // all ticks, for animation
    round: u32, // ticks since the round (re)started
    rng: u32,
    state: State,
    ticking: bool,
}

impl Hedgerow {
    // ANCHOR: loadbest
    fn new() -> Hedgerow {
        let best = pda::fs::read_to_string("best.txt")
            .ok()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(0);
        // ANCHOR_END: loadbest
        let mut g = Hedgerow {
            tiles: [[Tile::Open; COLS]; ROWS],
            hog: Actor::at(9, 12),
            facing_left: false,
            want: Dir::None,
            foxes: [Fox {
                a: Actor::at(9, 9),
                mode: Mode::InDen(0),
                scared: false,
                corner: (0, 0),
            }; 3],
            score: 0,
            best,
            lives: 3,
            level: 1,
            berries: 0,
            fright: 0,
            chain: 0,
            tick: 0,
            round: 0,
            rng: 0x2545_F491,
            state: State::Title,
            ticking: false,
        };
        g.load_maze();
        g.reset_round();
        g
    }

    // ANCHOR: load
    fn load_maze(&mut self) {
        self.berries = 0;
        for (r, line) in MAZE.iter().enumerate() {
            for (c, ch) in line.bytes().enumerate() {
                self.tiles[r][c] = match ch {
                    b'#' => Tile::Hedge,
                    b'.' => Tile::Berry,
                    b'o' => Tile::Acorn,
                    b'-' => Tile::Gate,
                    b'W' => Tile::Den,
                    _ => Tile::Open,
                };
                if ch == b'.' || ch == b'o' {
                    self.berries += 1;
                }
            }
        }
    }
    // ANCHOR_END: load

    /// Everyone back to the start (a new level, or after the hedgehog is caught).
    fn reset_round(&mut self) {
        self.hog = Actor::at(9, 12);
        self.want = Dir::None;
        self.facing_left = false;
        self.fright = 0;
        self.round = 0;
        let wait = 60u32.saturating_sub(self.level * 5).max(10);
        let corners = [(COLS as i32 - 2, -2), (1, -2), (1, ROWS as i32)];
        for (i, f) in self.foxes.iter_mut().enumerate() {
            *f = Fox {
                a: Actor::at(8 + i as i32, DEN.1),
                mode: Mode::InDen(i as u32 * wait * 2),
                scared: false,
                corner: corners[i],
            };
        }
    }

    fn new_game(&mut self) {
        self.score = 0;
        self.lives = 3;
        self.level = 1;
        self.load_maze();
        self.reset_round();
        self.state = State::Starting(30);
        self.draw_all();
        self.start_ticking();
    }

    fn random(&mut self) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng
    }

    fn tile(&self, c: i32, r: i32) -> Tile {
        if r < 0 || r >= ROWS as i32 {
            return Tile::Hedge;
        }
        self.tiles[r as usize][c.rem_euclid(COLS as i32) as usize]
    }

    fn hog_can(&self, d: Dir) -> bool {
        let (c, r) = self.hog.tile();
        let (dx, dy) = d.delta();
        matches!(
            self.tile(c + dx, r + dy),
            Tile::Open | Tile::Berry | Tile::Acorn
        )
    }

    fn fox_can(&self, f: &Fox, d: Dir) -> bool {
        let (c, r) = f.a.tile();
        let (dx, dy) = d.delta();
        match self.tile(c + dx, r + dy) {
            Tile::Hedge => false,
            Tile::Gate | Tile::Den => matches!(f.mode, Mode::Leaving | Mode::Eyes),
            _ => true,
        }
    }

    // ---- One tick of play -----------------------------------------------------------

    // ANCHOR: timer
    fn start_ticking(&mut self) {
        if !self.ticking {
            self.ticking = true;
            pda::set_timer(Some(TICK_MS));
        }
    }

    fn on_timer(&mut self) {
        self.ticking = false;
        self.tick = self.tick.wrapping_add(1);
        match self.state {
            State::Starting(n) => {
                if n <= 1 {
                    self.state = State::Playing;
                    self.draw_all();
                } else {
                    self.state = State::Starting(n - 1);
                }
            }
            State::Playing => self.play(),
            State::Dying(n) => {
                self.draw_hog(n % 4 < 2);
                if n <= 1 {
                    if self.lives == 0 {
                        self.game_over();
                        return;
                    }
                    self.reset_round();
                    self.state = State::Starting(30);
                    self.draw_all();
                } else {
                    self.state = State::Dying(n - 1);
                }
            }
            State::Cleared(n) => {
                if n <= 1 {
                    self.level += 1;
                    self.load_maze();
                    self.reset_round();
                    self.state = State::Starting(30);
                    self.draw_all();
                } else {
                    self.state = State::Cleared(n - 1);
                }
            }
            State::Title | State::Paused | State::Over => return,
        }
        self.start_ticking();
    }
    // ANCHOR_END: timer

    // ANCHOR: play
    fn play(&mut self) {
        self.round += 1;
        let before = [self.hog, self.foxes[0].a, self.foxes[1].a, self.foxes[2].a];

        // The hedgehog: 2 pixels a tick, turning at tile centres (or back at once).
        for _ in 0..2 {
            if self.hog.centred() {
                self.eat();
                if self.want != Dir::None && self.hog_can(self.want) {
                    self.hog.dir = self.want;
                }
                if !self.hog_can(self.hog.dir) {
                    self.hog.dir = Dir::None;
                }
            } else if self.want == self.hog.dir.reverse() && self.want != Dir::None {
                self.hog.dir = self.want;
            }
            match self.hog.dir {
                Dir::Left => self.facing_left = true,
                Dir::Right => self.facing_left = false,
                _ => {}
            }
            self.hog.step();
        }
        if self.state != State::Playing {
            return; // the last berry
        }

        if self.fright > 0 {
            self.fright -= 1;
            if self.fright == 0 {
                for f in self.foxes.iter_mut() {
                    f.scared = false;
                }
            }
        }
        for i in 0..3 {
            self.move_fox(i);
        }

        self.redraw_moved(&before);
        self.check_catch();
    }
    // ANCHOR_END: play

    // ANCHOR: eat
    fn eat(&mut self) {
        let (c, r) = self.hog.tile();
        if r < 0 || r >= ROWS as i32 {
            return;
        }
        let c = c.rem_euclid(COLS as i32);
        let t = &mut self.tiles[r as usize][c as usize];
        match *t {
            Tile::Berry => {
                *t = Tile::Open;
                self.score += 10;
                self.berries -= 1;
            }
            Tile::Acorn => {
                *t = Tile::Open;
                self.score += 50;
                self.berries -= 1;
                self.fright = (140u32.saturating_sub(self.level * 10)).max(50);
                self.chain = 0;
                for f in self.foxes.iter_mut() {
                    if f.mode == Mode::Roam {
                        f.scared = true;
                        f.a.dir = f.a.dir.reverse();
                    }
                }
            }
            _ => return,
        }
        self.draw_tile(c, r);
        self.draw_hud();
        if self.berries == 0 {
            self.state = State::Cleared(40);
            self.message("Well done!");
        }
    }
    // ANCHOR_END: eat

    fn fox_speed(&self, f: &Fox) -> u32 {
        match f.mode {
            Mode::InDen(_) => 0,
            Mode::Leaving => 1,
            Mode::Eyes => 4,
            Mode::Roam if f.scared => 1,
            Mode::Roam => {
                // A little slower than the hedgehog, catching up level by level.
                let k = 3 + self.level;
                if self.level < 8 && self.tick % k == 0 {
                    1
                } else {
                    2
                }
            }
        }
    }

    fn move_fox(&mut self, i: usize) {
        if let Mode::InDen(at) = self.foxes[i].mode {
            if self.round >= at {
                self.foxes[i].mode = Mode::Leaving;
            }
            return;
        }
        let speed = self.fox_speed(&self.foxes[i]);
        for _ in 0..speed {
            if self.foxes[i].a.centred() {
                let here = self.foxes[i].a.tile();
                match self.foxes[i].mode {
                    Mode::Leaving if here == GATE => {
                        self.foxes[i].mode = Mode::Roam;
                        self.foxes[i].a.dir = if self.random() & 1 == 0 {
                            Dir::Left
                        } else {
                            Dir::Right
                        };
                    }
                    Mode::Eyes if here == DEN => {
                        self.foxes[i].mode = Mode::Leaving;
                        self.foxes[i].a.dir = Dir::Up;
                    }
                    _ => {}
                }
                let d = self.choose(i);
                self.foxes[i].a.dir = d;
            }
            self.foxes[i].a.step();
        }
    }

    /// Where fox `i` heads at a tile centre: never straight back unless it must.
    // ANCHOR: chase
    fn choose(&mut self, i: usize) -> Dir {
        let f = self.foxes[i];
        let mut opts = [Dir::None; 4];
        let mut n = 0;
        for d in Dir::ALL {
            if d != f.a.dir.reverse() && self.fox_can(&f, d) {
                opts[n] = d;
                n += 1;
            }
        }
        if n == 0 {
            return if self.fox_can(&f, f.a.dir.reverse()) {
                f.a.dir.reverse()
            } else {
                Dir::None
            };
        }
        if f.scared && f.mode == Mode::Roam {
            return opts[(self.random() % n as u32) as usize];
        }
        let target = self.target(i);
        let (c, r) = f.a.tile();
        let mut best = opts[0];
        let mut best_d = i32::MAX;
        for &d in &opts[..n] {
            let (dx, dy) = d.delta();
            let (tx, ty) = (c + dx - target.0, r + dy - target.1);
            let dist = tx * tx + ty * ty;
            if dist < best_d {
                best_d = dist;
                best = d;
            }
        }
        best
    }

    /// Each fox hunts its own way; now and then they all wander off to their corners.
    fn target(&self, i: usize) -> (i32, i32) {
        let f = &self.foxes[i];
        match f.mode {
            Mode::Leaving => return GATE,
            Mode::Eyes => return DEN,
            _ => {}
        }
        if self.round % 540 < 120 {
            return f.corner; // wandering
        }
        let (hc, hr) = self.hog.tile();
        match i {
            0 => (hc, hr), // straight at the hedgehog
            1 => {
                // where the hedgehog is going
                let (dx, dy) = self.hog.dir.delta();
                (hc + 4 * dx, hr + 4 * dy)
            }
            _ => {
                // close in, then lose interest
                let (fc, fr) = f.a.tile();
                let (dx, dy) = (fc - hc, fr - hr);
                if dx * dx + dy * dy > 36 {
                    (hc, hr)
                } else {
                    f.corner
                }
            }
        }
    }
    // ANCHOR_END: chase

    // ANCHOR: catch
    fn check_catch(&mut self) {
        for i in 0..3 {
            let f = self.foxes[i];
            if !matches!(f.mode, Mode::Roam | Mode::Leaving) {
                continue;
            }
            if (f.a.x - self.hog.x).abs() < 8 && (f.a.y - self.hog.y).abs() < 8 {
                if f.scared {
                    self.chain += 1;
                    self.score += 100 << self.chain; // 200, 400, 800
                    self.foxes[i].scared = false;
                    self.foxes[i].mode = Mode::Eyes;
                    pda::beep(1200, 40);
                    self.draw_hud();
                } else {
                    self.lives -= 1;
                    self.state = State::Dying(24);
                    pda::beep(220, 300);
                    self.draw_hud();
                    return;
                }
            }
        }
    }
    // ANCHOR_END: catch

    // ANCHOR: best
    fn game_over(&mut self) {
        self.state = State::Over;
        if self.score > self.best {
            self.best = self.score;
            self.save_best();
        }
        self.draw_all();
    }

    fn save_best(&self) {
        let _ = pda::fs::write("best.txt", format!("{}", self.best));
    }
    // ANCHOR_END: best

    // ANCHOR: steer
    fn steer(&mut self, d: Dir) {
        match self.state {
            State::Title | State::Over => self.new_game(),
            State::Paused => self.toggle_pause(),
            _ => self.want = d,
        }
    }
    // ANCHOR_END: steer

    fn toggle_pause(&mut self) {
        match self.state {
            State::Playing | State::Starting(_) => {
                self.state = State::Paused;
                self.message("Paused");
            }
            State::Paused => {
                self.state = State::Starting(20);
                self.draw_all();
                self.start_ticking();
            }
            _ => {}
        }
    }

    // ---- Drawing --------------------------------------------------------------------

    // ANCHOR: tile
    fn draw_tile(&self, c: i32, r: i32) {
        let (x, y) = (OX + c * T, OY + r * T);
        if c < 0 || c >= COLS as i32 || r < 0 || r >= ROWS as i32 {
            // the tunnel's ends, outside the maze
            if r >= 0 && r < ROWS as i32 {
                pda::fill_rect(
                    x.max(0),
                    y,
                    (x + T).min(pda::SCREEN_W) - x.max(0),
                    T,
                    Color::BG,
                );
            }
            return;
        }
        pda::fill_rect(x, y, T, T, Color::BG);
        match self.tiles[r as usize][c as usize] {
            Tile::Hedge => {
                pda::bitmap(x, y, T, T, &HEDGE, Color::TEXT);
                // A solid edge wherever the hedge meets a path.
                let open = |dc: i32, dr: i32| self.tile(c + dc, r + dr) != Tile::Hedge;
                if open(0, -1) {
                    pda::fill_rect(x, y, T, 2, Color::TEXT);
                }
                if open(0, 1) {
                    pda::fill_rect(x, y + T - 2, T, 2, Color::TEXT);
                }
                if open(-1, 0) {
                    pda::fill_rect(x, y, 2, T, Color::TEXT);
                }
                if open(1, 0) {
                    pda::fill_rect(x + T - 2, y, 2, T, Color::TEXT);
                }
            }
            Tile::Berry => pda::fill_rect(x + 5, y + 5, 2, 2, Color::TEXT),
            Tile::Acorn => pda::bitmap(x, y, T, T, &ACORN, Color::TEXT),
            Tile::Gate => {
                for k in 0..3 {
                    pda::fill_rect(x + k * 4 + 1, y + 5, 2, 2, Color::FRAME);
                }
            }
            Tile::Open | Tile::Den => {}
        }
    }
    // ANCHOR_END: tile

    /// Redraws the tiles under where an actor was.
    // ANCHOR: redraw
    fn erase(&self, a: &Actor) {
        let (c0, r0) = ((a.x - T / 2).div_euclid(T), (a.y - T / 2).div_euclid(T));
        let (c1, r1) = (
            (a.x + T / 2 - 1).div_euclid(T),
            (a.y + T / 2 - 1).div_euclid(T),
        );
        for r in r0..=r1 {
            for c in c0..=c1 {
                self.draw_tile(c, r);
            }
        }
    }

    fn draw_sprite(&self, a: &Actor, bits: &[u8; 24]) {
        let (x, y) = (OX + a.x - T / 2, OY + a.y - T / 2);
        let (x0, x1) = (x.max(0), (x + T).min(pda::SCREEN_W));
        if x1 > x0 {
            pda::fill_rect(x0, y, x1 - x0, T, Color::BG);
        }
        pda::bitmap(x, y, T, T, bits, Color::TEXT);
    }

    fn draw_hog(&self, show: bool) {
        if show {
            self.draw_sprite(
                &self.hog,
                if self.facing_left {
                    &HOG_LEFT
                } else {
                    &HOG_RIGHT
                },
            );
        } else {
            self.erase(&self.hog);
        }
    }

    fn draw_fox(&self, f: &Fox) {
        let bits = match f.mode {
            Mode::Eyes => &FOX_EYES,
            _ if f.scared && (self.fright > 40 || (self.tick / 4) % 2 == 0) => &FOX_SCARED,
            _ => &FOX,
        };
        self.draw_sprite(&f.a, bits);
    }

    fn redraw_moved(&self, before: &[Actor; 4]) {
        for a in before {
            self.erase(a);
        }
        for f in &self.foxes {
            self.draw_fox(f);
        }
        self.draw_hog(true);
    }
    // ANCHOR_END: redraw

    fn draw_hud(&self) {
        let s = format!("{}", self.score);
        pda::fill_rect(110, 0, pda::SCREEN_W - 110, 12, Color::BG);
        let w = pda::text_width(Font::Bold, &s);
        pda::text(Font::Bold, pda::SCREEN_W - 4 - w, 0, &s, Color::TEXT);

        let y = OY + ROWS as i32 * T;
        pda::fill_rect(0, y, pda::SCREEN_W, pda::SCREEN_H - y, Color::BG);
        for i in 0..self.lives.saturating_sub(1) {
            pda::bitmap(OX + i as i32 * 14, y, T, T, &HOG_RIGHT, Color::TEXT);
        }
        let lv = format!("Level {}", self.level);
        let w = pda::text_width(Font::Small, &lv);
        pda::text(Font::Small, pda::SCREEN_W - 6 - w, y + 1, &lv, Color::TEXT);
    }

    /// A message in a box over the middle of the maze.
    fn message(&self, text: &str) {
        self.message2(text, "");
    }

    fn message2(&self, text: &str, sub: &str) {
        let w = pda::text_width(Font::Bold, text).max(pda::text_width(Font::Std, sub)) + 20;
        let h = if sub.is_empty() { 22 } else { 38 };
        let (x, y) = ((pda::SCREEN_W - w) / 2, OY + 6 * T - 3);
        pda::fill_rect(x, y, w, h, Color::BG);
        pda::rect(x, y, w, h, Color::FRAME);
        pda::rect(x + 1, y + 1, w - 2, h - 2, Color::FRAME);
        let tw = pda::text_width(Font::Bold, text);
        pda::text(
            Font::Bold,
            (pda::SCREEN_W - tw) / 2,
            y + 5,
            text,
            Color::TEXT,
        );
        if !sub.is_empty() {
            let sw = pda::text_width(Font::Std, sub);
            pda::text(
                Font::Std,
                (pda::SCREEN_W - sw) / 2,
                y + 21,
                sub,
                Color::TEXT,
            );
        }
    }

    fn draw_all(&self) {
        pda::fill_rect(0, OY - 2, pda::SCREEN_W, pda::SCREEN_H - OY + 2, Color::BG);
        for r in 0..ROWS as i32 {
            for c in 0..COLS as i32 {
                self.draw_tile(c, r);
            }
        }
        self.draw_hud();
        if self.state != State::Title {
            for f in &self.foxes {
                self.draw_fox(f);
            }
            self.draw_hog(true);
        }
        match self.state {
            State::Title => {
                let best = format!("Best {}", self.best);
                self.message2("Press a direction", &best);
            }
            State::Starting(_) => self.message("Ready!"),
            State::Paused => self.message("Paused"),
            State::Over => {
                let s = format!("Score {}   Best {}", self.score, self.best);
                self.message2("Game over", &s);
            }
            _ => {}
        }
    }
}

// ANCHOR: app
impl App for Hedgerow {
    fn start() -> Self {
        pda::title("Hedgerow");
        let _ = pda::menu::add("Game", MENU_NEW, "New Game", Some('N'));
        let _ = pda::menu::add("Game", MENU_PAUSE, "Pause", Some('P'));
        let _ = pda::menu::add("Game", MENU_ABOUT, "About Hedgerow", None);
        Hedgerow::new()
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Redraw => self.draw_all(),
            Event::Timer => self.on_timer(),
            Event::KeyDown(Key::Up) => self.steer(Dir::Up),
            Event::KeyDown(Key::Down) => self.steer(Dir::Down),
            Event::KeyDown(Key::Left) => self.steer(Dir::Left),
            Event::KeyDown(Key::Right) => self.steer(Dir::Right),
            Event::PenDown { x, y } if y >= OY - 2 => {
                // Tap towards where to go.
                let (dx, dy) = (x - (OX + self.hog.x), y - (OY + self.hog.y));
                let d = if dx.abs() > dy.abs() {
                    if dx < 0 {
                        Dir::Left
                    } else {
                        Dir::Right
                    }
                } else if dy < 0 {
                    Dir::Up
                } else {
                    Dir::Down
                };
                self.steer(d);
            }
            Event::Menu(MENU_NEW) => self.new_game(),
            Event::Menu(MENU_PAUSE) => self.toggle_pause(),
            Event::Menu(MENU_ABOUT) => {
                if self.state == State::Playing {
                    self.toggle_pause();
                }
                pda::alert(
                    AlertKind::Info,
                    "About Hedgerow",
                    "Eat every berry; keep away from the foxes. An acorn scares them for a while: \
                     catch them then. Steer with the buttons, or tap where to go.",
                    "OK",
                );
            }
            _ => {}
        }
    }

    fn stop(&mut self) {
        if self.score > self.best {
            self.best = self.score;
            self.save_best();
        }
    }
}
// ANCHOR_END: app

pda::app!(Hedgerow);
