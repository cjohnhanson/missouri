//! The existing project the local-build page adds a suite to.

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("--help") => println!("Usage: my-tool [--help]"),
        _ => {
            eprintln!("my-tool: try --help");
            std::process::exit(2);
        }
    }
}
