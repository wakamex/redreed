//! redreed: each line of standard input with "read" respelled as it is said, "red" or "reed".
//!   redreed            respell
//!   redreed --senses   each line's new spellings alone, one "red" or "reed" per "read", space-separated
//!   redreed --spans    the same as START END SPELLING triples (the word's byte offsets in the line, then what to
//!                      write there), for a program that respells the text itself; an empty line for none
//! With --model FILE a language model answers where it is sure, and the rules elsewhere. Other words said in two
//! ways, such as "live" and "record", are then respelled too where it is sure.
use redreed::Model;
use std::io::{BufRead, Write};

const USAGE: &str = "usage: redreed [--senses | --spans] [--model FILE] < TEXT
  respells each \"read\" in each line as it is said (red or reed)
  --senses  prints each line's new spellings alone, one red or reed per \"read\"
  --spans   prints each as START END SPELLING (byte offsets in its line), a line of output per line of input
  --model   asks a language model too, about other words such as \"live\" as well: the file that tools/convert.py
            in the repository writes";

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
    let spellings = |line: &str| match &model {
        Some(model) => model.spellings(line),
        None => redreed::spellings(line),
    };
    let respell = |line: &str| match &model {
        Some(model) => model.respell(line),
        None => redreed::respell(line),
    };
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        let each = |(at, said): (std::ops::Range<usize>, String)| match spans {
            true => format!("{} {} {said}", at.start, at.end),
            false => said.to_lowercase(),
        };
        let mut said = match senses || spans {
            true => Vec::from_iter(spellings(&line).into_iter().map(each)).join(" "),
            false => respell(&line),
        };
        said.push('\n');
        // (flushed each line, for a program that sends a line and waits for its answer)
        let sent = out.write_all(said.as_bytes()).and_then(|()| out.flush());
        if sent.is_err() {
            break;
        }
    }
}
