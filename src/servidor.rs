//! Local-only HTTP server (127.0.0.1), standard library only.
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::catalogo::{catalog_json, search, summary_json, CATALOG};
use crate::web::pagina_html;
use crate::PORT;

fn respond(stream: &mut TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 404 { "404 Not Found" } else { "400 Bad Request" };
    let head = format!(
        "HTTP/1.1 {}\r\ncontent-type: {}; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        status,
        ctype,
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body.as_bytes());
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => { out.push(b' '); i += 1; }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(v) => { out.push(v); i += 3; }
                    Err(_) => { out.push(bytes[i]); i += 1; }
                }
            }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn param<'a>(query: &'a str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k == key { Some(url_decode(v)) } else { None }
    })
}

pub fn handle(stream: &mut TcpStream) {
    let mut buf = [0u8; 8192];
    let n = stream.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).into_owned();
    let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
    let (route, query) = match path.split_once('?') {
        Some((r, q)) => (r.to_string(), q.to_string()),
        None => (path, String::new()),
    };
    match route.as_str() {
        "/" => respond(stream, 200, "text/html", &pagina_html()),
        "/api/health" => respond(
            stream, 200, "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara1499\",\"porta\":{}}}", PORT),
        ),
        "/api/demo" => respond(stream, 200, "application/json", &summary_json()),
        "/api/catalog" => {
            let all: Vec<&crate::catalogo::Agent> = CATALOG.iter().collect();
            respond(stream, 200, "application/json", &catalog_json(&all));
        }
        "/api/search" => {
            let q = param(&query, "q").unwrap_or_default();
            let lang = param(&query, "lang");
            let found = search(&q, lang.as_deref().filter(|l| !l.is_empty()));
            respond(stream, 200, "application/json", &catalog_json(&found));
        }
        _ => respond(stream, 404, "application/json", "{\"error\":\"not found\"}"),
    }
}

pub fn serve_on(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            std::thread::spawn(move || handle(&mut s));
        }
    }
}

pub fn serve(port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("ARA 1499 Central Space Hub at http://127.0.0.1:{}", port);
    serve_on(listener);
    Ok(())
}
