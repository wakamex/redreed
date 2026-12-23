//! The engine against PyTorch: its score for each sentence of tests/data/wikipedia-read.tsv, with the same weights
//! rounded to 4 bits, is a line of tests/data/wikipedia-scores.txt. It needs the file tools/convert.py writes, and is
//! left out when REDREED_MODEL does not name it.
use redreed::Model;

#[test]
fn scores_as_pytorch_does() {
    let Ok(file) = std::env::var("REDREED_MODEL") else {
        println!("left out: REDREED_MODEL does not name the model's file");
        return;
    };
    let model = Model::load(file).unwrap();
    let sentences = include_str!("data/wikipedia-read.tsv").lines().skip(1);
    let scores = include_str!("data/wikipedia-scores.txt").lines();
    let mut right = 0;
    for (line, want) in sentences.zip(scores) {
        let field: Vec<&str> = line.split('\t').collect();
        let (start, sentence) = (field[2].parse().unwrap(), field[4]);
        let at = sentence.char_indices().nth(start).unwrap().0;
        let (score, want) = (model.score(sentence, at), want.parse::<f32>().unwrap());
        assert!(
            (score - want).abs() < 0.03,
            "{score} is not {want}: {sentence}"
        );
        right += ((score > 0.0) == (field[1] == "red")) as usize;
    }
    println!("the model alone: {right} of 125 right");
    let [(start, end, sense)] = model.senses("Of the 40 files, the agent only read three.")[..]
    else {
        panic!("one \"read\"");
    };
    assert_eq!((start, end, sense), (32, 36, redreed::Sense::Red));
}
