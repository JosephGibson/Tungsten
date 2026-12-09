use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use super::*;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A temp folder holding `site/`, a review's folder, and `outside.txt`
/// beside it.
struct Site {
    temp: PathBuf,
    root: PathBuf,
}

impl Site {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let temp = std::env::temp_dir().join(format!("tungsten_serve_{}_{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&temp);
        std::fs::create_dir_all(temp.join("site/round-1/images")).unwrap();
        std::fs::write(
            temp.join("site/index.html"),
            "<!DOCTYPE html><p>the page</p>",
        )
        .unwrap();
        std::fs::write(temp.join("site/round-1/images/a b.png"), b"\x89PNG").unwrap();
        std::fs::write(temp.join("outside.txt"), "secret").unwrap();
        let temp = temp.canonicalize().unwrap();
        Self {
            root: temp.join("site"),
            temp,
        }
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.temp);
    }
}

/// Takes the next connection off `listener`'s backlog and answers it, as
/// `serve` does.
fn answer(listener: &TcpListener, root: &std::path::Path) {
    let (stream, _) = listener.accept().unwrap();
    respond(stream, root).unwrap();
}

/// `request` sent on this thread, queued in the listener's backlog, then
/// answered: the response.
fn ask(listener: &TcpListener, root: &std::path::Path, request: &str) -> String {
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client.write_all(request.as_bytes()).unwrap();
    answer(listener, root);
    let mut response = Vec::new();
    client.read_to_end(&mut response).unwrap();
    String::from_utf8_lossy(&response).into_owned()
}

fn get(path: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
}

#[test]
fn serve_answers_a_get_with_the_files_bytes() {
    let site = Site::new();
    let listener = bind(0).unwrap();
    let page = ask(&listener, &site.root, &get("/index.html"));
    assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
    assert!(page.contains("Content-Type: text/html; charset=utf-8\r\n"));
    assert!(page.contains("Content-Length: 30\r\n"));
    assert!(page.ends_with("\r\n\r\n<!DOCTYPE html><p>the page</p>"));
    // `/` is the page; an escaped name, a query.
    assert!(ask(&listener, &site.root, &get("/")).ends_with("<p>the page</p>"));
    let image = ask(
        &listener,
        &site.root,
        &get("/round-1/images/a%20b.png?round=1"),
    );
    assert!(image.starts_with("HTTP/1.1 200 OK\r\n"), "{image}");
    assert!(image.contains("Content-Type: image/png\r\n"));
    // HEAD: the head alone.
    let head = ask(
        &listener,
        &site.root,
        "HEAD /index.html HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
    );
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(head.contains("Content-Length: 30\r\n"));
    assert!(head.ends_with("\r\n\r\n"));
}

#[test]
fn serve_answers_404_for_a_path_outside_its_folder_or_missing() {
    let site = Site::new();
    let listener = bind(0).unwrap();
    let outside = site.temp.join("outside.txt");
    let absolute = format!("/{}", outside.display());
    let mut paths = vec![
        "/../outside.txt".to_owned(),
        "/%2e%2e/outside.txt".to_owned(),
        "/round-1/../../outside.txt".to_owned(),
        absolute,
        "/C:/outside.txt".to_owned(),
        "/round-1\\..\\..\\outside.txt".to_owned(),
        "/missing.png".to_owned(),
        "/round-1".to_owned(),
        "/%zz".to_owned(),
        "http://127.0.0.1/index.html".to_owned(),
    ];
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, site.root.join("link.txt")).unwrap();
        paths.push("/link.txt".to_owned());
    }
    for path in paths {
        let response = ask(&listener, &site.root, &get(&path));
        assert!(
            response.starts_with("HTTP/1.1 404 Not Found\r\n"),
            "{path}: {response}"
        );
        assert!(!response.contains("secret"), "{path}");
    }
}

#[test]
fn serve_refuses_every_method_but_get_and_head() {
    let site = Site::new();
    let listener = bind(0).unwrap();
    let response = ask(
        &listener,
        &site.root,
        "POST /index.html HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n",
    );
    assert!(
        response.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"),
        "{response}"
    );
    assert!(response.contains("Allow: GET, HEAD\r\n"));
    assert!(!response.contains("the page"));
}

#[test]
fn serve_refuses_a_request_that_names_another_host() {
    let site = Site::new();
    let listener = bind(0).unwrap();
    let request = |host: &str| format!("GET / HTTP/1.1\r\nhost: {host}\r\n\r\n");
    for host in [
        "rebound.example",
        "rebound.example:8765",
        "127.0.0.1.rebound.example",
    ] {
        let response = ask(&listener, &site.root, &request(host));
        assert!(
            response.starts_with("HTTP/1.1 403 Forbidden\r\n"),
            "{host}: {response}"
        );
        assert!(!response.contains("the page"), "{host}");
    }
    for host in [
        "127.0.0.1:8765",
        "localhost",
        "LocalHost:8766",
        "[::1]:8765",
    ] {
        let response = ask(&listener, &site.root, &request(host));
        assert!(
            response.starts_with("HTTP/1.1 200 OK\r\n"),
            "{host}: {response}"
        );
    }
    // HTTP/1.0 may name no host.
    let response = ask(&listener, &site.root, "GET / HTTP/1.0\r\n\r\n");
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
}

#[test]
fn serve_closes_a_quiet_connection_and_answers_the_next() {
    let site = Site::new();
    let listener = bind(0).unwrap();
    // A browser's spare connection: it sends nothing.
    let mut quiet = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let started = Instant::now();
    answer(&listener, &site.root);
    assert!(started.elapsed() < WAIT * 4, "{:?}", started.elapsed());
    let mut nothing = Vec::new();
    quiet.read_to_end(&mut nothing).unwrap();
    assert!(nothing.is_empty());
    assert!(ask(&listener, &site.root, &get("/")).ends_with("<p>the page</p>"));
}

#[test]
fn serve_takes_the_next_port_when_one_is_taken() {
    let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = taken.local_addr().unwrap().port();
    let next = bind(port).unwrap().local_addr().unwrap().port();
    assert!(
        next > port && next <= port.saturating_add(MORE_PORTS),
        "{port} then {next}"
    );
    assert_eq!(PORT, 8765);
}
