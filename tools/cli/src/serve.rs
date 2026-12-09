//! `asset review --serve` (redo 8.16): a review's folder over HTTP on
//! 127.0.0.1, so the page opens from a link to click. It answers GET and
//! HEAD only, from this machine's names only, each path confined to the
//! folder, one request at a time on the main thread (the hard rules add no
//! thread), until Ctrl-C.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, bail};

/// The first port `--serve` tries.
pub(crate) const PORT: u16 = 8765;
/// The ports after the first it tries, in turn.
pub(crate) const MORE_PORTS: u16 = 10;
/// The longest request head it reads.
const MOST_HEAD: usize = 16 * 1024;
/// How long a connection may stay quiet before its request: a browser
/// opens connections it may not use, and each holds up the next.
const WAIT: Duration = Duration::from_millis(500);
/// How long a response may wait to be taken.
const WRITE_WAIT: Duration = Duration::from_secs(10);
/// The pause after a connection cannot be taken, so a lasting failure does
/// not spin.
const PAUSE: Duration = Duration::from_millis(100);
/// The names a request may give its host: a page elsewhere whose name is
/// made to point at 127.0.0.1 gives its own, and is refused.
const HOSTS: [&str; 3] = ["127.0.0.1", "localhost", "[::1]"];

/// A listener on 127.0.0.1 at `first`, else at the next free port of the
/// ten after it.
pub(crate) fn bind(first: u16) -> anyhow::Result<TcpListener> {
    let last = first.saturating_add(MORE_PORTS);
    let mut refused = None;
    for port in first..=last {
        match TcpListener::bind((Ipv4Addr::LOCALHOST, port)) {
            Ok(listener) => return Ok(listener),
            Err(e) => refused = Some(e),
        }
    }
    match refused {
        Some(e) => bail!("no free port on 127.0.0.1 from {first} to {last}: {e}"),
        None => bail!("no port on 127.0.0.1 from {first} to {last}"),
    }
}

/// Serves `folder` on 127.0.0.1 from port `first` (8765 by default),
/// printing its address, until the process is stopped.
pub(crate) fn serve(folder: &Path, first: Option<u16>) -> anyhow::Result<bool> {
    let root = folder
        .canonicalize()
        .with_context(|| format!("cannot serve '{}'", folder.display()))?;
    let listener = bind(first.unwrap_or(PORT))?;
    let port = listener.local_addr()?.port();
    println!("serving the review at http://127.0.0.1:{port}/ until Ctrl-C");
    loop {
        match listener.accept() {
            Ok((stream, _)) => {
                if let Err(e) = respond(stream, &root) {
                    eprintln!("tungsten asset review: a request failed: {e}");
                }
            }
            Err(e) => {
                eprintln!("tungsten asset review: cannot take a connection: {e}");
                std::thread::sleep(PAUSE);
            }
        }
    }
}

/// Reads a request's head: to its blank line or its limit, or what came
/// before the client closed or went quiet.
fn read_head(stream: &mut TcpStream) -> io::Result<String> {
    let mut head = Vec::new();
    let mut chunk = [0_u8; 1024];
    while !head.windows(4).any(|window| window == b"\r\n\r\n") && head.len() < MOST_HEAD {
        let read = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => read,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                break;
            }
            Err(e) => return Err(e),
        };
        head.extend_from_slice(&chunk[..read]);
    }
    Ok(String::from_utf8_lossy(&head).into_owned())
}

/// Whether a request's head names one of `HOSTS`, with any port, or names
/// no host, as HTTP/1.0 may not.
fn local_host(head: &str) -> bool {
    let Some(host) = head.lines().skip(1).find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.trim()
            .eq_ignore_ascii_case("host")
            .then_some(value.trim())
    }) else {
        return true;
    };
    let name = if host.starts_with('[') {
        host.split_inclusive(']').next().unwrap_or(host)
    } else {
        host.split(':').next().unwrap_or(host)
    };
    HOSTS.iter().any(|local| name.eq_ignore_ascii_case(local))
}

/// Answers the request on `stream` from `root`, the folder's canonical
/// path; a connection that sends nothing is closed unanswered.
fn respond(mut stream: TcpStream, root: &Path) -> io::Result<()> {
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WRITE_WAIT))?;
    let head = read_head(&mut stream)?;
    if head.trim().is_empty() {
        return Ok(());
    }
    let mut words = head.lines().next().unwrap_or_default().split(' ');
    let (method, target) = (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    );
    let (status, kind, body) = if !local_host(&head) {
        (
            "403 Forbidden",
            "text/plain; charset=utf-8",
            b"this machine's names only\n".to_vec(),
        )
    } else if method != "GET" && method != "HEAD" {
        (
            "405 Method Not Allowed",
            "text/plain; charset=utf-8",
            b"GET and HEAD only\n".to_vec(),
        )
    } else {
        match resolve(root, target).and_then(|path| Some((std::fs::read(&path).ok()?, path))) {
            Some((bytes, path)) => ("200 OK", content_type(&path), bytes),
            None => (
                "404 Not Found",
                "text/plain; charset=utf-8",
                b"not found\n".to_vec(),
            ),
        }
    };
    let mut response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n",
        body.len()
    );
    if status.starts_with("405") {
        response.push_str("Allow: GET, HEAD\r\n");
    }
    response.push_str("\r\n");
    stream.write_all(response.as_bytes())?;
    if method != "HEAD" {
        stream.write_all(&body)?;
    }
    stream.flush()
}

/// The file a request's target names under `root`, the folder's canonical
/// path; `/` names `index.html`. `None` for a target that is no path from
/// the root, an empty or `.` or `..` part, a drive or a backslash, a path
/// that leaves the folder through a link, and a file that is not there.
pub(crate) fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
    let path = decode(target.split(['?', '#']).next()?)?;
    let rel = path.strip_prefix('/')?;
    let rel = if rel.is_empty() { "index.html" } else { rel };
    let mut file = root.to_path_buf();
    for part in rel.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(['\\', ':', '\0']) {
            return None;
        }
        file.push(part);
    }
    let real = file.canonicalize().ok()?;
    (real.starts_with(root) && real.is_file()).then_some(real)
}

/// `path` with its `%XX` escapes decoded; `None` for a bad escape or text
/// that is not UTF-8.
fn decode(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            let hex = path.get(at + 1..at + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The content type of a file the review writes, by its extension.
fn content_type(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "json" => "application/json",
        "png" => "image/png",
        "svg" => "image/svg+xml",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
#[path = "tests/serve.rs"]
mod tests;
