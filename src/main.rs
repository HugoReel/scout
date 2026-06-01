use clap::Parser;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;
// clap's derive macro — it reads these struct fields and builds
// the CLI argument parser automatically. No manual arg parsing needed.
#[derive(Parser)]
#[command(name = "scout", about = "Search files for a pattern")]
struct Args {
/// The text pattern to search for
pattern: String,
/// Directory to search (defaults to current dir)
#[arg(default_value = ".")]
path: String,
/// Case-insensitive search
#[arg(short = 'i', long)]
ignore_case: bool,
}

fn main() {
// Args::parse() reads argv, validates it, and gives you a typed struct.
// No strings to manually parse — clap handles --help and errors too.
let args = Args::parse();
let total = search_directory(&args.path, &args.pattern, args.ignore_case);
println!("\nTotal matches: {}", total);
}
// &str means "borrowed string slice" — we don't take ownership,
// we just borrow the data for the duration of this function call.
fn search_directory(path: &str, pattern: &str, ignore_case: bool) -> u32 {
    let mut total = 0;
    for entry in WalkDir::new(path)
    .into_iter()
    .filter_map(|e| e.ok())
    {
        // .filter_map(|e| e.ok()) silently skips entries we can't read
        // (permission errors, etc.) — e.ok() converts Result to Option.
        let path = entry.path();
        if path.is_file() {
        total += search_file(path, pattern, ignore_case);
        }
    }
    total
}
fn search_file(path: &Path, pattern: &str, ignore_case: bool)-> u32 {
    let Ok(content) = fs::read_to_string(path) else {
        return 0;
    };
    let mut count = 0;

    for (line_num, line) in content.lines().enumerate() {
        let matches = if ignore_case {
            let line_lower = line.to_lowercase();
            let pattern_lower = pattern.to_lowercase();
            line_lower.contains(pattern_lower.as_str())
        } else {
            line.contains(pattern)
        };

        if matches {
            println!("{}:{}: {}", path.display(), line_num + 1, line);
            count += 1;
        }
    }
    count
}
    
