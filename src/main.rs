//! CLI: demo | catalog [query] [--lang X] | grafico [out.svg] | serve | --version
use std::process::ExitCode;

use ara1499::catalogo::{catalog_json, demo_text, grafico_svg, search};
use ara1499::{servidor, PORT, VERSION};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1499 {}", VERSION),
        "demo" => print!("{}", demo_text()),
        "catalog" | "search" => {
            let mut query = String::new();
            let mut lang: Option<String> = None;
            // Optional example file: {"query": "...", "lang": "Go"}
            if let Some(path) = args.get(1).filter(|p| p.ends_with(".json")) {
                match std::fs::read_to_string(path) {
                    Ok(text) => {
                        query = extract(&text, "query").unwrap_or_default();
                        lang = extract(&text, "lang");
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        return ExitCode::from(1);
                    }
                }
            }
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--lang" {
                    lang = args.get(i + 1).cloned();
                    i += 2;
                } else if !args[i].ends_with(".json") {
                    if !query.is_empty() { query.push(' '); }
                    query.push_str(&args[i]);
                    i += 1;
                } else {
                    i += 1;
                }
            }
            let found = search(&query, lang.as_deref());
            println!("{}", catalog_json(&found));
        }
        "grafico" => {
            let svg = grafico_svg();
            match args.get(1) {
                Some(path) => {
                    if let Err(e) = std::fs::write(path, svg) {
                        eprintln!("{}", e);
                        return ExitCode::from(1);
                    }
                }
                None => print!("{}", svg),
            }
        }
        "serve" => {
            let port = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(PORT);
            if let Err(e) = servidor::serve(port) {
                eprintln!("{}", e);
                return ExitCode::from(1);
            }
        }
        other => {
            eprintln!("unknown command: {}", other);
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

/// Minimal extractor for a string field in a flat JSON object (example file).
fn extract(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let start = json.find(&pat)? + pat.len();
    let rest = json[start..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}
