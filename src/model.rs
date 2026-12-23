//! The gap test: a small language model is given the sentence with its "read" hidden, and past forms of other verbs
//! ("wrote", "seen") or base forms ("write", "see") fit the gap better. Other words are told apart in the same way:
//! verbs fit in place of the "use" said "yooz", nouns in place of the other.
//!
//! The model is [DistilRoBERTa](https://huggingface.co/distilbert/distilroberta-base) (Apache-2.0), a transformer of 6
//! layers, [trained further](https://huggingface.co/wakamex/redreed-distilroberta-gguf) on this one question. Its file,
//! which `tools/convert.py` writes, has 4 bits a weight, in ggml's GGUF and Q4_0 formats. The weights are unpacked to
//! 32-bit floating-point numbers as they are used.

use crate::words::{HOMOGRAPHS, list, with_s};
use crate::{Found, Sense, find, spelled, written};
use std::{collections::HashMap, fs, io, ops::Range, path::Path, sync::Arc, thread};

/// The pieces of text that mark its start and its end, one the model does not know, and a gap.
const START: usize = 0;
const END: usize = 2;
const UNKNOWN: usize = 3;
const GAP: usize = 50264;
/// How many pieces it is given on each side of the gap, so that a text without full stops takes no longer.
const REACH: usize = 32;

/// What the model holds for a piece, and inside the second half of a layer. Each head of a layer compares 64 numbers.
type Row = [f32; WIDTH];
const WIDTH: usize = 768;
const INNER: usize = 4 * WIDTH;
const HEAD: usize = 64;

/// The rules and a language model together: the model answers where it is sure, and the rules elsewhere.
pub struct Model {
    vocabulary: HashMap<String, usize>,
    /// The pairs of pieces that are joined, "a b", by which comes first.
    merges: HashMap<String, usize>,
    /// For each word said in two ways, the pieces that fit in its place either way, inside a sentence and at its start.
    fits: HashMap<&'static str, [[Vec<usize>; 2]; 2]>,
    words: Table<WIDTH>,
    places: Table<WIDTH>,
    norm: Norm,
    layers: Vec<Layer>,
    head: Linear<WIDTH, WIDTH>,
    head_norm: Norm,
    head_bias: Vec<f32>,
    curve: Vec<f32>,
}

impl Model {
    /// Loads the file `tools/convert.py` writes.
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let bytes = Arc::new(fs::read(path)?);
        let mut file = File::open(&bytes).ok_or_else(|| wrong("not a GGUF file"))?;
        let mut numbered = |name: &str| -> HashMap<String, usize> {
            let list = file.lists.remove(name).unwrap_or_default().into_iter();
            list.enumerate().map(|(n, text)| (text, n)).collect()
        };
        let vocabulary = numbered("tokenizer.ggml.tokens");
        let merges = numbered("tokenizer.ggml.merges");
        // The words of the lists that are one piece to the model.
        let known = |lists: &str, s_form: bool, piece: fn(&str) -> String| {
            let words = lists.split('+').flat_map(|name| list(name).split(' '));
            let words = words.map(|w| if s_form { with_s(w) } else { w.into() });
            words
                .filter_map(|w| vocabulary.get(&piece(&w)).copied())
                .collect()
        };
        let inside = |w: &str| format!("Ġ{w}");
        let first = |w: &str| w[..1].to_uppercase() + &w[1..];
        let fits = HOMOGRAPHS.iter().map(|(word, h)| {
            let s_form = word.ends_with('s');
            let either = h
                .fits
                .map(|lists| [inside, first].map(|p| known(lists, s_form, p)));
            (*word, either)
        });
        Ok(Model {
            fits: fits.collect(),
            words: file.table("token_embd.weight", vocabulary.len())?,
            places: file.table("position_embd.weight", 514)?,
            norm: file.norm("token_embd_norm")?,
            layers: (0..6).map(|n| file.layer(n)).collect::<Result<_, _>>()?,
            head: file.linear("cls")?,
            head_norm: file.norm("cls.norm")?,
            head_bias: file.numbers("cls.output.bias", vocabulary.len())?,
            curve: curve(),
            vocabulary,
            merges,
        })
    }

    /// [`crate::spellings`], with the model's answer where it is sure, and with the other words it is sure of.
    pub fn spellings(&self, text: &str) -> Vec<(Range<usize>, String)> {
        let (plain, mut found) = find(text, true);
        let cores = thread::available_parallelism().map_or(1, usize::from);
        let share = found.len().div_ceil(cores).max(1);
        thread::scope(|s| {
            for some in found.chunks_mut(share) {
                s.spawn(|| some.iter_mut().for_each(|f| self.judge(&plain, f)));
            }
        });
        spelled(text, found)
    }

    /// `text` with its [`Model::spellings`].
    pub fn respell(&self, text: &str) -> String {
        written(text, self.spellings(text))
    }

    fn judge(&self, plain: &str, found: &mut Found) {
        let score = self.score(&plain[found.sentence.clone()], found.at.clone());
        if score.abs() > 1.0 {
            found.sense = Some(if score > 0.0 { Sense::Red } else { Sense::Reed });
        }
    }

    /// How much better what fits the first way of saying the word at `at` of `sentence` fits in its place than what
    /// fits the second: for "read", past forms of other verbs than base forms. It is the logarithm of the odds, above
    /// 0 for the first ("red"); beyond 1 either way, it is sure. 0 for a word that is not said in two ways.
    pub fn score(&self, sentence: &str, at: Range<usize>) -> f32 {
        let low = sentence.to_ascii_lowercase();
        let (before, word, after) = (&low[..at.start], &low[at.clone()], &low[at.end..]);
        let Some(fits) = self.fits.get(word) else {
            return 0.0;
        };
        // Joined to itself, as in "close-to-close", it is the noun. The model would go by the other one.
        let joined =
            before.ends_with(&format!("{word}-to-")) || after.starts_with(&format!("-to-{word}"));
        let noun = HOMOGRAPHS[word]
            .fits
            .iter()
            .position(|f| f.contains("noun"));
        if let (true, Some(n)) = (joined, noun) {
            return [f32::INFINITY, f32::NEG_INFINITY][n];
        }
        let before = self.pieces(sentence[..at.start].trim_end());
        let after = self.pieces(&sentence[at.end..]);
        let mut ids = vec![START];
        ids.extend(&before[before.len().saturating_sub(REACH)..]);
        let gap = ids.len();
        ids.push(GAP);
        ids.extend(after.iter().take(REACH));
        ids.push(END);

        let held = self.held(&ids, gap);
        let [one, other] = fits.each_ref().map(|places| {
            let odds = |&id: &usize| dot(&self.words.row(id), &held) + self.head_bias[id];
            let words = &places[(at.start == 0) as usize];
            words.iter().map(odds).map(f32::exp).sum::<f32>().ln()
        });
        one - other
    }

    /// What the model holds at the gap once it has seen all the pieces.
    fn held(&self, ids: &[usize], gap: usize) -> Row {
        let mut x: Vec<Row> = ids.iter().map(|&id| self.words.row(id)).collect();
        for (n, row) in x.iter_mut().enumerate() {
            add(row, &self.places.row(n + 2)); // (the model's places start at 2)
        }
        self.norm.apply(&mut x);
        for (n, layer) in self.layers.iter().enumerate() {
            let last = n + 1 == self.layers.len();
            let some = if last { gap..gap + 1 } else { 0..ids.len() };
            x = layer.apply(&x, some, &self.curve);
        }
        x = self.head.apply(&x);
        bend(&mut x, &self.curve);
        self.head_norm.apply(&mut x);
        x[0]
    }

    /// The text cut into the model's pieces: each word's bytes, joined pair by pair in the order of `merges`.
    fn pieces(&self, text: &str) -> Vec<usize> {
        let mut ids = Vec::new();
        for word in words(text) {
            let mut parts: Vec<String> = word.bytes().map(|b| letter(b).to_string()).collect();
            let order = |parts: &[String], k: usize| {
                let pair = format!("{} {}", parts[k - 1], parts[k]);
                self.merges.get(&pair).map(|&order| (order, k))
            };
            while let Some((_, k)) = (1..parts.len()).filter_map(|k| order(&parts, k)).min() {
                let right = parts.remove(k);
                parts[k - 1] += &right;
            }
            let id = |part| self.vocabulary.get(part).copied().unwrap_or(UNKNOWN);
            ids.extend(parts.iter().map(id));
        }
        ids
    }
}

/// GPT-2's words: an English ending such as 'll, or a run of letters, digits or other marks with the space before it.
fn words(text: &str) -> Vec<&str> {
    let kind = |c: char| match c {
        c if c.is_whitespace() => 0,
        c if c.is_alphabetic() => 1,
        c if c.is_numeric() => 2,
        _ => 3,
    };
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let endings = ["'s", "'t", "'re", "'ve", "'m", "'ll", "'d"];
        let end = match endings.iter().find(|e| rest.starts_with(**e)) {
            Some(ending) => ending.len(),
            None => {
                let run = |s: &str| {
                    let first = s.chars().next().map(kind);
                    let end = s.find(|c| Some(kind(c)) != first).unwrap_or(s.len());
                    (first, end)
                };
                match (rest.strip_prefix(' ').map(run), run(rest)) {
                    (Some((Some(1..), end)), _) => end + 1,
                    // Of several spaces the last goes with the next word.
                    (_, (Some(0), end)) if end < rest.len() => {
                        let last = rest[..end].char_indices().next_back();
                        last.map_or(end, |(k, _)| if k > 0 { k } else { end })
                    }
                    (_, (_, end)) => end,
                }
            }
        };
        let (word, after) = rest.split_at(end);
        out.push(word);
        rest = after;
    }
    out
}

/// The letter that stands for a byte in the vocabulary: itself where it is printed, else one from U+0100 on.
fn letter(byte: u8) -> char {
    let shown = |b: u8| matches!(b, b'!'..=b'~' | 0xa1..=0xac | 0xae..);
    if shown(byte) {
        return byte as char;
    }
    let hidden = (0..byte).filter(|&b| !shown(b)).count();
    char::from_u32(0x100 + hidden as u32).unwrap_or(' ')
}

/// A layer: each piece gathers from the others what its heads look for, then goes through two tables of its own.
struct Layer {
    query: Linear<WIDTH, WIDTH>,
    key: Linear<WIDTH, WIDTH>,
    value: Linear<WIDTH, WIDTH>,
    output: Linear<WIDTH, WIDTH>,
    output_norm: Norm,
    up: Linear<WIDTH, INNER>,
    down: Linear<INNER, WIDTH>,
    down_norm: Norm,
}

impl Layer {
    /// What the layer makes of the pieces `some`, given all of them in `x`.
    fn apply(&self, x: &[Row], some: Range<usize>, curve: &[f32]) -> Vec<Row> {
        let own = &x[some];
        let (query, key, value) = (
            self.query.apply(own),
            self.key.apply(x),
            self.value.apply(x),
        );
        let mut seen = vec![[0.0; WIDTH]; own.len()];
        for (query, seen) in query.iter().zip(&mut seen) {
            for (head, seen) in seen.as_chunks_mut::<HEAD>().0.iter_mut().enumerate() {
                let fit =
                    |key: &Row| dot(part(query, head), part(key, head)) / (HEAD as f32).sqrt();
                let fits: Vec<f32> = key.iter().map(fit).collect();
                let most = fits.iter().copied().fold(f32::MIN, f32::max);
                let shares: Vec<f32> = fits.iter().map(|fit| (fit - most).exp()).collect();
                let all: f32 = shares.iter().sum();
                for (share, value) in shares.iter().zip(&value) {
                    let pairs = seen.iter_mut().zip(part(value, head));
                    pairs.for_each(|(seen, value)| *seen += share / all * value);
                }
            }
        }
        let mut y = self.output.apply(&seen);
        add(y.as_flattened_mut(), own.as_flattened());
        self.output_norm.apply(&mut y);
        let mut inner = self.up.apply(&y);
        bend(&mut inner, curve);
        let mut z = self.down.apply(&inner);
        add(z.as_flattened_mut(), y.as_flattened());
        self.down_norm.apply(&mut z);
        z
    }
}

/// The numbers of a row that one head compares.
fn part(row: &Row, head: usize) -> &[f32; HEAD] {
    &row.as_chunks().0[head]
}

struct Linear<const IN: usize, const OUT: usize> {
    table: Table<IN>,
    bias: Vec<f32>,
}

impl<const IN: usize, const OUT: usize> Linear<IN, OUT> {
    fn apply(&self, x: &[[f32; IN]]) -> Vec<[f32; OUT]> {
        let mut out = vec![[0.0; OUT]; x.len()];
        out.iter_mut().for_each(|out| add(out, &self.bias));
        self.table.times(x, &mut out);
        out
    }
}

struct Norm {
    scale: Vec<f32>,
    bias: Vec<f32>,
}

impl Norm {
    /// Gives each row mean 0 and variance 1, then this norm's own scale and bias.
    fn apply(&self, x: &mut [Row]) {
        for row in x {
            let mean = row.iter().sum::<f32>() / WIDTH as f32;
            let variance = row.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / WIDTH as f32;
            let scale = 1.0 / (variance + 1e-5).sqrt();
            for ((v, s), b) in row.iter_mut().zip(&self.scale).zip(&self.bias) {
                *v = (*v - mean) * scale * s + b;
            }
        }
    }
}

/// Weights in ggml's Q4_0 format, 32 neighbours in a row to a block, left where the file has them.
struct Table<const COLUMNS: usize> {
    file: Arc<Vec<u8>>,
    at: Range<usize>,
}

/// A scale as a 16-bit number, then a weight in each half of 16 bytes: the first 16 in the lower halves.
type Block = [u8; 18];

/// `Table::times` takes this many rows and columns at a time: the weights fit a core's nearest memory, and a sum for
/// each row its registers.
const ROWS: usize = 12;
const PART: usize = 384;

/// Some of a table's weights, unpacked.
#[repr(align(32))]
struct Weights([[f32; PART]; ROWS]);

impl<const COLUMNS: usize> Table<COLUMNS> {
    fn blocks(&self) -> &[Block] {
        self.file[self.at.clone()].as_chunks().0
    }

    fn row(&self, row: usize) -> [f32; COLUMNS] {
        let mut out = [0.0; COLUMNS];
        let blocks = &self.blocks()[row * COLUMNS / 32..];
        for (out, block) in out.as_chunks_mut().0.iter_mut().zip(blocks) {
            unpack(block, out);
        }
        out
    }

    /// Adds the table times each row of `x` to the rows of `out`.
    fn times<const OUT: usize>(&self, x: &[[f32; COLUMNS]], out: &mut [[f32; OUT]]) {
        #[cfg(target_arch = "x86_64")]
        if avx2::here() {
            // SAFETY: the processor has what it needs.
            return unsafe { avx2::times(self, x, out) };
        }
        self.times_by(x, out, unpack, |weights, x| {
            weights.0.each_ref().map(|w| dot(w, x))
        });
    }

    /// The same, given how to unpack a block and how to multiply each row of some weights by a part of a row of `x`.
    #[inline(always)]
    fn times_by<const OUT: usize>(
        &self,
        x: &[[f32; COLUMNS]],
        out: &mut [[f32; OUT]],
        unpack: impl Fn(&Block, &mut [f32; 32]),
        products: impl Fn(&Weights, &[f32; PART]) -> [f32; ROWS],
    ) {
        let blocks = self.blocks();
        let mut weights = Weights([[0.0; PART]; ROWS]);
        for part in 0..COLUMNS / PART {
            for some in 0..OUT / ROWS {
                for (k, weights) in weights.0.iter_mut().enumerate() {
                    let first = (some * ROWS + k) * COLUMNS + part * PART;
                    let blocks = &blocks[first / 32..];
                    for (weights, block) in weights.as_chunks_mut().0.iter_mut().zip(blocks) {
                        unpack(block, weights);
                    }
                }
                for (x, out) in x.iter().zip(out.iter_mut()) {
                    let sums = products(&weights, &x.as_chunks().0[part]);
                    add(&mut out.as_chunks_mut::<ROWS>().0[some], &sums);
                }
            }
        }
    }
}

fn unpack(block: &Block, out: &mut [f32; 32]) {
    let bits = u16::from_le_bytes([block[0], block[1]]) as u32;
    let (sign, exponent, fraction) = (bits >> 15, bits >> 10 & 31, bits & 1023);
    let size = match exponent {
        0 => fraction as f32 / (1 << 24) as f32,
        _ => f32::from_bits((exponent + 112) << 23 | fraction << 13),
    };
    let scale = if sign == 1 { -size } else { size };
    for (k, out) in out.iter_mut().enumerate() {
        let weight = block[2 + k % 16] >> (k / 16 * 4) & 15;
        *out = scale * (weight as f32 - 8.0);
    }
}

/// The two loops that take nearly all the time, for processors with registers of eight numbers.
#[cfg(target_arch = "x86_64")]
mod avx2 {
    use super::{Block, PART, ROWS, Table, Weights};
    use std::arch::x86_64::*;

    pub fn here() -> bool {
        is_x86_feature_detected!("avx2")
            && is_x86_feature_detected!("fma")
            && is_x86_feature_detected!("f16c")
    }

    #[target_feature(enable = "avx2,fma,f16c")]
    pub fn times<const IN: usize, const OUT: usize>(
        table: &Table<IN>,
        x: &[[f32; IN]],
        out: &mut [[f32; OUT]],
    ) {
        table.times_by(x, out, |b, out| unpack(b, out), |w, x| products(w, x));
    }

    #[target_feature(enable = "avx2,fma,f16c")]
    fn unpack(block: &Block, out: &mut [f32; 32]) {
        let scale = _mm_set1_epi16(i16::from_le_bytes([block[0], block[1]]));
        let scale = _mm256_cvtph_ps(scale);
        for (n, out) in out.as_chunks_mut::<8>().0.iter_mut().enumerate() {
            let bytes = &block[2 + n % 2 * 8..][..8];
            // SAFETY: it loads these 8 bytes.
            let bytes = _mm256_cvtepu8_epi32(unsafe { _mm_loadl_epi64(bytes.as_ptr().cast()) });
            let weights = match n {
                0 | 1 => _mm256_and_si256(bytes, _mm256_set1_epi32(15)),
                _ => _mm256_srli_epi32::<4>(bytes),
            };
            let weights = _mm256_cvtepi32_ps(_mm256_sub_epi32(weights, _mm256_set1_epi32(8)));
            // SAFETY: `out` has room for the 8 numbers.
            unsafe { _mm256_storeu_ps(out.as_mut_ptr(), _mm256_mul_ps(weights, scale)) };
        }
    }

    #[target_feature(enable = "avx2,fma,f16c")]
    fn products(weights: &Weights, x: &[f32; PART]) -> [f32; ROWS] {
        let mut sums = [_mm256_setzero_ps(); ROWS];
        for k in (0..PART).step_by(8) {
            // SAFETY: the 8 numbers from k on are among the row's PART.
            let load = |row: &[f32; PART]| unsafe { _mm256_loadu_ps(row.as_ptr().add(k)) };
            let x = load(x);
            for (sum, weights) in sums.iter_mut().zip(&weights.0) {
                *sum = _mm256_fmadd_ps(load(weights), x, *sum);
            }
        }
        sums.map(|sum| {
            let mut parts = [0.0; 8];
            // SAFETY: it has room for the 8 numbers.
            unsafe { _mm256_storeu_ps(parts.as_mut_ptr(), sum) };
            parts.iter().sum()
        })
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sums = [0.0; 8];
    for (a, b) in a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0) {
        for ((s, a), b) in sums.iter_mut().zip(a).zip(b) {
            *s += a * b;
        }
    }
    sums.iter().sum()
}

fn add(x: &mut [f32], y: &[f32]) {
    x.iter_mut().zip(y).for_each(|(x, y)| *x += y);
}

/// The layers' curve, x times the normal distribution's share below x (GELU), from -8 to 8 in steps of 1/256.
fn curve() -> Vec<f32> {
    let density = |x: f64| (-x * x / 2.0).exp() / (2.0 * std::f64::consts::PI).sqrt();
    let mut below = 0.0;
    let point = |k: i32| {
        let x = k as f64 / 256.0;
        let value = (x * below) as f32;
        below += (density(x) + density(x + 1.0 / 256.0)) / 512.0;
        value
    };
    (-8 * 256..=8 * 256 + 1).map(point).collect()
}

/// Puts each number on the curve, on the straight line between two of its points; past 8 it is the number itself.
fn bend<const N: usize>(x: &mut [[f32; N]], curve: &[f32]) {
    for x in x.as_flattened_mut().iter_mut().filter(|x| **x < 8.0) {
        let at = (*x + 8.0).max(0.0) * 256.0;
        let (low, high) = (curve[at as usize], curve[at as usize + 1]);
        *x = low + at.fract() * (high - low);
    }
}

fn wrong(what: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.into())
}

/// A [GGUF](https://github.com/ggml-org/ggml/blob/master/docs/gguf.md) file.
struct File<'a> {
    bytes: &'a Arc<Vec<u8>>,
    /// The lists of texts among its values, by name.
    lists: HashMap<String, Vec<String>>,
    /// Each tensor's count of numbers, its type, and where its bytes start, counted from `data`.
    tensors: HashMap<String, [usize; 3]>,
    data: usize,
}

impl<'a> File<'a> {
    fn open(bytes: &'a Arc<Vec<u8>>) -> Option<Self> {
        let mut rest = Bytes(bytes.strip_prefix(b"GGUF")?);
        let (_version, tensors, values) = (rest.number(4)?, rest.number(8)?, rest.number(8)?);
        let value = |_| Some((rest.text()?, rest.value()?));
        let lists = (0..values).map(value).collect::<Option<_>>()?;
        let tensor = |_| {
            let (name, sizes) = (rest.text()?, rest.number(4)?);
            let count = (0..sizes).try_fold(1usize, |all, _| all.checked_mul(rest.number(8)?))?;
            Some((name, [count, rest.number(4)?, rest.number(8)?]))
        };
        let tensors = (0..tensors).map(tensor).collect::<Option<_>>()?;
        let data = (bytes.len() - rest.0.len()).next_multiple_of(32);
        Some(File {
            bytes,
            lists,
            tensors,
            data,
        })
    }

    /// Where the `size` bytes of a tensor are, which holds `count` numbers of the type `kind`.
    fn find(&self, name: &str, count: usize, kind: usize, size: usize) -> io::Result<Range<usize>> {
        let found = self.tensors.get(name).filter(|t| t[..2] == [count, kind]);
        let from = found.and_then(|t| self.data.checked_add(t[2]));
        let at = from.and_then(|from| Some(from..from.checked_add(size)?));
        at.filter(|at| self.bytes.get(at.clone()).is_some())
            .ok_or_else(|| wrong(format!("no {name} as tools/convert.py writes it")))
    }

    fn numbers(&self, name: &str, count: usize) -> io::Result<Vec<f32>> {
        let bytes = &self.bytes[self.find(name, count, 0, count * 4)?];
        let numbers = bytes.as_chunks().0.iter();
        Ok(numbers.map(|&b| f32::from_le_bytes(b)).collect())
    }

    fn table<const COLUMNS: usize>(&self, name: &str, rows: usize) -> io::Result<Table<COLUMNS>> {
        let count = rows * COLUMNS;
        let at = self.find(name, count, 2, count / 32 * size_of::<Block>())?;
        Ok(Table {
            file: self.bytes.clone(),
            at,
        })
    }

    fn linear<const IN: usize, const OUT: usize>(&self, name: &str) -> io::Result<Linear<IN, OUT>> {
        Ok(Linear {
            table: self.table(&format!("{name}.weight"), OUT)?,
            bias: self.numbers(&format!("{name}.bias"), OUT)?,
        })
    }

    fn norm(&self, name: &str) -> io::Result<Norm> {
        Ok(Norm {
            scale: self.numbers(&format!("{name}.weight"), WIDTH)?,
            bias: self.numbers(&format!("{name}.bias"), WIDTH)?,
        })
    }

    fn layer(&self, n: usize) -> io::Result<Layer> {
        Ok(Layer {
            query: self.linear(&format!("blk.{n}.attn_q"))?,
            key: self.linear(&format!("blk.{n}.attn_k"))?,
            value: self.linear(&format!("blk.{n}.attn_v"))?,
            output: self.linear(&format!("blk.{n}.attn_output"))?,
            output_norm: self.norm(&format!("blk.{n}.attn_output_norm"))?,
            up: self.linear(&format!("blk.{n}.ffn_up"))?,
            down: self.linear(&format!("blk.{n}.ffn_down"))?,
            down_norm: self.norm(&format!("blk.{n}.layer_output_norm"))?,
        })
    }
}

/// What is left of a GGUF file's header.
struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    fn number(&mut self, bytes: usize) -> Option<usize> {
        let bytes = self.take(bytes)?.iter().rev();
        Some(bytes.fold(0, |n, &b| n << 8 | b as usize))
    }

    fn text(&mut self) -> Option<String> {
        let length = self.number(8)?;
        String::from_utf8(self.take(length)?.to_vec()).ok()
    }

    /// Steps over a value, and gives its texts where it is a list of them.
    fn value(&mut self) -> Option<Vec<String>> {
        let size = |kind| match kind {
            0 | 1 | 7 => 1,
            2 | 3 => 2,
            4..=6 => 4,
            _ => 8,
        };
        match self.number(4)? {
            8 => self.text().map(|_| Vec::new()),
            9 => match (self.number(4)?, self.number(8)?) {
                (8, count) => (0..count).map(|_| self.text()).collect(),
                (kind, count) => self
                    .take(count.checked_mul(size(kind))?)
                    .map(|_| Vec::new()),
            },
            kind => self.take(size(kind)).map(|_| Vec::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_curve_to_its_end() {
        let curve = curve();
        let mut x = [[-9.0, -1.0, 0.0, 1.0, 8f32.next_down(), 9.0]];
        bend(&mut x, &curve);
        let want = [0.0, -0.158_655_25, 0.0, 0.841_344_7, 8.0, 9.0];
        for (x, want) in x[0].iter().zip(want) {
            assert!((x - want).abs() < 1e-5, "{x} {want}");
        }
    }

    #[test]
    fn cuts_words_as_gpt2_does() {
        for (text, cut) in [
            (
                "I'll read 40 of them.",
                &["I", "'ll", " read", " 40", " of", " them", "."][..],
            ),
            (" a  b\n", &[" a", " ", " b", "\n"]),
            ("x=\"café\"\t", &["x", "=\"", "café", "\"", "\t"]),
        ] {
            assert_eq!(words(text), cut);
        }
        assert_eq!(
            [b'a', b' ', b'\n', 0xad].map(letter),
            ['a', 'Ġ', 'Ċ', '\u{143}']
        );
    }

    /// The loops for each kind of processor, against sums taken one by one.
    #[test]
    fn multiplies_a_table() {
        let mut state = 1u32;
        let mut byte = || {
            state = state.wrapping_mul(1_103_515_245).wrapping_add(12345);
            (state >> 16) as u8
        };
        // Scales from 1/32 to 1, of either sign.
        let mut block = || {
            std::array::from_fn(|k| {
                if k == 1 {
                    0x28 + byte() % 20 + byte() / 128 * 128
                } else {
                    byte()
                }
            })
        };
        let file: Vec<Block> = (0..WIDTH * ROWS / 32).map(|_| block()).collect();
        let file = Arc::new(file.concat());
        let table = Table::<WIDTH> {
            at: 0..file.len(),
            file,
        };
        let x = [0.5f32, -2.0].map(|v| std::array::from_fn(|k| v + (k % 7) as f32));
        let want =
            x.map(|x: Row| -> [f32; ROWS] { std::array::from_fn(|r| dot(&table.row(r), &x)) });
        let near = |got: [[f32; ROWS]; 2]| {
            let pairs = got.as_flattened().iter().zip(want.as_flattened());
            pairs.for_each(|(got, want)| assert!((got - want).abs() < 0.01, "{got} {want}"));
        };
        let mut out = [[0.0; ROWS]; 2];
        table.times(&x, &mut out);
        near(out);
        out = [[0.0; ROWS]; 2];
        table.times_by(&x, &mut out, unpack, |weights, x| {
            weights.0.each_ref().map(|w| dot(w, x))
        });
        near(out);
    }
}
