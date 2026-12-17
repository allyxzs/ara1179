use ara1179::grafico::grafico;
use ara1179::nucleo::{analyze_json, demo, Summary};
use ara1179::web::serve;
use std::process::ExitCode;

fn print_summary(s: &Summary, lang: &str, demo_mode: bool) {
    let (title, tail) = match lang {
        "pt" => ("Plano de Neurodiversidade", format!("custo semanal {:.0} \u{b7} recuperação {:.0} \u{b7} líquido {:+.0} \u{b7} cobertura {}/6 \u{b7} equilíbrio {}", s.weekly_cost, s.weekly_restore, s.net, s.coverage, s.balance)),
        "es" => ("Plan de Neurodivergencia", format!("costo semanal {:.0} \u{b7} recuperación {:.0} \u{b7} neto {:+.0} \u{b7} cobertura {}/6 \u{b7} equilibrio {}", s.weekly_cost, s.weekly_restore, s.net, s.coverage, s.balance)),
        _ => ("Neurodiversity Plan", format!("weekly cost {:.0} \u{b7} restore {:.0} \u{b7} net {:+.0} \u{b7} coverage {}/6 \u{b7} balance {}", s.weekly_cost, s.weekly_restore, s.net, s.coverage, s.balance)),
    };
    if demo_mode { println!("ARA 1179 — {title} (demo, 2026-12-17)"); } else { println!("ARA 1179 — {title}"); }
    for (label, detail, value) in &s.items { println!("- {label:<38} {value}  {detail}"); }
    println!("{tail}");
    if !s.gaps.is_empty() { println!("gaps: {}", s.gaps.join(", ")); }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en".to_string(); let mut rest = Vec::new(); let mut i = 0;
    while i < args.len() {
        if args[i] == "--lang" && i + 1 < args.len() { lang = args[i + 1].clone(); i += 2; }
        else { rest.push(args[i].clone()); i += 1; }
    }
    let cmd = rest.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => { println!("ara1179 1.0.0"); ExitCode::SUCCESS }
        "demo" => { print_summary(&demo(), &lang, true); ExitCode::SUCCESS }
        "plan" => {
            let Some(path) = rest.get(1) else { eprintln!("usage: ara1179 plan <file.json>"); return ExitCode::FAILURE; };
            match std::fs::read_to_string(path).map_err(|e| e.to_string()).and_then(|t| analyze_json(&t)) {
                Ok(s) => { print_summary(&s, &lang, false); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
            }
        }
        "grafico" => {
            let svg = grafico(&demo());
            match rest.get(1) {
                Some(path) => match std::fs::write(path, svg) { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } },
                None => { print!("{svg}"); ExitCode::SUCCESS }
            }
        }
        "serve" => match serve() { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } },
        _ => { eprintln!("usage: ara1179 [demo|plan <file.json>|grafico [path]|serve|--version] [--lang en|pt|es]"); ExitCode::FAILURE }
    }
}
