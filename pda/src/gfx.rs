//! The screen, colors, fonts and drawing (pda.h "Screen and colors", "Drawing").
use crate::cstr;
use crate::sys::{self, pda_call};

/// A color: a theme role (prefer these: they follow the user's theme) or one of the
/// panel's 8 colors. In mono mode every panel color except white shows as black.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8);

impl Color {
    /// Form background.
    pub const BG: Color = Color(sys::PDA_ROLE_BG as u8);
    /// Body text.
    pub const TEXT: Color = Color(sys::PDA_ROLE_TEXT as u8);
    /// Outlines and separators.
    pub const FRAME: Color = Color(sys::PDA_ROLE_FRAME as u8);
    /// Small highlights.
    pub const ACCENT: Color = Color(sys::PDA_ROLE_ACCENT as u8);
    pub const SELECT_BG: Color = Color(sys::PDA_ROLE_SELECT_BG as u8);
    pub const SELECT_TEXT: Color = Color(sys::PDA_ROLE_SELECT_TEXT as u8);
    pub const FIELD_LINE: Color = Color(sys::PDA_ROLE_FIELD_LINE as u8);
    /// Pen ink, sketches.
    pub const INK: Color = Color(sys::PDA_ROLE_INK as u8);
    pub const TITLE_BG: Color = Color(sys::PDA_ROLE_TITLE_BG as u8);
    pub const TITLE_TEXT: Color = Color(sys::PDA_ROLE_TITLE_TEXT as u8);

    pub const BLACK: Color = Color(sys::PDA_BLACK as u8);
    pub const BLUE: Color = Color(sys::PDA_BLUE as u8);
    pub const GREEN: Color = Color(sys::PDA_GREEN as u8);
    pub const CYAN: Color = Color(sys::PDA_CYAN as u8);
    pub const RED: Color = Color(sys::PDA_RED as u8);
    pub const MAGENTA: Color = Color(sys::PDA_MAGENTA as u8);
    pub const YELLOW: Color = Color(sys::PDA_YELLOW as u8);
    pub const WHITE: Color = Color(sys::PDA_WHITE as u8);
}

/// The built-in fonts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Font {
    /// Body text.
    #[default]
    Std,
    Bold,
    Large,
    /// Captions.
    Small,
}

impl Font {
    pub(crate) fn raw(self) -> sys::pda_font_t {
        match self {
            Font::Std => sys::PDA_FONT_STD,
            Font::Bold => sys::PDA_FONT_BOLD,
            Font::Large => sys::PDA_FONT_LARGE,
            Font::Small => sys::PDA_FONT_SMALL,
        }
    }

    /// Line height in pixels.
    pub fn height(self) -> i32 {
        pda_call!(font_height(self.raw()))
    }
}

/// The app's area of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screen {
    /// Pixels: 240 x 240, or more for an app whose manifest says `"screen": "any"`.
    pub width: i32,
    pub height: i32,
    /// One pixel's size in micrometres (lay out by size, not pixels).
    pub pitch_um: u32,
    /// The panel can show color.
    pub color: bool,
}

/// The app area of an app without `"screen": "any"`.
pub const SCREEN_W: i32 = sys::PDA_SCREEN_W as i32;
pub const SCREEN_H: i32 = sys::PDA_SCREEN_H as i32;

pub fn screen() -> Screen {
    let mut s = sys::pda_screen_t {
        width: 0,
        height: 0,
        pitch_um: 0,
        flags: 0,
        reserved: 0,
    };
    pda_call!(screen(&mut s));
    Screen {
        width: s.width as i32,
        height: s.height as i32,
        pitch_um: s.pitch_um as u32,
        color: s.flags as u32 & sys::PDA_SCREEN_COLOR != 0,
    }
}

/// True when the user has chosen the color theme (false: mono).
pub fn color_mode() -> bool {
    pda_call!(color_mode())
}

/// Fills the whole app area.
pub fn clear(c: Color) {
    pda_call!(clear(c.0))
}
pub fn pixel(x: i32, y: i32, c: Color) {
    pda_call!(pixel(x, y, c.0))
}
pub fn line(x0: i32, y0: i32, x1: i32, y1: i32, c: Color) {
    pda_call!(line(x0, y0, x1, y1, c.0))
}
/// A 1-pixel outline.
pub fn rect(x: i32, y: i32, w: i32, h: i32, c: Color) {
    pda_call!(rect(x, y, w, h, c.0))
}
pub fn fill_rect(x: i32, y: i32, w: i32, h: i32, c: Color) {
    pda_call!(fill_rect(x, y, w, h, c.0))
}
pub fn round_rect(x: i32, y: i32, w: i32, h: i32, radius: i32, c: Color) {
    pda_call!(round_rect(x, y, w, h, radius, c.0))
}
pub fn fill_round_rect(x: i32, y: i32, w: i32, h: i32, radius: i32, c: Color) {
    pda_call!(fill_round_rect(x, y, w, h, radius, c.0))
}
pub fn fill_circle(cx: i32, cy: i32, r: i32, c: Color) {
    pda_call!(fill_circle(cx, cy, r, c.0))
}

/// Bytes a `w` x `h` 1-bit image takes: rows of `(w + 7) / 8` bytes.
pub const fn bitmap_len(w: i32, h: i32) -> usize {
    if w <= 0 || h <= 0 {
        return 0;
    }
    ((w as usize + 7) / 8) * h as usize
}

/// A 1-bit image: rows of `(w + 7) / 8` bytes, most significant bit leftmost; set bits
/// draw in `c`, clear ones are transparent. Nothing is drawn if `bits` is too short.
pub fn bitmap(x: i32, y: i32, w: i32, h: i32, bits: &[u8], c: Color) {
    if bitmap_len(w, h) == 0 || bits.len() < bitmap_len(w, h) {
        return;
    }
    pda_call!(bitmap(x, y, w, h, bits.as_ptr(), c.0))
}

/// Shades of grey (rows of `w` bytes, 0 black to 255 white) drawn dithered black on white, as
/// picture views show pictures (revision 47). Nothing is drawn if `gray` is too short.
pub fn gray(x: i32, y: i32, w: i32, h: i32, gray: &[u8]) {
    if crate::api_version().1 < 47 || w < 1 || h < 1 || gray.len() < w as usize * h as usize {
        return;
    }
    pda_call!(gray(x, y, w, h, gray.as_ptr()))
}

/// A decoded picture: shades of grey, rows of `w` bytes ([`decode_picture`]).
#[derive(Clone, Debug, Default)]
pub struct GrayPicture {
    pub w: i32,
    pub h: i32,
    pub pixels: alloc::vec::Vec<u8>,
}

/// A PNG or JPEG (named as for [`crate::ctl::set_picture`]: a file in the app's folder,
/// `"pkg:path"`, or the file the app was opened with) as shades of grey shrunk to fit
/// `box_w` x `box_h`, its shape kept, never enlarged (revision 47).
pub fn decode_picture(name: &str, box_w: i32, box_h: i32) -> crate::Result<GrayPicture> {
    if crate::api_version().1 < 47 || box_w < 1 || box_h < 1 {
        return Err(crate::Error::Invalid);
    }
    let cap = box_w as usize * box_h as usize;
    let mut pixels = alloc::vec![0u8; cap];
    let (mut w, mut h): (core::ffi::c_int, core::ffi::c_int) = (0, 0);
    crate::check(cstr::with(name, |n| {
        pda_call!(picture_decode(n, box_w, box_h, pixels.as_mut_ptr(), cap as core::ffi::c_int, &mut w, &mut h))
    }))?;
    pixels.truncate(w as usize * h as usize);
    Ok(GrayPicture { w, h, pixels })
}

/// Text with its top at `y`; returns the x just after it.
pub fn text(f: Font, x: i32, y: i32, s: &str, c: Color) -> i32 {
    cstr::with(s, |p| pda_call!(text(f.raw(), x, y, p, c.0)))
}

pub fn text_width(f: Font, s: &str) -> i32 {
    cstr::with(s, |p| pda_call!(text_width(f.raw(), p)))
}

/// The font for what people read (revision 17): [`Font::Large`] when the user turned on
/// Large text in Settings, else [`Font::Std`]. Multi-line fields and text lists follow it
/// by themselves; use it for text the app draws, such as table cells. A change sends
/// [`Event::Redraw`](crate::Event::Redraw). [`Font::Std`] on an older system.
pub fn body_font() -> Font {
    if crate::api_version().1 >= 17 && pda_call!(body_font()) == sys::PDA_FONT_LARGE {
        Font::Large
    } else {
        Font::Std
    }
}

/// Sets and draws the form's title tab.
pub fn title(s: &str) {
    cstr::with(s, |p| pda_call!(title(p)))
}

/// Paints the background, the title and every control (draw your own content after).
pub fn form_draw() {
    pda_call!(form_draw())
}
