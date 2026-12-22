mod audio;
mod auto;
mod cli;
mod engine;
mod export;
mod gpu;
mod lucide;
mod media;
mod model;
mod motion;
mod presets;
mod shot;
mod text;
mod ui;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let r = match a.first().map(|s| s.as_str()) {
        None => ui::open(None),
        Some(f) if f.ends_with(".hardcut") && a.len() == 1 => ui::open(Some(f.into())),
        Some("shot") => shot::run(&a[1..]),
        _ => cli::run(&a),
    };
    if let Err(e) = r {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}
