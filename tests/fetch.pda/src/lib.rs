//! Fetch: a test app for revision 29 (the network). The same screens as the OS repo's Lua
//! example `sdk/examples/fetch.pda`: web pages with `pda::net::fetch`, a form posted with
//! `Request`, Gemini capsules over a connection trusting their certificate on first use.
//! tests/fetch.txt checks it against the OS's pictures, with the simulator's fake servers.
#![no_std]

extern crate alloc;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use pda::ctl::{self, Kind, Rect};
use pda::net::{self, News, Request};
use pda::fs::{self, DocKind};
use pda::{App, Event, Font};

const URL: u16 = 1;
const GO: u16 = 2;
const POST: u16 = 3;
const BACK: u16 = 4;
const VIEW: u16 = 5;
const M_COOKIES: u16 = 1;
const M_ABOUT: u16 = 2;
const M_SAVE: u16 = 3;

/// Lines of `body`, as Lua's `(body .. "\n"):gmatch("(.-)\r?\n")` gives them.
fn lines(body: &str) -> Vec<&str> {
    let mut v: Vec<&str> = body.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    if body.is_empty() {
        v.truncate(1);
    }
    v
}

/// Plain text in the text view: its marks shown as they are, each line its own.
fn plain(body: &str) -> String {
    let mut out = Vec::new();
    for line in lines(body) {
        let mut l = String::new();
        for (i, c) in line.chars().enumerate() {
            if matches!(c, '\\' | '*' | '[' | ']') || (i == 0 && matches!(c, '#' | '>' | '-' | '0'..='9')) {
                l.push('\\');
            }
            l.push(c);
        }
        out.push(l);
    }
    out.join("\n\n")
}

/// A link in a Gemini page, against the page it is on.
fn resolve(base: &str, link: &str) -> String {
    if let Some(p) = link.find("://") {
        let scheme = &link[..p];
        if scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        {
            return link.to_string();
        }
    }
    if link.starts_with('/') {
        let after = base.find("://").map_or(0, |p| p + 3);
        let end = base[after..].find('/').map_or(base.len(), |p| after + p);
        return format!("{}{}", &base[..end], link);
    }
    let dir = base.rfind('/').map_or(0, |p| p + 1);
    format!("{}{}", &base[..dir], link)
}

/// Gemtext to the text view's light Markdown: link lines become links.
fn gemtext(base: &str, body: &str) -> String {
    let mut out = Vec::new();
    for line in lines(body) {
        if let Some(rest) = line.strip_prefix("=>") {
            let rest = rest.trim_start();
            if !rest.is_empty() {
                let (target, label) = match rest.find(char::is_whitespace) {
                    Some(p) => (&rest[..p], rest[p..].trim_start()),
                    None => (rest, ""),
                };
                let label = if label.is_empty() { target } else { label };
                out.push(format!("- [{}]({})", label, resolve(base, target)));
                continue;
            }
        }
        out.push(line.to_string());
    }
    out.join("\n")
}

fn button(id: u16, x: i32, y: i32, text: &str) {
    let w = pda::text_width(Font::Std, text) + 16;
    let _ = ctl::add(id, Kind::Button, Rect::new(x, y, w, Font::Std.height() + 4), text, 0);
}

/// The Gemini page being received.
struct Gemini {
    id: i32,
    url: String,
    data: Vec<u8>,
}

struct Fetch {
    history: Vec<String>,
    current: String,
    shown: String, // the text view's text, for Save for Reader
    gemini: Option<Gemini>,
}

impl Fetch {
    fn show(&mut self, text: &str) {
        self.shown = text.to_string();
        let _ = ctl::set_long_text(VIEW, text);
        let _ = ctl::show(BACK, !self.history.is_empty());
        pda::form_draw();
    }

    fn fetched(&mut self, id: i32) {
        // ANCHOR: fetched
        let a = net::answer(id);
        let url = net::url(id);
        net::close(id);
        match a {
            Ok(a) if a.error.is_none() => {
                self.current = url;
                let _ = ctl::set_text(URL, &self.current);
                let body = String::from_utf8_lossy(&a.body);
                let ty = if a.content_type.is_empty() { "no type" } else { &a.content_type };
                self.show(&format!("**{}** {}, {} bytes\n\n{}", a.status, ty, a.body.len(), plain(&body)));
            }
            Ok(a) => {
                let why = a.error.map_or("invalid", |e| e.name());
                self.show(&format!("# Not loaded\nThe request failed: **{}**.", why));
            }
            Err(_) => self.show("# Not loaded\nThe request failed: **invalid**."),
        }
        // ANCHOR_END: fetched
    }

    fn open_gemini(&mut self, url: &str) {
        let rest = &url["gemini://".len()..];
        let hostport = &rest[..rest.find('/').unwrap_or(rest.len())];
        let (host, port) = match hostport.split_once(':') {
            Some((h, p)) => (h, p.parse().unwrap_or(1965)),
            None => (hostport, 1965),
        };
        if host.is_empty() {
            return self.show("# Not loaded\nThat is not a Gemini address.");
        }
        match net::connect(host, port, false, true) {
            Ok(id) => self.gemini = Some(Gemini { id, url: url.to_string(), data: Vec::new() }),
            Err(e) => self.show(&format!("# Not loaded\n**{}**", err_name(e))),
        }
    }

    fn net(&mut self, id: i32, news: News) {
        let Some(g) = self.gemini.as_mut().filter(|g| g.id == id) else {
            return;
        };
        let err = match news {
            News::Open(Ok(())) => {
                let req = format!("{}\r\n", g.url); // a Gemini request is just the address
                let _ = net::write(id, req.as_bytes());
                return;
            }
            News::Data => {
                let mut buf = [0u8; 1024];
                while let Ok(n @ 1..) = net::read(id, &mut buf) {
                    g.data.extend_from_slice(&buf[..n]);
                }
                return;
            }
            News::Open(Err(e)) | News::Closed(Some(e)) => Some(e),
            News::Closed(None) => None,
            _ => return,
        };
        net::disconnect(id);
        let g = self.gemini.take().unwrap();
        if let Some(e) = err {
            return self.show(&format!("# Not loaded\nThe capsule could not be reached: **{}**.", e.name()));
        }
        let text = String::from_utf8_lossy(&g.data);
        let (head, body) = text.split_once('\n').unwrap_or((&text, ""));
        let head = head.strip_suffix('\r').unwrap_or(head);
        let ok = head.len() >= 2 && head.as_bytes()[..2].iter().all(u8::is_ascii_digit) && text.contains('\n');
        let (status, meta) = if ok {
            let m = &head[2..];
            (&head[..2], m.strip_prefix(' ').unwrap_or(m))
        } else {
            ("?", "")
        };
        if status == "20" {
            self.current = g.url.clone();
            let page = if meta.starts_with("text/gemini") { gemtext(&g.url, body) } else { body.to_string() };
            self.show(&page);
        } else {
            self.show(&format!("# Not loaded\nThe capsule answered **{}** {}", status, meta));
        }
    }

    fn go(&mut self, url: String, remember: bool) {
        if remember && !self.current.is_empty() {
            self.history.push(self.current.clone());
        }
        let _ = ctl::set_text(URL, &url);
        self.show("Loading...");
        if url.starts_with("gemini://") {
            return self.open_gemini(&url);
        }
        // ANCHOR: fetch
        if let Err(e) = net::fetch(&url) {
            self.show(&format!("# Not loaded\n**{}**", err_name(e)));
        }
        // ANCHOR_END: fetch
    }
}

/// The names Lua apps get for a refused call.
fn err_name(e: pda::Error) -> &'static str {
    match e {
        pda::Error::Denied => "denied",
        pda::Error::Busy => "busy",
        pda::Error::NoMemory => "nomem",
        pda::Error::Limit => "limit",
        _ => "invalid",
    }
}

impl App for Fetch {
    fn start() -> Self {
        pda::title("Fetch");
        let s = pda::screen();
        let _ = pda::menu::add("Page", M_SAVE, "Save for Reader", None);
        let _ = pda::menu::add("Options", M_COOKIES, "Forget Cookies", None);
        let _ = pda::menu::add("Options", M_ABOUT, "About Fetch", None);
        let _ = ctl::field(URL, Rect::new(2, 18, s.width - 36, Font::Std.height() + 4), 300, "https://", 0);
        button(GO, s.width - 30, 17, "Go");
        let _ = ctl::add(VIEW, Kind::TextView, Rect::new(0, 34, s.width, s.height - 56), "", 0);
        let _ = ctl::set_long_text(VIEW, "Type a web (https://) or Gemini (gemini://) address and tap Go.");
        button(BACK, 4, s.height - 18, "Back");
        button(POST, 50, s.height - 18, "Post");
        let _ = ctl::show(BACK, false);
        pda::form_draw();
        Fetch { history: Vec::new(), current: String::new(), shown: String::new(), gemini: None }
    }

    fn event(&mut self, e: &Event) {
        match *e {
            Event::Net { id, news: News::Done(_) } => self.fetched(id),
            Event::Net { id, news } => self.net(id, news),
            Event::Control { id: GO, .. } => self.go(ctl::field_text(URL), true),
            Event::Control { id: VIEW, value, .. } => {
                if let Some(target) = ctl::link(VIEW, value) {
                    self.go(target, true);
                }
            }
            Event::Control { id: BACK, .. } => {
                if let Some(u) = self.history.pop() {
                    self.go(u, false);
                }
            }
            Event::Control { id: POST, .. } => {
                let url = ctl::field_text(URL);
                // ANCHOR: post
                let r = Request::new("POST", &url)
                    .header("Content-Type", "application/x-www-form-urlencoded")
                    .body(b"name=Almanac&kind=pda")
                    .send();
                // ANCHOR_END: post
                if let Err(e) = r {
                    self.show(&format!("# Not sent\n**{}**", err_name(e)));
                }
            }
            Event::Menu(M_SAVE) if self.current.is_empty() => {
                pda::dialog::status(Some("Nothing to save yet"), 0);
            }
            Event::Menu(M_SAVE) => {
                // ANCHOR: save
                let title = self.current.split_once("://").map_or(self.current.as_str(), |p| p.1);
                let text = format!("# {}\n\n{}", self.current, self.shown);
                let msg = match fs::save_document(DocKind::Book, title, ".md", text) {
                    Ok(name) => format!("Saved as {}", name),
                    Err(pda::Error::NotFound) => "Not saved: no card".to_string(),
                    Err(_) => "Not saved".to_string(),
                };
                pda::dialog::status(Some(&msg), 0);
                // ANCHOR_END: save
            }
            Event::Menu(M_COOKIES) => {
                net::clear_cookies();
                pda::dialog::status(Some("Cookies forgotten"), 0);
            }
            Event::Menu(M_ABOUT) => {
                pda::alert(
                    pda::AlertKind::Info,
                    "About Fetch",
                    "An example of the network for card apps: web pages and Gemini capsules.",
                    "OK",
                );
            }
            _ => {}
        }
    }
}

pda::app!(Fetch);
