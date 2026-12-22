//! Scores redreed on a file of labelled sentences, `sense<TAB>sentence` a line after a header line, judging the
//! first "read" of each: cargo run --release --example score -- FILE...
fn main() {
    for path in std::env::args().skip(1) {
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let (mut right, mut all) = (0, 0);
        for line in text.lines().skip(1) {
            let Some((want, sentence)) = line.split_once('\t') else {
                continue;
            };
            let got = redreed::senses(sentence).first().map(|&(_, _, s)| {
                if s == redreed::Sense::Red {
                    "red"
                } else {
                    "reed"
                }
            });
            right += (got == Some(want)) as usize;
            all += 1;
        }
        println!(
            "{path}: {right} of {all} right ({:.1}%)",
            100.0 * right as f64 / all.max(1) as f64
        );
    }
}
