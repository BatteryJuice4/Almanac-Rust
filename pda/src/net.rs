//! The network (pda.h revision 29): web requests and connections over Wi-Fi.
//!
//! The app's manifest must say `"net": true`, and the first call asks the user whether
//! the app may go online; without either, calls give `Err(Error::Denied)`. Nothing waits:
//! [`fetch`] and [`Request::send`] return an id at once, and the answer comes later as
//! [`Event::Net`](crate::Event::Net) with [`News::Done`]; read it with [`answer`] and free
//! it with [`close`]. Connections ([`connect`]) bring [`News::Open`], [`News::Data`],
//! [`News::Sent`] and [`News::Closed`].
//!
//! ```ignore
//! let id = pda::net::fetch("https://example.org/feed.xml")?;
//! // later, in event():
//! if let Event::Net { id, news: News::Done(Ok(200)) } = *e {
//!     let a = pda::net::answer(id)?;
//!     show(&a.body);
//!     pda::net::close(id);
//! }
//! ```
//!
//! The system follows redirects (5), unpacks gzip, keeps each app's cookies (the lasting
//! ones in its data folder as `.cookies`) and closes everything when the app stops. Up to
//! [`MAX`] requests and connections at once. On a system older than revision 29 every call
//! gives `Err(Error::Invalid)`.
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::ptr;

use crate::cstr;
use crate::sys::{self, pda_call};
use crate::{api_version, check, Error, Result};

/// Requests and connections an app may have open at once.
pub const MAX: usize = sys::PDA_NET_MAX as usize;
/// The largest answer taken unless [`Request::max_bytes`] says otherwise, and the most.
pub const BODY_DEFAULT: u32 = sys::PDA_HTTP_BODY_DEFAULT;
pub const BODY_MAX: u32 = sys::PDA_HTTP_BODY_MAX;
/// The largest request body.
pub const SEND_MAX: usize = sys::PDA_HTTP_SEND_MAX as usize;

fn ready() -> Result<()> {
    if api_version().1 >= 29 {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}

/// Why a request or connection failed (pda.h's `PDA_NET_E_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetError {
    /// Wi-Fi is off or not connected.
    Offline,
    /// The host name was not found.
    Dns,
    /// Refused or unreachable.
    Connect,
    /// No answer for 30 seconds.
    Timeout,
    /// The secure connection failed.
    Tls,
    /// The certificate is not from a trusted authority.
    Cert,
    /// ... is for another name.
    CertName,
    /// ... has expired or is not valid yet (or the clock is wrong).
    CertDate,
    /// Not the certificate seen before ([`connect`] with `tofu`).
    CertChanged,
    /// The connection broke.
    Closed,
    /// Not an HTTP answer, or a damaged gzip body.
    Protocol,
    /// The body is over the request's `max_bytes`.
    TooBig,
    /// More than 5 redirects.
    Redirects,
    /// No memory left for the answer.
    NoMemory,
    Other(i32),
}

impl NetError {
    pub fn from_raw(e: i32) -> NetError {
        match e {
            sys::PDA_NET_E_OFFLINE => NetError::Offline,
            sys::PDA_NET_E_DNS => NetError::Dns,
            sys::PDA_NET_E_CONNECT => NetError::Connect,
            sys::PDA_NET_E_TIMEOUT => NetError::Timeout,
            sys::PDA_NET_E_TLS => NetError::Tls,
            sys::PDA_NET_E_CERT => NetError::Cert,
            sys::PDA_NET_E_CERT_NAME => NetError::CertName,
            sys::PDA_NET_E_CERT_DATE => NetError::CertDate,
            sys::PDA_NET_E_CERT_CHANGED => NetError::CertChanged,
            sys::PDA_NET_E_CLOSED => NetError::Closed,
            sys::PDA_NET_E_PROTOCOL => NetError::Protocol,
            sys::PDA_NET_E_TOO_BIG => NetError::TooBig,
            sys::PDA_NET_E_REDIRECTS => NetError::Redirects,
            sys::PDA_NET_E_NOMEM => NetError::NoMemory,
            e => NetError::Other(e),
        }
    }

    /// The name Lua apps get ("offline", "cert_changed"...).
    pub fn name(self) -> &'static str {
        match self {
            NetError::Offline => "offline",
            NetError::Dns => "dns",
            NetError::Connect => "connect",
            NetError::Timeout => "timeout",
            NetError::Tls => "tls",
            NetError::Cert => "cert",
            NetError::CertName => "cert_name",
            NetError::CertDate => "cert_date",
            NetError::CertChanged => "cert_changed",
            NetError::Closed => "closed",
            NetError::Protocol => "protocol",
            NetError::TooBig => "too_big",
            NetError::Redirects => "redirects",
            NetError::NoMemory => "nomem",
            NetError::Other(_) => "invalid",
        }
    }
}

/// What [`Event::Net`](crate::Event::Net) says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// A request finished: the HTTP status, or why it failed.
    Done(core::result::Result<u16, NetError>),
    /// A connection is open, or could not be opened.
    Open(core::result::Result<(), NetError>),
    /// Bytes arrived: [`read`] them (this comes again only after a read found none left).
    Data,
    /// There is room to [`write`] again.
    Sent,
    /// The far end closed the connection (`None`), or it broke.
    Closed(Option<NetError>),
    /// A [`download`] goes on: the percent, `None` when the size is not known (revision 53).
    Progress(Option<u8>),
    Other(u16),
}

impl News {
    pub(crate) fn from_raw(key: u16, value: i16) -> News {
        let v = value as i32;
        let err = || NetError::from_raw(v);
        match key as u32 {
            sys::PDA_NET_DONE => News::Done(if v < 0 { Err(err()) } else { Ok(v as u16) }),
            sys::PDA_NET_OPEN => News::Open(if v < 0 { Err(err()) } else { Ok(()) }),
            sys::PDA_NET_DATA => News::Data,
            sys::PDA_NET_SENT => News::Sent,
            sys::PDA_NET_CLOSED => News::Closed(if v < 0 { Some(err()) } else { None }),
            sys::PDA_NET_PROGRESS => News::Progress(if v < 0 { None } else { Some(v.min(100) as u8) }),
            k => News::Other(k as u16),
        }
    }
}

/// A web request: `Request::get(url).send()`, or with a method, headers and a body.
pub struct Request<'a> {
    url: &'a str,
    method: Option<&'a str>,
    headers: String,
    body: &'a [u8],
    max_bytes: u32,
    flags: u32,
}

impl<'a> Request<'a> {
    /// A GET of `url` (`http://` or `https://`).
    pub fn get(url: &'a str) -> Self {
        Request { url, method: None, headers: String::new(), body: &[], max_bytes: 0, flags: 0 }
    }
    /// Another method: "POST", "PUT", "PATCH", "DELETE", "HEAD"...
    pub fn new(method: &'a str, url: &'a str) -> Self {
        Request { method: Some(method), ..Request::get(url) }
    }
    /// Adds a header (not Host, Content-Length, Connection, Transfer-Encoding or Cookie).
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push_str(name);
        self.headers.push_str(": ");
        self.headers.push_str(value);
        self.headers.push('\n');
        self
    }
    /// The body, sent with Content-Length (up to [`SEND_MAX`]).
    pub fn body(mut self, body: &'a [u8]) -> Self {
        self.body = body;
        self
    }
    /// The largest answer taken (default [`BODY_DEFAULT`], at most [`BODY_MAX`]).
    pub fn max_bytes(mut self, n: u32) -> Self {
        self.max_bytes = n;
        self
    }
    /// A redirect is the answer (its Location in the headers) instead of being followed.
    pub fn no_redirects(mut self) -> Self {
        self.flags |= sys::PDA_HTTP_F_NO_REDIRECT;
        self
    }
    /// Cookies neither sent nor kept.
    pub fn no_cookies(mut self) -> Self {
        self.flags |= sys::PDA_HTTP_F_NO_COOKIES;
        self
    }
    /// A gzip body left packed.
    pub fn raw(mut self) -> Self {
        self.flags |= sys::PDA_HTTP_F_RAW;
        self
    }
    /// Starts it: the id, which [`News::Done`] will carry.
    pub fn send(&self) -> Result<i32> {
        self.start(None)
    }

    /// Starts it as a download into a file on the card (revision 53; see [`download`]).
    pub fn download(&self, kind: crate::media::Kind, name: &str, resume: bool) -> Result<i32> {
        if api_version().1 < 53 {
            return Err(Error::Invalid);
        }
        self.start(Some((kind, name, resume)))
    }

    fn start(&self, to: Option<(crate::media::Kind, &str, bool)>) -> Result<i32> {
        ready()?;
        let url = cstr::owned(self.url);
        let method = self.method.map(cstr::owned);
        let headers = if self.headers.is_empty() { None } else { Some(cstr::owned(&self.headers)) };
        let req = sys::pda_http_request_t {
            url: url.as_ptr().cast(),
            method: method.as_ref().map_or(ptr::null(), |m| m.as_ptr().cast()),
            headers: headers.as_ref().map_or(ptr::null(), |h| h.as_ptr().cast()),
            body: if self.body.is_empty() { ptr::null() } else { self.body.as_ptr().cast() },
            body_len: self.body.len().min(i32::MAX as usize) as i32,
            max_bytes: self.max_bytes.min(i32::MAX as u32) as i32,
            flags: self.flags,
        };
        match to {
            None => check(pda_call!(http_request(&req))),
            Some((kind, name, resume)) => {
                let flags = if resume { sys::PDA_DOWNLOAD_F_RESUME } else { 0 };
                check(cstr::with(name, |n| pda_call!(http_download(&req, kind.raw(), n, flags))))
            }
        }
    }
}

/// Downloads `url` straight to the card (revision 53): to `name` in `kind`'s folder through
/// `name` + ".part", renamed when complete. With `resume`, an earlier `.part` is continued (if
/// the server allows it; else it starts again). [`News::Progress`] as it comes, then
/// [`News::Done`] ([`answer`] has no body). A network failure keeps the `.part`; an HTTP
/// error removes it. The manifest needs `"net": true`, as for [`fetch`].
pub fn download(url: &str, kind: crate::media::Kind, name: &str, resume: bool) -> Result<i32> {
    Request::get(url).download(kind, name, resume)
}

/// A download's bytes so far and in all (`None` when the server did not say).
pub fn progress(id: i32) -> Option<(u32, Option<u32>)> {
    if api_version().1 < 53 {
        return None;
    }
    let (mut done, mut total) = (0i32, -1i32);
    if pda_call!(http_progress(id, &mut done, &mut total)) < 0 {
        return None;
    }
    Some((done.max(0) as u32, if total < 0 { None } else { Some(total as u32) }))
}

/// A GET of `url`: `Request::get(url).send()`.
pub fn fetch(url: &str) -> Result<i32> {
    Request::get(url).send()
}

/// A finished request's answer.
pub struct Answer {
    /// The HTTP status (0 if it failed).
    pub status: u16,
    pub error: Option<NetError>,
    /// The Content-Type ("" if none).
    pub content_type: String,
    /// The body (unpacked if it came gzipped).
    pub body: Vec<u8>,
}

/// The answer to request `id` once [`News::Done`] has come (`Err(Error::Busy)` before).
pub fn answer(id: i32) -> Result<Answer> {
    ready()?;
    let mut a = sys::pda_http_answer_t { status: 0, error: 0, length: 0, type_: [0; 64] };
    check(pda_call!(http_answer(id, &mut a)))?;
    let mut body = vec![0u8; a.length.max(0) as usize];
    let n = check(pda_call!(http_body(id, 0, body.as_mut_ptr().cast(), body.len() as i32)))?;
    body.truncate(n as usize);
    let ty: Vec<u8> = a.type_.iter().map(|&c| c as u8).collect();
    Ok(Answer {
        status: a.status.max(0) as u16,
        error: if a.error != 0 { Some(NetError::from_raw(a.error as i32)) } else { None },
        content_type: cstr::from_buf(&ty),
        body,
    })
}

/// A header of the answer (any case; repeated ones joined with ", ").
pub fn header(id: i32, name: &str) -> Option<String> {
    ready().ok()?;
    let mut buf = vec![0u8; 1024];
    let n = cstr::with(name, |p| pda_call!(http_header(id, p, buf.as_mut_ptr().cast(), 1024)));
    if n < 0 {
        return None;
    }
    Some(cstr::from_buf(&buf))
}

/// Where the answer came from, after redirects.
pub fn url(id: i32) -> String {
    let mut buf = vec![0u8; sys::PDA_URL_MAX as usize];
    if ready().is_ok() {
        pda_call!(http_url(id, buf.as_mut_ptr().cast(), buf.len() as i32));
    }
    cstr::from_buf(&buf)
}

/// Frees a request (and cancels it if it is still running).
pub fn close(id: i32) {
    if ready().is_ok() {
        pda_call!(http_close(id));
    }
}

/// Forgets the app's cookies.
pub fn clear_cookies() {
    if ready().is_ok() {
        pda_call!(http_clear_cookies());
    }
}

/// Opens a connection to `host:port`: with TLS (a trusted certificate) if `tls`; `tofu`
/// (TLS too) for services that sign their own certificates, such as Gemini: the first
/// one seen for `host:port` is kept, and a different one later fails with
/// [`NetError::CertChanged`]. The id, which the news carries.
pub fn connect(host: &str, port: u16, tls: bool, tofu: bool) -> Result<i32> {
    ready()?;
    let flags = if tls || tofu { sys::PDA_NET_F_TLS } else { 0 } |
        if tofu { sys::PDA_NET_F_TOFU } else { 0 };
    check(cstr::with(host, |h| pda_call!(net_open(h, port, flags))))
}

/// Sends bytes: how many were taken (fewer when the buffer is full: wait for
/// [`News::Sent`]).
pub fn write(id: i32, data: &[u8]) -> core::result::Result<usize, NetError> {
    let r = pda_call!(net_write(id, data.as_ptr().cast(), data.len().min(i32::MAX as usize) as i32));
    if r < 0 {
        Err(NetError::from_raw(r))
    } else {
        Ok(r as usize)
    }
}

/// Takes bytes that arrived (0: none yet); `Err(NetError::Closed)` once it is closed and
/// empty.
pub fn read(id: i32, buf: &mut [u8]) -> core::result::Result<usize, NetError> {
    let r = pda_call!(net_read(id, buf.as_mut_ptr().cast(), buf.len().min(i32::MAX as usize) as i32));
    if r < 0 {
        Err(NetError::from_raw(r))
    } else {
        Ok(r as usize)
    }
}

/// Closes a connection.
pub fn disconnect(id: i32) {
    if ready().is_ok() {
        pda_call!(net_close(id));
    }
}

/// Forgets the certificate kept for `host:port` (ask the user first: a changed
/// certificate can mean someone is in the way). True if one was kept.
pub fn forget_cert(host: &str, port: u16) -> bool {
    ready().is_ok() && cstr::with(host, |h| pda_call!(net_forget_cert(h, port))) == 0
}
