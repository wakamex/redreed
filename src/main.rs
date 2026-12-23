//! redreed: each line of standard input with "read" respelled as it is said, "red" or "reed".
//!   redreed            respell
//!   redreed --senses   each line's readings instead, one "red" or "reed" per "read", space-separated
//!   redreed --spans    each line's "read"s as START END SENSE triples (the word's byte offsets in the line),
//!                      space-separated, for a program that respells the text itself; an empty line for none
//! With --model FILE a language model answers where it is sure, and the rules elsewhere.
use redreed::{Model, Sense};
use std::io::{BufRead, Write};

const USAGE: &str = "usage: redreed [--senses | --spans] [--model FILE] < TEXT
  respells each \"read\" in each line as it is said (red or reed)
  --senses  prints each line's readings instead, one red or reed per \"read\"
  --spans   prints each \"read\" as START END SENSE (byte offsets in its line), a line of output per line of input
  --model   asks a language model too: the file that tools/convert.py in the repository writes";

fn main() {
    let arg = |a: &str| std::env::args().any(|x| x == a);
    if arg("-h") || arg("--help") {
        println!("{USAGE}");
        return;
    }
    let (senses, spans) = (arg("--senses"), arg("--spans"));
    let stop = |why: String| -> ! {
        eprintln!("redreed: {why}");
        std::process::exit(1)
    };
    let model = arg("--model").then(|| {
        let file = std::env::args().skip_while(|x| x != "--model").nth(1);
        let file = file.unwrap_or_else(|| stop("--model needs a file".into()));
        Model::load(&file).unwrap_or_else(|error| stop(format!("{file}: {error}")))
    });
    let judge = |line: &str| {
        model
            .as_ref()
            .map_or_else(|| redreed::senses(line), |m| m.senses(line))
    };
    let respell = |line: &str| {
        model
            .as_ref()
            .map_or_else(|| redreed::respell(line), |m| m.respell(line))
    };
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let mut said = String::new();
        if senses || spans {
            for (start, end, sense) in judge(&line) {
                if !said.is_empty() {
                    said.push(' ');
                }
                if spans {
                    said += &format!("{start} {end} ");
                }
                said += if sense == Sense::Red { "red" } else { "reed" };
            }
        } else {
            said = respell(&line);
        }
        said.push('\n');
        // (flushed each line, for a program that sends a line and waits for its answer)
        let sent = out.write_all(said.as_bytes()).and_then(|()| out.flush());
        if sent.is_err() {
            break;
        }
    }
}
