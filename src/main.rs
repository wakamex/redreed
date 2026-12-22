//! redreed: each line of standard input with "read" respelled as it is said, "red" or "reed".
//!   redreed            respell
//!   redreed --senses   each line's readings instead, one "red" or "reed" per "read", space-separated
use std::io::{BufRead, Write};

fn main() {
    let senses = std::env::args().any(|a| a == "--senses");
    if std::env::args().any(|a| a == "-h" || a == "--help") {
        println!(
            "usage: redreed [--senses] < TEXT\n  respells each \"read\" as it is said (red or reed); --senses prints the readings instead"
        );
        return;
    }
    let out = std::io::stdout();
    let mut out = out.lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let said = if senses {
            redreed::senses(&line)
                .iter()
                .map(|&(_, _, s)| {
                    if s == redreed::Sense::Red {
                        "red"
                    } else {
                        "reed"
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            redreed::respell(&line)
        };
        if writeln!(out, "{said}").is_err() {
            break;
        }
    }
}
