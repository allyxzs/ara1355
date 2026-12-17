use ara1355::grafico::grafico_svg;
use ara1355::json::parse;
use ara1355::nucleo::{curate, demo, parse_input, report};
use std::process::ExitCode;

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() {
            lang = raw[i + 1].clone();
            i += 2;
        } else {
            args.push(raw[i].clone());
            i += 1;
        }
    }
    if !matches!(lang.as_str(), "en" | "pt" | "es") {
        eprintln!("--lang must be en, pt or es");
        return ExitCode::FAILURE;
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    match cmd {
        "--version" | "-V" | "version" => {
            println!("ara1355 {}", ara1355::VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => match demo() {
            Ok((curation, _)) => { print!("{}", report(&curation, &lang, true)); ExitCode::SUCCESS }
            Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
        },
        "curate" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: ara1355 curate <file.json>");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(path)
                .map_err(|e| e.to_string())
                .and_then(|text| parse(&text))
                .and_then(|input| parse_input(&input).map(|(l, p)| curate(l, &p)))
            {
                Ok(curation) => { print!("{}", report(&curation, &lang, false)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
            }
        }
        "grafico" => match demo() {
            Ok((curation, _)) => {
                let svg = grafico_svg(&curation);
                match args.get(1) {
                    Some(path) => match std::fs::write(path, &svg) {
                        Ok(()) => { println!("wrote {path}"); ExitCode::SUCCESS }
                        Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
                    },
                    None => { print!("{svg}"); ExitCode::SUCCESS }
                }
            }
            Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
        },
        "serve" => match ara1355::web::serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
        },
        _ => {
            println!("ARA 1355 — Craft Curator\n\nUsage:\n  ara1355 demo [--lang en|pt|es]\n  ara1355 curate <file.json>\n  ara1355 grafico [output.svg]\n  ara1355 serve        # http://127.0.0.1:13550\n  ara1355 --version");
            ExitCode::SUCCESS
        }
    }
}
