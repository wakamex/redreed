//! redreed: each line of standard input with "read" respelled as it is said, "red" or "reed".
//!   redreed            respell
//!   redreed --senses   each line's readings instead, one "red" or "reed" per "read", space-separated
//!   redreed --spans    each line's "read"s as START END SENSE triples (the word's byte offsets in the line),
//!                      space-separated, for a program that respells the text itself; an empty line for none
use redreed::Sense;
use std::io::{BufRead, Write};

const USAGE: &str = "usage: redreed [--senses | --spans] < TEXT
  respells each \"read\" in each line as it is said (red or reed)
  --senses  prints each line's readings instead, one red or reed per \"read\"
  --spans   prints each \"read\" as START END SENSE (byte offsets in its line), a line of output per line of input";

fn name(s: Sense) -> &'static str {
    if s == Sense::Red { "red" } else { "reed" }
}

fn main() {
    let arg = |a: &str| std::env::args().any(|x| x == a);
    if arg("-h") || arg("--help") {
        println!("{USAGE}");
        return;
    }
    let (senses, spans) = (arg("--senses"), arg("--spans"));
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let found = redreed::senses(&line);
        let said = if spans {
            found
                .iter()
                .map(|&(a, b, s)| format!("{a} {b} {}", name(s)))
                .collect::<Vec<_>>()
                .join(" ")
        } else if senses {
            found
                .iter()
                .map(|&(_, _, s)| name(s))
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            redreed::respell(&line)
        };
        // (flushed each line, for a program that sends a line and waits for its answer)
        if writeln!(out, "{said}").and_then(|()| out.flush()).is_err() {
            break;
        }
    }
}
