use graphite::state::{AppState, ViewMode};
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let path = match args.next() {
        Some(p) => PathBuf::from(p),
        None => {
            eprintln!("Usage: render_snapshot <path-to-markdown>");
            std::process::exit(2);
        }
    };

    let mut state = AppState::new_with_welcome();
    if let Err(err) = state.open_file(&path) {
        eprintln!("Failed to open {}: {err}", path.display());
        std::process::exit(1);
    }
    state.set_view_mode(ViewMode::Notepad);

    let json = serde_json::to_string(&state.snapshot()).expect("serialize snapshot");
    println!("{json}");
}
