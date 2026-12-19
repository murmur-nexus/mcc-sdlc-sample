use std::io::Read;
use std::process::ExitCode;

const VERSION_LINE: &str = concat!("tally ", env!("CARGO_PKG_VERSION"));

#[derive(Default, Debug, PartialEq)]
struct Counts {
    lines: usize,
    words: usize,
    bytes: usize,
}

fn count(data: &[u8]) -> Counts {
    let text = String::from_utf8_lossy(data);
    Counts {
        lines: data.iter().filter(|b| **b == b'\n').count(),
        words: text.split_whitespace().count(),
        bytes: data.len(),
    }
}

fn usage() -> &'static str {
    "usage: tally [--json] [--lines] [--bytes] [--version] [--help] [FILE...]\n\
     Reads stdin when no FILE is given. Prints lines, words and bytes.\n\
     --lines prints only the line count of each input.\n\
     --bytes prints only the byte count of each input."
}

fn main() -> ExitCode {
    let mut json = false;
    let mut only_lines = false;
    let mut only_bytes = false;
    let mut files: Vec<String> = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" => {
                println!("{VERSION_LINE}");
                return ExitCode::SUCCESS;
            }
            "--help" => {
                println!("{}", usage());
                return ExitCode::SUCCESS;
            }
            "--json" => json = true,
            "--lines" => only_lines = true,
            "--bytes" => only_bytes = true,
            a if a.starts_with("--") => {
                eprintln!("tally: unknown option {a}");
                return ExitCode::from(2);
            }
            _ => files.push(arg),
        }
    }

    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    if files.is_empty() {
        let mut buf = Vec::new();
        if let Err(e) = std::io::stdin().read_to_end(&mut buf) {
            eprintln!("tally: cannot read stdin: {e}");
            return ExitCode::from(2);
        }
        inputs.push(("-".to_string(), buf));
    } else {
        for f in &files {
            match std::fs::read(f) {
                Ok(d) => inputs.push((f.clone(), d)),
                Err(e) => {
                    eprintln!("tally: {f}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
    }

    for (name, data) in &inputs {
        let c = count(data);
        if only_lines {
            if json {
                println!("{{\"lines\":{}}}", c.lines);
            } else {
                println!("{}", c.lines);
            }
        } else if only_bytes {
            if json {
                println!("{{\"bytes\":{}}}", c.bytes);
            } else {
                println!("{}", c.bytes);
            }
        } else if json {
            println!(
                "{{\"file\":\"{}\",\"lines\":{},\"words\":{},\"bytes\":{}}}",
                name, c.lines, c.words, c.bytes
            );
        } else {
            println!("{} {} {} {}", c.lines, c.words, c.bytes, name);
        }
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_simple_text() {
        assert_eq!(
            count(b"a b\nc\n"),
            Counts {
                lines: 2,
                words: 3,
                bytes: 6
            }
        );
    }
}
