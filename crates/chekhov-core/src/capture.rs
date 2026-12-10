//! Jotting ideas from a phone: a tiny web page on the home network that adds to
//! the idea list. It only runs while the writer has it switched on.
//!
//! It can do one thing, add a line to `ideas.md`, and only for someone who has
//! the address with its random code in it. Nothing in the story can be read.

use std::fs;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::add_idea;

/// The most a request may be, headers and all.
const LIMIT: usize = 8 * 1024;

pub struct Capture {
    /// What to type into the phone.
    pub address: String,
    port: u16,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

fn secret() -> io::Result<String> {
    let mut bytes = [0u8; 8];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// This computer's address on the local network. Connecting a UDP socket picks
/// the network card without sending anything.
fn local_ip() -> String {
    UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|s| {
            s.connect((Ipv4Addr::new(192, 0, 2, 1), 9))?;
            s.local_addr()
        })
        .map_or_else(|_| "127.0.0.1".to_string(), |a| a.ip().to_string())
}

impl Capture {
    /// Starts listening. `port` 0 picks any free one.
    pub fn start(story: &Path, port: u16) -> io::Result<Capture> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        let port = listener.local_addr()?.port();
        let code = secret()?;
        let address = format!("http://{}:{port}/{code}", local_ip());
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        let story: PathBuf = story.to_path_buf();
        let thread = std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stopping.load(Ordering::SeqCst) {
                    break;
                }
                // One at a time is plenty for one person's phone.
                if let Ok(stream) = stream {
                    let _ = serve(stream, &story, &code);
                }
            }
        });
        Ok(Capture {
            address,
            port,
            stop,
            thread: Some(thread),
        })
    }

    /// Waits for it to finish, which it only does when stopped.
    pub fn wait(mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wake the listener so it notices.
        let me = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let woke = TcpStream::connect_timeout(&me, Duration::from_secs(1)).is_ok();
        if let (true, Some(thread)) = (woke, self.thread.take()) {
            let _ = thread.join();
        }
    }
}

/// Reads one request: its first line and its body.
fn request(stream: &mut TcpStream) -> io::Result<(String, String)> {
    let started = Instant::now();
    let mut data = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        if let Some(end) = data.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&data[..end]).into_owned();
            let length: usize = head
                .lines()
                .filter_map(|l| l.split_once(':'))
                .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.trim().parse().ok())
                .unwrap_or(0);
            if length > LIMIT {
                return Err(io::Error::other("too long"));
            }
            if data.len() >= end + 4 + length {
                let body = String::from_utf8_lossy(&data[end + 4..end + 4 + length]);
                let first = head.lines().next().unwrap_or_default().to_string();
                return Ok((first, body.into_owned()));
            }
        }
        // A slow or silent visitor mustn't block the next one for long.
        if data.len() > LIMIT || started.elapsed() > Duration::from_secs(5) {
            return Err(io::Error::other("gave up"));
        }
        match stream.read(&mut chunk)? {
            0 => return Err(io::Error::other("hung up")),
            n => data.extend_from_slice(&chunk[..n]),
        }
    }
}

/// Undoes the encoding a web form uses.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' => match (hex(i + 1), hex(i + 2)) {
                (Some(a), Some(b)) => {
                    out.push((a * 16 + b) as u8);
                    i += 2;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn serve(mut stream: TcpStream, story: &Path, code: &str) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let (first, body) = request(&mut stream)?;
    let mut words = first.split(' ');
    let method = words.next().unwrap_or_default();
    let path = words.next().unwrap_or_default();

    if path.trim_start_matches('/') != code {
        return respond(&mut stream, "404 Not Found", "Nothing here.");
    }
    let mut note = "";
    if method == "POST" {
        let idea = body
            .split('&')
            .find_map(|pair| pair.strip_prefix("idea="))
            .map(decode)
            .unwrap_or_default();
        if !idea.trim().is_empty() {
            add_idea(story, &idea)?;
            note = "<p role=\"status\">Saved. Anything else?</p>";
        }
    }
    let page = format!(
        "<h1>Jot an idea</h1>{note}<form method=\"post\"><textarea name=\"idea\" rows=\"5\" aria-label=\"Your idea\" required></textarea><p><button>Save</button></p></form>"
    );
    respond(&mut stream, "200 OK", &page)
}

fn respond(stream: &mut TcpStream, status: &str, body: &str) -> io::Result<()> {
    let html = format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Chekhov ideas</title><style>body{{font-family:sans-serif;margin:1rem}}textarea,button{{font:inherit;font-size:1.1rem}}textarea{{width:100%;box-sizing:border-box}}button{{padding:.5rem 1.5rem}}</style></head><body>{body}</body></html>"
    );
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{html}",
        html.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_form_text() {
        assert_eq!(decode("a+b%21%20%E2%80%94%zz%"), "a b! —%zz%");
    }
}
