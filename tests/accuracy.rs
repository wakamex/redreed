//! The public benchmarks: Google Research's Wikipedia Homograph Data for "read" (tests/data/wikipedia-read.tsv,
//! Apache-2.0, see tests/data/WIKIPEDIA-HOMOGRAPH-LICENSE) and short sentences as coding agents write them
//! (tests/data/everyday.tsv). Each score is printed, and a drop below the floor fails. tests/data/rules.tsv has a
//! sentence for each rule.
use redreed::{Sense, senses};

fn label(s: &str) -> Sense {
    if s == "red" { Sense::Red } else { Sense::Reed }
}

/// The sense redreed gives the "read" starting at character `start` of `sentence`.
fn sense_at_char(sentence: &str, start: usize) -> Option<Sense> {
    let byte = sentence.char_indices().nth(start).map(|(b, _)| b)?;
    senses(sentence)
        .into_iter()
        .find(|&(s, e, _)| s <= byte && byte < e)
        .map(|(_, _, sense)| sense)
}

#[test]
fn wikipedia_homograph_data() {
    let text = include_str!("data/wikipedia-read.tsv");
    let (mut right, mut all, mut eval_right, mut eval_all) = (0, 0, 0, 0);
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (split, want, start, sentence) =
            (f[0], label(f[1]), f[2].parse::<usize>().unwrap(), f[4]);
        let ok = sense_at_char(sentence, start) == Some(want);
        right += ok as usize;
        all += 1;
        if split == "eval" {
            eval_right += ok as usize;
            eval_all += 1;
        }
        if !ok {
            println!("wrong ({}): {sentence}", f[1]);
        }
    }
    println!(
        "Wikipedia Homograph Data: {right} of {all} right, its eval split {eval_right} of {eval_all}"
    );
    assert!(right * 100 >= all * 90, "{right} of {all}");
}

#[test]
fn everyday_sentences() {
    let text = include_str!("data/everyday.tsv");
    let (mut right, mut all) = (0, 0);
    for line in text.lines().skip(1) {
        let (want, sentence) = line.split_once('\t').unwrap();
        let got = senses(sentence).first().map(|&(_, _, s)| s);
        right += (got == Some(label(want))) as usize;
        all += 1;
        if got != Some(label(want)) {
            println!("wrong ({want}): {sentence}");
        }
    }
    println!("everyday sentences: {right} of {all} right");
    assert!(right + 1 >= all, "{right} of {all}");
}

/// tests/data/rules.tsv holds a short sentence for each thing the rules know, and all of them must be right.
#[test]
fn a_sentence_for_each_rule() {
    for line in include_str!("data/rules.tsv").lines().skip(1) {
        let (want, sentence) = line.split_once('\t').unwrap();
        assert_eq!(senses(sentence)[0].2, label(want), "{sentence}");
    }
}

#[test]
fn respells_keeping_case_and_compounds() {
    assert_eq!(
        redreed::respell("The agent read the file; please read it read-only."),
        "The agent red the file; please reed it reed-only."
    );
    assert_eq!(
        redreed::respell("Read the logs. I have re-read them."),
        "Reed the logs. I have re-red them."
    );
    assert_eq!(
        redreed::respell("READ ME. I misread it, so I reread it; please don't misread it."),
        "Reed ME. I mis-red it, so I re-red it; please don't misreed it."
    );
    assert_eq!(
        redreed::respell("Thread readers are unread."),
        "Thread readers are unread."
    );
}

#[test]
fn places_are_those_of_the_word_alone() {
    let text =
        "Set cache_read_tokens, re-read read.csv and the file's read-only copy; Read's here.";
    let found = senses(text);
    assert_eq!(found.len(), 5);
    for (start, end, _) in found {
        assert_eq!(text[start..end].to_lowercase(), "read");
    }
    let spellings = redreed::spellings("Proofread it read-only.");
    assert_eq!(
        spellings,
        [
            (0..9, "Proofreed".to_string()),
            (13..17, "reed".to_string())
        ]
    );
}

#[test]
fn places_hold_beside_longer_letters() {
    assert_eq!(
        redreed::respell("The agent’s tool read it; don’t read it."),
        "The agent’s tool red it; don’t reed it."
    );
    assert_eq!(
        redreed::respell("é_read and x_read_éread"),
        "é_reed and x_reed_éread"
    );
}

#[test]
fn the_sentence_before_settles_an_open_tense() {
    for (want, text) in [
        ("red", "The visitors sat down. They read the menu."),
        (
            "reed",
            "The visitors sit and it is quiet. They read the menu.",
        ),
        ("red", "The museum was full. The visitors read the signs."),
        ("reed", "The museum is full. The visitors read the signs."),
        // Its own time word comes first, and the sentence after does not count.
        (
            "reed",
            "The museum was full. The visitors read the signs every day.",
        ),
        ("reed", "The visitors read the signs. The museum was full."),
        // I, you and we keep to their own sentence.
        ("red", "The museum is full. We read the signs."),
    ] {
        assert_eq!(senses(text)[0].2, label(want), "{text}");
    }
}
