use std::fs::File;
use std::io::{self, BufRead, BufReader};
use regex::RegexBuilder;
use std::path::PathBuf;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    pattern: String,
    file: PathBuf,

    #[arg(short, long)]
    ignore_case: bool,
}

fn main() {
    let args = Args::parse();

    // Compile regex based on user flags
    let re = match RegexBuilder::new(&args.pattern)
        .case_insensitive(args.ignore_case)
        .build() {
            Ok(re) => re,
            Err(e) => {
                eprintln!("invalid regex pattern: {}", e);
                std::process::exit(1);
            }
        };
    
    if let Err(e) = run(&re, &args.file) {
        eprintln!("Application error: {}", e);
        std::process::exit(1);
    }
}

fn run(re: &regex::Regex, path: &PathBuf) -> io::Result<()> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    let mut line_count = 1;

    while reader.read_line(&mut line)? > 0 {
        if re.is_match(&line) {
            print!("{}: {}", line_count, line);
        }
        line.clear();
        line_count += 1;
    }
    Ok(())
}
