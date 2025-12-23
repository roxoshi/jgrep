use std::fs::File;
use std::io::{self, BufRead, BufReader};
use regex::RegexBuilder;
use walkdir::WalkDir;
use std::path::{Path, PathBuf};
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    pattern: String,

    #[arg(default_value = ".")]
    path: PathBuf,

    #[arg(short, long)]
    ignore_case: bool,
}

fn main() {
    let args = Args::parse();

    // Compile regex based on user flags
    let re = RegexBuilder::new(&args.pattern)
        .case_insensitive(args.ignore_case)
        .build()
        .expect("Invalid regex");
    
    // Walkdir handles the recursion of finding in directory
    for entry in WalkDir::new(&args.path)
        .into_iter()
        .filter_map(|e| e.ok()) // Ignore if access denied
    {
        let path = entry.path();
        
        if path.is_file() {
            if let Err(e) = search_in_file(&re, path) {
                eprintln!("Count not read {}: {}", path.display(), e);
            }
        }    
    }
}

fn search_in_file(re: &regex::Regex, path: &Path) -> io::Result<()> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut line_count = 1;

    while reader.read_line(&mut line)? > 0 {
        if re.is_match(&line) {
            println!("{}:{}: {}", path.display(), line_count, line.trim_end());
        }
        line.clear();
        line_count += 1;
    }
    Ok(())
}
