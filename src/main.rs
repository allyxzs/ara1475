use ara1475::grafico::chart_svg;
use ara1475::health_json;
use ara1475::json::{parse_clusters, parse_options};
use ara1475::nucleo::{catalog, explore, roman, summary_json, Summary};
use ara1475::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1475 — Explorador de Aglomerados Globulares (demo, 2026-12-18)",
        "es" => "ARA 1475 — Explorador de Cúmulos Globulares (demo, 2026-12-18)",
        _ => "ARA 1475 — Globular Cluster Explorer (demo, 2026-12-18)",
    };
    println!("{}", title);
    for e in &s.ranking {
        let c = &e.cluster;
        println!(
            "- {:<16} {:<15} {:>5.1} kly  mag {:>4.1}  class {:<4} diam {:>6.1} pc  density {:>7.0} Msun/pc3  escape {:>5.1} km/s{}",
            c.name, c.constellation, c.distance_kly, c.magnitude, roman(c.concentration),
            e.linear_diameter_pc, e.mean_density, e.escape_kms,
            if e.high_concentration { "  [high concentration]" } else { "" }
        );
    }
    println!(
        "{} clusters · nearest {} · most massive {} · densest {} · mean age {:.1} Gyr",
        s.count, s.nearest, s.most_massive, s.densest, s.mean_age_gyr
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14750").expect("bind 127.0.0.1:14750");
    println!("ARA 1475 Globular Cluster Explorer at http://127.0.0.1:14750");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json", health_json());
        } else if first.starts_with("GET /api/demo") {
            let s = explore(&catalog(), "distance", 0.0, 0.0).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/explore") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            let (sort, max_d, min_m) = parse_options(body);
            match parse_clusters(body).and_then(|c| explore(&c, &sort, max_d, min_m)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1475 1.0.0"),
        "demo" => show(&explore(&catalog(), "distance", 0.0, 0.0).unwrap(), lang),
        "explore" | "explorar" => {
            let path = args.get(1).expect("usage: ara1475 explore exemplo/clusters.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let clusters = parse_clusters(&raw).expect("parse clusters");
            let (sort, max_d, min_m) = parse_options(&raw);
            show(&explore(&clusters, &sort, max_d, min_m).expect("explore"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&catalog())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | explore <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
