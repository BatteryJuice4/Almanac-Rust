//! Recipes: a test app for scanned codes (revision 5, `pda::qr_body` / `pda::qr_field`).
//! The same app as the OS repo's Lua `tests/ui/qrapp/recipes.pda`: its manifest takes
//! `ALMANAC:` codes of KIND recipe, and it shows the code it was opened with.
//! tests/recipes.txt checks its screen against the OS's picture of the Lua version.
#![no_std]

extern crate alloc;

use alloc::format;
use pda::{App, Color, Event, Font};

struct Recipes;

impl Recipes {
    fn draw(&self) {
        let Some(body) = pda::qr_body() else {
            pda::text(Font::Std, 8, 40, "Opened without a code.", Color::TEXT);
            return;
        };
        let title = pda::qr_field("TITLE");
        pda::text(
            Font::Bold,
            8,
            24,
            title.as_deref().unwrap_or("(no title)"),
            Color::TEXT,
        );
        let serves = pda::qr_field("X-SERVES");
        let line = format!("Serves: {}", serves.as_deref().unwrap_or("?"));
        pda::text(Font::Std, 8, 44, &line, Color::TEXT);
        let mut y = 64;
        for item in body.split('\n').filter(|l| !l.is_empty()) {
            pda::text(Font::Std, 8, y, &format!("- {item}"), Color::TEXT);
            y += 16;
        }
        let kind = pda::qr_field("KIND");
        let line = format!(
            "Kind: {}, {} bytes",
            kind.as_deref().unwrap_or("?"),
            body.len()
        );
        pda::text(Font::Std, 8, 200, &line, Color::TEXT);
    }
}

impl App for Recipes {
    fn start() -> Self {
        pda::title("Recipes");
        Recipes
    }

    fn event(&mut self, e: &Event) {
        if *e == Event::Redraw {
            self.draw();
        }
    }
}

pda::app!(Recipes);
