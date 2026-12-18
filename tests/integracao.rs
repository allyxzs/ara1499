use ara1499::catalogo::{by_number, catalog_json, count_by_lang, grafico_svg, search, CATALOG, LANGUAGES};
use ara1499::web::{pagina_html, I18N_EN, I18N_ES, I18N_PT};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn catalog_has_exactly_the_99_family_agents() {
    assert_eq!(CATALOG.len(), 99);
    assert_eq!(CATALOG.first().unwrap().n, 1400);
    assert_eq!(CATALOG.last().unwrap().n, 1498);
    for (i, a) in CATALOG.iter().enumerate() {
        assert_eq!(a.n, 1400 + i as u32, "gap or duplicate at index {}", i);
        assert_eq!(a.port, a.n * 10);
        assert!(!a.name.is_empty() && !a.function.is_empty());
        assert_eq!(a.url(), format!("https://github.com/allyxzs/ara{}", a.n));
    }
    assert!(by_number(1499).is_none(), "hub does not catalog itself");
}

#[test]
fn language_counts() {
    let total: usize = LANGUAGES.iter().map(|l| count_by_lang(l)).sum();
    assert_eq!(total, 99);
    assert_eq!(count_by_lang("Go"), 25);
    assert_eq!(count_by_lang("TypeScript"), 25);
    assert_eq!(count_by_lang("Python"), 25);
    assert_eq!(count_by_lang("Rust"), 24);
}

#[test]
fn search_and_filter() {
    assert_eq!(search("", None).len(), 99);
    assert_eq!(search("", Some("Python")).len(), 25);
    assert!(search("moon", None).iter().all(|a| {
        a.name.to_lowercase().contains("moon") || a.function.to_lowercase().contains("moon")
    }));
    assert!(!search("moon", None).is_empty());
    let one = search("1498", None);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].name, "Search for Life Lab");
    assert!(search("zzz-no-match", None).is_empty());
    let json = catalog_json(&search("", None));
    assert!(json.contains("\"count\":99"));
}

#[test]
fn grafico_deterministic() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.starts_with("<svg"));
    for l in LANGUAGES {
        assert!(a.contains(l));
    }
}

#[test]
fn i18n_keys_identical_and_page_trilingual() {
    let keys = |d: &'static [(&'static str, &'static str)]| {
        let mut k: Vec<&str> = d.iter().map(|(k, _)| *k).collect();
        k.sort();
        k
    };
    assert_eq!(keys(I18N_EN), keys(I18N_PT));
    assert_eq!(keys(I18N_EN), keys(I18N_ES));
    let html = pagina_html();
    for l in ["en", "pt", "es"] {
        assert!(html.contains(&format!("data-lang=\"{}\"", l)));
    }
    assert!(html.contains("localStorage.getItem(\"ara1499-lang\")||\"en\""));
    assert!(html.contains("Central do Espaço"));
    assert!(html.contains("Central del Espacio"));
}

#[test]
fn readmes_cross_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{}/README.md", root)).unwrap();
    let pt = std::fs::read_to_string(format!("{}/README.pt-BR.md", root)).unwrap();
    let es = std::fs::read_to_string(format!("{}/README.es.md", root)).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && es.contains("README.md"));
    for r in [&en, &pt, &es] {
        assert!(r.contains("assets/demo.gif") && r.contains("assets/print.png"));
    }
}

#[test]
fn server_endpoints() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara1499::servidor::serve_on(listener));
    let get = |path: &str| -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(format!("GET {} HTTP/1.1\r\nhost: 127.0.0.1\r\n\r\n", path).as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    assert!(get("/api/health").contains("\"agente\":\"ara1499\""));
    assert!(get("/api/health").contains("\"porta\":14990"));
    assert!(get("/api/demo").contains("\"count\":99"));
    assert!(get("/api/catalog").contains("ara1498"));
    assert!(get("/api/search?q=moon&lang=Python").contains("\"count\""));
    assert!(get("/").contains("Central Space Hub"));
    assert!(get("/nope").contains("404"));
}
