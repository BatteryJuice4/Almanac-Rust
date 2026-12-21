//! Making games (pda.h revision 66; the OS's `docs/games.md`): pictures kept whole, sprite sheets
//! and maps made in Almanac Studio or Tiled (`.tsj`, `.tmj`), collisions, paths, a camera, frames
//! and held buttons, tunes, saved games, high scores and particles.
//!
//! Names are as for files: `"pkg:level1.tmj"` in the package, or a file in the app's folder.
//! Positions count from 0; frames are Tiled's tile numbers (from 0), layers and objects count from
//! 0 here (Lua counts them from 1). Everything loaded goes when the app stops.
//!
//! ```ignore
//! let map = game::Map::load("pkg:level1.tmj")?;
//! game::frames(30);
//! // then, for each Event::Frame { dt, .. }: read game::pad(), move with map.move_box(...),
//! // draw with map.draw(game::Layers::Below, cam), sprites, map.draw(game::Layers::Above, cam)
//! ```
use alloc::string::String;
use alloc::vec::Vec;

use crate::sys::{self, pda_call};
use crate::{api_version, check, cstr, Color, Error, Result};

fn new_enough() -> bool {
    api_version().1 >= 66
}

fn need() -> Result<()> {
    if new_enough() {
        Ok(())
    } else {
        Err(Error::NotFound)
    }
}

/// How to draw a picture, frame or tile: mirrored, upside down, Tiled's diagonal flip (with
/// `flip_x` a quarter turn clockwise).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flip {
    pub x: bool,
    pub y: bool,
    pub turn: bool,
}

impl Flip {
    pub const NONE: Flip = Flip { x: false, y: false, turn: false };
    pub const X: Flip = Flip { x: true, y: false, turn: false };
    pub const Y: Flip = Flip { x: false, y: true, turn: false };

    fn raw(self) -> u32 {
        (if self.x { sys::PDA_DRAW_FLIP_X } else { 0 }
            | if self.y { sys::PDA_DRAW_FLIP_Y } else { 0 }
            | if self.turn { sys::PDA_DRAW_TURN } else { 0 }) as u32
    }

    /// The flips kept in a tile number's top bits ([`Map::tile`]).
    pub fn of_tile(tile: u32) -> Flip {
        Flip { x: tile & 0x8000_0000 != 0, y: tile & 0x4000_0000 != 0, turn: tile & 0x2000_0000 != 0 }
    }
}

/// A tile number without its flip bits.
pub fn tile_id(tile: u32) -> u32 {
    tile & !sys::PDA_TILE_FLIPS
}

/// A rectangle in map pixels: a sprite's collision box for [`Map::move_box`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameBox {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl GameBox {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> GameBox {
        GameBox { x, y, w, h }
    }

    /// Whether the two overlap.
    pub fn overlaps(&self, o: &GameBox) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

fn text_of(f: impl FnOnce(*mut core::ffi::c_char, i32) -> i32) -> Option<String> {
    let mut buf = [0u8; 256];
    let n = f(buf.as_mut_ptr() as *mut core::ffi::c_char, buf.len() as i32);
    (n >= 0).then(|| cstr::from_buf(&buf))
}

// ---- Pictures -----------------------------------------------------------------------------

/// A PNG kept whole for drawing many times, matched to the panel's colours (dithered on a
/// black-and-white one); pixels less than half opaque are not drawn.
#[derive(Debug, PartialEq, Eq)]
pub struct Image(i32);

impl Image {
    /// `Error::NotFound`, `Error::Format`, `Error::NoMemory`, `Error::Limit` (32 at once).
    pub fn load(name: &str) -> Result<Image> {
        need()?;
        check(cstr::with(name, |n| pda_call!(image_load(n)))).map(Image)
    }

    /// Width and height.
    pub fn size(&self) -> (i32, i32) {
        let (mut w, mut h) = (0, 0);
        pda_call!(image_size(self.0, &mut w, &mut h));
        (w, h)
    }

    /// Draws it whole with its top left at `x, y`.
    pub fn draw(&self, x: i32, y: i32, flip: Flip) {
        pda_call!(image_draw(self.0, 0, 0, 0, 0, x, y, flip.raw()));
    }

    /// Draws its part `sx, sy, w x h`.
    pub fn draw_part(&self, sx: i32, sy: i32, w: i32, h: i32, x: i32, y: i32, flip: Flip) {
        pda_call!(image_draw(self.0, sx, sy, w, h, x, y, flip.raw()));
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        pda_call!(image_free(self.0));
    }
}

// ---- Sprite sheets ------------------------------------------------------------------------

/// A sprite sheet: a Tiled tileset (frames, animations, collision boxes, properties) or a PNG
/// cut into frames. It stays loaded until the app stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sheet(i32);

/// What [`Sheet::info`] says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SheetInfo {
    pub frame_w: i32,
    pub frame_h: i32,
    pub frames: usize,
    pub cols: usize,
    pub anims: usize,
}

/// An animation of a sheet ([`Sheet::anim`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anim(i32);

impl Sheet {
    /// A `.tsj` tileset (`frame_w`, `frame_h` 0), or a PNG cut into `frame_w x frame_h` frames.
    pub fn load(name: &str, frame_w: i32, frame_h: i32) -> Result<Sheet> {
        need()?;
        check(cstr::with(name, |n| pda_call!(sheet_load(n, frame_w, frame_h)))).map(Sheet)
    }

    pub fn info(&self) -> SheetInfo {
        let mut i = sys::pda_sheet_info_t { frame_w: 0, frame_h: 0, frames: 0, cols: 0, anims: 0, image: 0 };
        pda_call!(sheet_info(self.0, &mut i));
        SheetInfo {
            frame_w: i.frame_w as i32,
            frame_h: i.frame_h as i32,
            frames: i.frames as usize,
            cols: i.cols as usize,
            anims: i.anims as usize,
        }
    }

    /// Draws `frame` with its top left at `x, y`.
    pub fn draw(&self, frame: u32, x: i32, y: i32, flip: Flip) {
        pda_call!(sheet_draw(self.0, frame as i32, x, y, flip.raw()));
    }

    /// An animation by name: the `name` property of the tile Tiled keeps it on.
    pub fn anim(&self, name: &str) -> Option<Anim> {
        let a = cstr::with(name, |n| pda_call!(sheet_anim(self.0, n)));
        (a >= 0).then_some(Anim(a))
    }

    /// The frame `anim` shows `ms` after it began; without `looping` it holds its last frame.
    pub fn anim_frame(&self, anim: Anim, ms: u32, looping: bool) -> u32 {
        pda_call!(sheet_anim_frame(self.0, anim.0, ms, looping)).max(0) as u32
    }

    /// How long the animation is, in ms.
    pub fn anim_ms(&self, anim: Anim) -> u32 {
        pda_call!(sheet_anim_ms(self.0, anim.0)).max(0) as u32
    }

    /// The frame's collision box from its top left (the whole frame when it has none).
    pub fn frame_box(&self, frame: u32) -> GameBox {
        let mut b = sys::pda_box_t { x: 0, y: 0, w: 0, h: 0 };
        pda_call!(sheet_box(self.0, frame as i32, &mut b));
        GameBox { x: b.x, y: b.y, w: b.w, h: b.h }
    }

    /// A frame's property as a number (true is 1), or 0.
    pub fn frame_int(&self, frame: u32, key: &str) -> i32 {
        cstr::with(key, |k| pda_call!(sheet_int(self.0, frame as i32, k)))
    }

    /// A frame's property as text (Tiled's class reads as `"class"`).
    pub fn frame_text(&self, frame: u32, key: &str) -> Option<String> {
        cstr::with(key, |k| text_of(|o, c| pda_call!(sheet_text(self.0, frame as i32, k, o, c))))
    }
}

// ---- Maps ---------------------------------------------------------------------------------

/// A Tiled map (`.tmj`).
#[derive(Debug, PartialEq, Eq)]
pub struct Map(i32);

/// What [`Map::info`] says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapInfo {
    pub cols: i32,
    pub rows: i32,
    pub tile_w: i32,
    pub tile_h: i32,
    /// Pixels.
    pub w: i32,
    pub h: i32,
    pub layers: usize,
    pub objects: usize,
}

/// Which layers [`Map::draw`] draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layers {
    /// Every visible layer without the property `above`: under the sprites.
    Below,
    /// Those with `above` true: over the sprites (treetops).
    Above,
    /// One layer.
    One(usize),
}

/// An object of an object layer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Object {
    pub name: String,
    /// Tiled's class (or type).
    pub class: String,
    /// The top left, tile objects too.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// A tile object's tile (with its flips), else 0.
    pub tile: u32,
    /// Tiled's object id.
    pub id: u16,
    pub layer: usize,
    pub visible: bool,
    /// Its number for [`Map::object_set`] and the property calls.
    pub index: usize,
}

/// The sides of a moved box that met a solid tile ([`Map::move_box`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hit {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    /// Also when it rests on the ground without falling: standing.
    pub bottom: bool,
}

impl Map {
    /// `Error::NotFound`, `Error::Format` (not Tiled's JSON, `.tsx` tilesets), `Error::NoMemory`,
    /// `Error::Limit` (8 at once).
    pub fn load(name: &str) -> Result<Map> {
        need()?;
        check(cstr::with(name, |n| pda_call!(map_load(n)))).map(Map)
    }

    pub fn info(&self) -> MapInfo {
        let mut i = sys::pda_map_info_t { cols: 0, rows: 0, tile_w: 0, tile_h: 0, w: 0, h: 0, layers: 0, objects: 0 };
        pda_call!(map_info(self.0, &mut i));
        MapInfo {
            cols: i.cols as i32,
            rows: i.rows as i32,
            tile_w: i.tile_w as i32,
            tile_h: i.tile_h as i32,
            w: i.w,
            h: i.h,
            layers: i.layers as usize,
            objects: i.objects as usize,
        }
    }

    /// A layer by name.
    pub fn layer(&self, name: &str) -> Option<usize> {
        let l = cstr::with(name, |n| pda_call!(map_layer(self.0, n)));
        (l >= 0).then_some(l as usize)
    }

    pub fn show_layer(&self, layer: usize, shown: bool) {
        pda_call!(map_layer_show(self.0, layer as i32, shown));
    }

    /// Draws the map with its point `cam` at the app area's top left.
    pub fn draw(&self, which: Layers, cam: (i32, i32)) {
        let s = crate::screen();
        self.draw_in(which, cam, 0, 0, s.width, s.height);
    }

    /// Draws it into a view `x, y, w x h` of the app area.
    pub fn draw_in(&self, which: Layers, cam: (i32, i32), x: i32, y: i32, w: i32, h: i32) {
        let l = match which {
            Layers::Below => sys::PDA_MAP_BELOW,
            Layers::Above => sys::PDA_MAP_ABOVE,
            Layers::One(n) => n as i32,
        };
        pda_call!(map_draw(self.0, l, cam.0, cam.1, x, y, w, h));
    }

    /// The tile at a place: Tiled's global id with its flip bits ([`tile_id`], [`Flip::of_tile`]);
    /// 0 none.
    pub fn tile(&self, layer: usize, col: i32, row: i32) -> u32 {
        pda_call!(map_tile(self.0, layer as i32, col, row))
    }

    pub fn set_tile(&self, layer: usize, col: i32, row: i32, tile: u32) -> Result<()> {
        check(pda_call!(map_set_tile(self.0, layer as i32, col, row, tile))).map(|_| ())
    }

    /// A tile's property as a number (true is 1), or 0.
    pub fn tile_int(&self, tile: u32, key: &str) -> i32 {
        cstr::with(key, |k| pda_call!(map_tile_int(self.0, tile, k)))
    }

    pub fn tile_text(&self, tile: u32, key: &str) -> Option<String> {
        cstr::with(key, |k| text_of(|o, c| pda_call!(map_tile_text(self.0, tile, k, o, c))))
    }

    /// The map's property (`object` `None`) or an object's, as a number (true is 1), or 0.
    pub fn prop_int(&self, object: Option<usize>, key: &str) -> i32 {
        let o = object.map_or(-1, |o| o as i32);
        cstr::with(key, |k| pda_call!(map_int(self.0, o, k)))
    }

    pub fn prop_text(&self, object: Option<usize>, key: &str) -> Option<String> {
        let o = object.map_or(-1, |o| o as i32);
        cstr::with(key, |k| text_of(|out, c| pda_call!(map_text(self.0, o, k, out, c))))
    }

    /// Object `index` (0 ..< [`MapInfo::objects`]).
    pub fn object(&self, index: usize) -> Option<Object> {
        let mut o = sys::pda_map_object_t {
            name: [0; 32],
            type_: [0; 32],
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            tile: 0,
            id: 0,
            layer: 0,
            visible: 0,
        };
        if pda_call!(map_object(self.0, index as i32, &mut o)) < 0 {
            return None;
        }
        let bytes = |a: &[core::ffi::c_char]| cstr::from_buf(unsafe { &*(a as *const [core::ffi::c_char] as *const [u8]) });
        Some(Object {
            name: bytes(&o.name),
            class: bytes(&o.type_),
            x: o.x,
            y: o.y,
            w: o.w,
            h: o.h,
            tile: o.tile,
            id: o.id,
            layer: o.layer as usize,
            visible: o.visible != 0,
            index,
        })
    }

    /// The objects whose name or class is `what` (all with `None`).
    pub fn objects(&self, what: Option<&str>) -> Vec<Object> {
        let mut v = Vec::new();
        match what {
            None => {
                for i in 0..self.info().objects {
                    if let Some(o) = self.object(i) {
                        v.push(o);
                    }
                }
            }
            Some(w) => {
                let mut from = 0;
                loop {
                    let i = cstr::with(w, |n| pda_call!(map_find(self.0, n, from)));
                    if i < 0 {
                        break;
                    }
                    if let Some(o) = self.object(i as usize) {
                        v.push(o);
                    }
                    from = i + 1;
                }
            }
        }
        v
    }

    /// Moves an object, or hides it (a coin picked up).
    pub fn object_set(&self, index: usize, x: i32, y: i32, visible: bool) {
        pda_call!(map_object_set(self.0, index as i32, x, y, visible));
    }

    /// Whether a pixel of the map is solid.
    pub fn solid(&self, x: i32, y: i32) -> bool {
        pda_call!(map_solid(self.0, x, y))
    }

    /// Moves `b` `dx` across then `dy` down, stopping against solid tiles (platforms only from
    /// above).
    pub fn move_box(&self, b: &mut GameBox, dx: i32, dy: i32) -> Hit {
        let mut r = sys::pda_box_t { x: b.x, y: b.y, w: b.w, h: b.h };
        let h = pda_call!(map_move(self.0, &mut r, dx, dy)).max(0) as u32;
        b.x = r.x;
        b.y = r.y;
        Hit {
            left: h & sys::PDA_HIT_LEFT as u32 != 0,
            right: h & sys::PDA_HIT_RIGHT as u32 != 0,
            top: h & sys::PDA_HIT_TOP as u32 != 0,
            bottom: h & sys::PDA_HIT_BOTTOM as u32 != 0,
        }
    }

    /// A way through tiles that are not solid: the (col, row) after the start up to the end, or
    /// `None` when there is none (at most 256 steps).
    pub fn path(&self, from: (i32, i32), to: (i32, i32), diagonal: bool) -> Option<Vec<(i32, i32)>> {
        let mut steps = [0i16; 512];
        let flags = if diagonal { sys::PDA_PATH_DIAGONAL as u32 } else { 0 };
        let n = pda_call!(map_path(self.0, from.0, from.1, to.0, to.1, steps.as_mut_ptr(), 256, flags));
        (n >= 0).then(|| (0..n as usize).map(|i| (steps[2 * i] as i32, steps[2 * i + 1] as i32)).collect())
    }

    /// Where the camera goes to keep `x, y` in the middle third of the app area, inside the map.
    pub fn camera(&self, x: i32, y: i32, cam: (i32, i32)) -> (i32, i32) {
        let s = crate::screen();
        camera_in(Some(self), x, y, cam, s.width, s.height)
    }
}

impl Drop for Map {
    fn drop(&mut self) {
        pda_call!(map_free(self.0));
    }
}

/// [`Map::camera`] for a view of `view_w x view_h`; without a map it has no limits.
pub fn camera_in(map: Option<&Map>, x: i32, y: i32, cam: (i32, i32), view_w: i32, view_h: i32) -> (i32, i32) {
    if !new_enough() {
        return cam;
    }
    let (mut cx, mut cy) = cam;
    pda_call!(camera_follow(map.map_or(0, |m| m.0), x, y, view_w, view_h, &mut cx, &mut cy));
    (cx, cy)
}

// ---- Frames and buttons -------------------------------------------------------------------

/// Sends [`crate::Event::Frame`] `fps` times a second (1-60; 0 stops). While frames run the
/// device stays on, and the app buttons, a phone's number keys and Back are the game's.
pub fn frames(fps: u32) -> Result<()> {
    need()?;
    check(pda_call!(game_frames(fps.min(60) as i32))).map(|_| ())
}

/// The buttons held now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pad {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// OK, 5, a PDA's fourth app button.
    pub a: bool,
    /// Back, 0, the third app button.
    pub b: bool,
    /// # or *.
    pub start: bool,
}

pub fn pad() -> Pad {
    if !new_enough() {
        return Pad::default();
    }
    let p = pda_call!(game_pad());
    let on = |b: u32| p & b != 0;
    Pad {
        up: on(sys::PDA_PAD_UP),
        down: on(sys::PDA_PAD_DOWN),
        left: on(sys::PDA_PAD_LEFT),
        right: on(sys::PDA_PAD_RIGHT),
        a: on(sys::PDA_PAD_A),
        b: on(sys::PDA_PAD_B),
        start: on(sys::PDA_PAD_START),
    }
}

/// Where the pen is while it is down.
pub fn pen() -> Option<(i32, i32)> {
    if !new_enough() {
        return None;
    }
    let (mut x, mut y) = (0, 0);
    pda_call!(game_pen(&mut x, &mut y)).then_some((x, y))
}

// ---- Tunes --------------------------------------------------------------------------------

/// Plays music written as text on voice 0 (music) or 1-2 (effects): notes `C D E F G A B`
/// with `#`/`+` or `-` and a length (1-32, `.` adds half), `R` a rest, `O4` the octave, `<` `>`,
/// `L8` the length of notes without one, `T120` the tempo, `V12` the loudness (0-15).
/// `Error::Invalid` for a mistake in the notes. Silent when the user's sounds are off.
pub fn tune(voice: u32, notes: &str, looping: bool) -> Result<()> {
    need()?;
    check(cstr::with(notes, |n| pda_call!(tune_play(voice as i32, n, looping)))).map(|_| ())
}

/// Stops a voice, or all (`None`).
pub fn tune_stop(voice: Option<u32>) {
    if new_enough() {
        pda_call!(tune_stop(voice.map_or(-1, |v| v as i32)));
    }
}

pub fn tune_playing(voice: u32) -> bool {
    new_enough() && pda_call!(tune_playing(voice as i32))
}

// ---- Saved games and high scores ----------------------------------------------------------

/// Saves a game in slot 0-9 (up to 16 KB, written whole or not at all); `None` deletes it.
pub fn save(slot: u32, data: Option<&[u8]>) -> Result<()> {
    need()?;
    let r = match data {
        Some(d) => pda_call!(game_save(slot as i32, d.as_ptr() as *const core::ffi::c_void, d.len() as i32)),
        None => pda_call!(game_save(slot as i32, core::ptr::null(), 0)),
    };
    check(r).map(|_| ())
}

/// The game saved in a slot, or `None`.
pub fn load(slot: u32) -> Option<Vec<u8>> {
    if !new_enough() {
        return None;
    }
    let mut v = alloc::vec![0u8; sys::PDA_SAVE_MAX as usize];
    let n = pda_call!(game_load(slot as i32, v.as_mut_ptr() as *mut core::ffi::c_void, v.len() as i32));
    if n < 0 {
        return None;
    }
    v.truncate(n as usize);
    Some(v)
}

/// When a slot was saved (Unix time), or `None` when it is empty.
pub fn saved(slot: u32) -> Option<u32> {
    if !new_enough() {
        return None;
    }
    let t = pda_call!(game_saved(slot as i32));
    (t != 0).then_some(t)
}

/// One line of a high-score table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Score {
    pub name: String,
    pub score: i32,
    /// Unix time.
    pub when: u32,
}

/// Adds a score to a table of the ten best (`table`: letters, digits, `-`, `_`): its place
/// (0 the best), or `None` when it is not among them.
pub fn add_score(table: &str, name: &str, score: i32, lower_is_better: bool) -> Option<usize> {
    if !new_enough() {
        return None;
    }
    let f = if lower_is_better { sys::PDA_SCORES_LOW as u32 } else { 0 };
    let r = cstr::with2(table, name, |t, n| pda_call!(scores_add(t, n, score, f)));
    (r > 0).then(|| r as usize - 1)
}

/// A table, best first.
pub fn scores(table: &str) -> Vec<Score> {
    if !new_enough() {
        return Vec::new();
    }
    let mut raw = [sys::pda_score_t { name: [0; 16], score: 0, when: 0 }; sys::PDA_SCORES_MAX as usize];
    let n = cstr::with(table, |t| pda_call!(scores_get(t, raw.as_mut_ptr(), raw.len() as i32, 0)));
    raw[..n.max(0) as usize]
        .iter()
        .map(|s| Score {
            name: cstr::from_buf(unsafe { &*(&s.name[..] as *const [core::ffi::c_char] as *const [u8]) }),
            score: s.score,
            when: s.when,
        })
        .collect()
}

// ---- Particles ----------------------------------------------------------------------------

/// How sparks fly ([`particles`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sparks {
    /// Pixels a second.
    pub speed: i32,
    /// Degrees, 0 to the right, 90 up.
    pub angle: i32,
    /// Degrees either side (180: all round).
    pub spread: i32,
    /// Pixels a second each second, + down.
    pub gravity: i32,
    /// How long each lasts, ms.
    pub life_ms: i32,
    /// 1-4 pixels square.
    pub size: u8,
    pub color: Color,
}

impl Default for Sparks {
    fn default() -> Sparks {
        Sparks { speed: 0, angle: 0, spread: 180, gravity: 0, life_ms: 500, size: 1, color: Color::TEXT }
    }
}

/// Throws `count` sparks from `x, y` (up to 256 at once).
pub fn particles(x: i32, y: i32, count: u32, s: &Sparks) {
    if !new_enough() {
        return;
    }
    let st = sys::pda_particle_style_t {
        speed: s.speed as i16,
        angle: s.angle as i16,
        spread: s.spread as i16,
        gravity: s.gravity as i16,
        life_ms: s.life_ms as i16,
        size: s.size,
        color: s.color.0,
    };
    pda_call!(particles_emit(x, y, count as i32, &st));
}

/// Moves them on by `dt` ms: how many are left.
pub fn step_particles(dt: u32) -> usize {
    if !new_enough() {
        return 0;
    }
    pda_call!(particles_step(dt as i32));
    pda_call!(particles_count()).max(0) as usize
}

/// Draws them with the camera taken off.
pub fn draw_particles(cam: (i32, i32)) {
    if new_enough() {
        pda_call!(particles_draw(cam.0, cam.1));
    }
}

pub fn clear_particles() {
    if new_enough() {
        pda_call!(particles_clear());
    }
}
