//! The engine against PyTorch: its score for each sentence of tests/data/wikipedia-read.tsv, with the same weights
//! rounded to 4 bits, is a line of tests/data/wikipedia-scores.txt. It needs the file tools/convert.py writes, and is
//! left out when REDREED_MODEL does not name it. tests/data/words.tsv has a sentence for each way each other word is
//! said, and the model must be sure of all of them.
use redreed::Model;

fn model() -> Option<Model> {
    let Ok(file) = std::env::var("REDREED_MODEL") else {
        println!("left out: REDREED_MODEL does not name the model's file");
        return None;
    };
    Some(Model::load(file).unwrap())
}

#[test]
fn scores_as_pytorch_does() {
    let Some(model) = model() else { return };
    let sentences = include_str!("data/wikipedia-read.tsv").lines().skip(1);
    let scores = include_str!("data/wikipedia-scores.txt").lines();
    let mut right = 0;
    for (line, want) in sentences.zip(scores) {
        let field: Vec<&str> = line.split('\t').collect();
        let (start, sentence) = (field[2].parse().unwrap(), field[4]);
        let at = sentence.char_indices().nth(start).unwrap().0;
        let (score, want) = (
            model.score(sentence, at..at + 4),
            want.parse::<f32>().unwrap(),
        );
        assert!(
            (score - want).abs() < 0.03,
            "{score} is not {want}: {sentence}"
        );
        right += ((score > 0.0) == (field[1] == "red")) as usize;
    }
    println!("the model alone: {right} of 125 right");
    assert_eq!(
        model.respell("Of the 40 files, the agent only read three."),
        "Of the 40 files, the agent only red three."
    );
}

#[test]
fn says_the_other_words_both_ways() {
    let Some(model) = model() else { return };
    for line in include_str!("data/words.tsv").lines().skip(1) {
        let (want, sentence) = line.split_once('\t').unwrap();
        let spellings = model.spellings(sentence);
        assert!(
            spellings.iter().any(|(_, said)| said == want),
            "{want}: {spellings:?} in {sentence}"
        );
    }
    // The curly apostrophe is two bytes longer than the straight one the model is given.
    assert_eq!(
        model.respell("It’s easy: use the log. The record's end stays."),
        "It’s easy: yooz the log. The record's end stays."
    );
    assert_eq!(
        model.respell("Close-to-close variance, not record-to-record."),
        "Cloze-to-cloze variance, not rekord-to-rekord."
    );
}
