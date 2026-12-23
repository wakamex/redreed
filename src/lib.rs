//! How "read" is said in a sentence: red (past tense, past participle) or reed (present, base form, noun),
//! from English grammar alone. Five questions, in order:
//!
//! 1. Is it part of a compound? "read-only" is reed, "well-read" is red.
//! 2. Does a closed-class word govern it? "to read", "did it read", "let it read" are reed; "has read", "was
//!    read" are red.
//! 3. Is it a noun? "a quick read of it", "the read position" are reed.
//! 4. Is it joined to another verb? "wrote and read" is red, "open it and read it" is reed.
//! 5. Otherwise it is a verb with a subject. One person or thing makes it past, since the present would be
//!    "reads"; after I, you, we, they or a plural, the tense of its clause decides, and where that is open after
//!    they or a plural, the sentence before does.
//!
//! Only closed word classes are listed (pronouns, determiners, auxiliaries, prepositions, conjunctions, common
//! adverbs, irregular verbs). [`respell`] writes "read" as "red" or "reed" for a speech model. [`Model`] does the
//! same with a small language model beside the rules, which it takes from a file, and respells other words that are
//! said in two ways too: "close" as "cloze" or "clohss".

mod ffi;
mod model;
mod words;

pub use model::Model;

use std::{cell::LazyCell, collections::HashMap, ops::Range, sync::LazyLock};
use words::{HOMOGRAPHS, Homograph};

/// How a "read" is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// Past tense or past participle: "I read it yesterday", "it was read".
    Red,
    /// Present tense, base form or noun: "I read every day", "to read", "a good read", "read-only".
    Reed,
}
use Sense::{Red, Reed};

/// A word, number or punctuation mark, with its place in the text in bytes. Curly apostrophes are straight.
#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// The text's tokens: words and numbers (letters and digits, joined by an apostrophe, hyphen, dot, slash or
/// underscore as in "4-head" or "lib.rs", or by a comma between digits) and every other character but spaces on its own.
pub fn tokens(text: &str) -> Vec<Token> {
    let token = |at: Range<usize>| Token {
        text: text[at.clone()].replace('’', "'"),
        start: at.start,
        end: at.end,
    };
    spans(text).map(token).collect()
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where each of the text's tokens is, in bytes.
fn spans(text: &str) -> impl Iterator<Item = Range<usize>> {
    let digit = |c: char| c.is_ascii_digit();
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = at + text[at..].find(|c: char| !c.is_whitespace())?;
        let first = text[start..].chars().next()?;
        at = start + first.len_utf8();
        let mut joined = in_word(first);
        while joined {
            at = text[at..]
                .find(|c| !in_word(c))
                .map_or(text.len(), |n| at + n);
            let mut rest = text[at..].chars();
            let (joint, next) = (rest.next().unwrap_or(' '), rest.next().unwrap_or(' '));
            joined = matches!(joint, '\'' | '’' | '-' | '.' | '/') && in_word(next)
                || joint == ',' && digit(next) && text[..at].ends_with(digit);
            if joined {
                at += joint.len_utf8();
            }
        }
        Some(start..at)
    })
}

/// The sentences of `text`, each up to a full stop, exclamation mark or question mark that is a token of its own.
fn sentences(text: &str) -> impl Iterator<Item = Range<usize>> {
    let inside = |k: usize| text[..k].ends_with(in_word) && text[k + 1..].starts_with(in_word); // lib.rs
    let stop = move |&(k, b): &(usize, u8)| matches!(b, b'!' | b'?') || b == b'.' && !inside(k);
    let stops = text.bytes().enumerate().filter(stop).map(|(k, _)| k + 1);
    let mut from = 0;
    stops
        .chain([text.len()])
        .map(move |to| std::mem::replace(&mut from, to)..to)
}

/// Defines each list of words as a class of its own bit, so that all the classes of a word are one number.
macro_rules! classes {
    ($($(#[$doc:meta])* $name:ident = $words:literal;)*) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        enum Bit { $($name),* }
        $($(#[$doc])* const $name: u64 = 1 << Bit::$name as u64;)*
        const LISTS: &[(u64, &str)] = &[$(($name, $words)),*];
    };
}

classes! {
    HAVE = "have has had having haven't hasn't hadn't";
    BE = "am is are was were be been being get gets got gotten getting isn't aren't wasn't weren't";
    /// What a base form follows: modals, do, to, let's and please.
    BASE_BEFORE = "to will would shall should can could may might must do does did don't doesn't didn't \
    won't wouldn't can't cannot couldn't shouldn't mustn't let's please";
    CAUSATIVE = "let lets letting make makes made making help helps helped helping";
    /// The same, or a participle: I saw it read the file; I saw it read from the file, or read and answered.
    WITNESS = "have has had having watch watched see saw seen hear heard";
    /// Verbs whose clause takes the base form: suggested that Merton read it.
    MANDATIVE = "suggest suggests suggested recommend recommends recommended insist insists insisted \
    demand demands demanded propose proposes proposed";
    /// What opens a noun phrase, with a possessive ('s) and a number.
    DET = "a an the this these those my your his her its our their every each another no some any one \
    two three four five six seven eight nine ten both few many several most";
    /// Those of them that count, and so can be the subject: both read it, each read a page.
    QUANTITY = "these those both few many several most all some two three four five six seven eight nine ten eleven twelve";
    /// What stands between a determiner and the noun and is no thing that reads: the best early read, a single read.
    ATTRIBUTE = "first second third last next best better early earlier later only more same own single daily nightly \
    hourly weekly monthly yearly";
    PRONOUN = "i you we they";
    ONE = "he she it everyone someone anyone nobody everything something anything nothing";
    OBJECT = "me us him her them it you";
    RELATIVE = "who which that what";
    QUESTION = "what which who whose how why when where";
    SUBORDINATE = "if until unless while when whenever before after as because since so though although \
    how why where whether once than";
    /// Conditions and habits, which put I, you, we, they or a plural in the present.
    UNREAL = "before if until unless while when whenever once as how way";
    PREPOSITION = "of on at in for with over under to before after during between against without within \
    from by off into out onto via across through as like per than about beside among past beyond";
    /// Prepositions and particles that follow the verb or participle, not the noun: read from, read by, read back.
    VERB_NEXT = "from by off into out onto via past as like back aloud alone up through straight well better";
    ADVERB = "also just only even still always often never ever not now then again already almost first \
    last once really actually simply all both each later earlier soon somehow sometimes usually generally rarely \
    seldom well best better more much too very yet quite longer therefore thus hence instead";
    CONJUNCTION = "and or but and/or";
    PRESENT = "am is are do does don't doesn't isn't aren't has have can can't will won't may";
    FINITE = "is are was were has have had does do did will would can could should must may might isn't \
    aren't wasn't weren't doesn't don't didn't won't can't couldn't wouldn't";
    PAST_TIME = "yesterday ago previously earlier originally";
    PRESENT_TIME = "currently usually always often sometimes rarely seldom whenever nowadays longer";
    /// After "last" or "every", these make a time, not a thing: last week, every day.
    PERIOD = "time day night week month year hour minute second morning evening session round run turn";
    MONTH = "january february march april may june july august september october november december jan feb mar \
    apr jun jul aug sep sept oct nov dec monday tuesday wednesday thursday friday saturday sunday";
    PLURAL = "people men women children folks rest others menus gpus cpus apis";
    /// Verbs whose past is spelled as the base, so that they say nothing of the tense.
    UNCHANGED = "put set cut let hit shut quit split cost reset output input read";
    /// Prefixes that leave "read" a verb (re-read) or make an adjective of its participle (well-read).
    VERB_PREFIX = "re pre proof sight speed double cross under over mis lip";
    PARTICIPLE_PREFIX = "well much little best most least un just already newly never hand human machine";
    /// What can be read besides a noun phrase: read that he left, read everything.
    CONTENT = "that how why whether where all zero everything nothing something anything";
    /// Pasts that are verbs whatever comes before them.
    PAST_AUXILIARY = "was were had wasn't weren't hadn't did didn't";
    /// What a clause can describe besides an ordinary noun: all we read.
    DESCRIBED = "one all everything anything nothing";
    /// Prepositions that hang one noun on another: the notes on the page, two of them.
    OF = "of in on from for with at";
    /// Determiners of one thing: a cache read, another read.
    SINGLE = "a an one this each every another";
    /// Auxiliaries of one person or thing.
    SINGULAR = "is was has does isn't wasn't doesn't";
    /// After I'd, these make it "I had": I'd already read it.
    ALREADY = "already just only previously";
    /// Adverbs that go with the participle: two already read files, the most read book.
    DEGREE = "already just never most least";
    /// What stands before a participle that has no object: seen but not read, once read.
    UNDONE = "not never already just yet once";
    /// What can follow "read" and is no object: read so far, read again, read aloud.
    TRAILING = "straight again later earlier so far aloud back";
    /// After these 's is "is"; after others it is a possessive.
    WITH_IS = "it that what where there he she who here how";
    /// Words in -ed that are not past.
    NOT_PAST = "speed embed exceed proceed succeed indeed";
    COMMA = ",";
    ENDS = ". ; : ! ? ( ) [ ] | \" “ ” – — - * • /";
    QUOTE = "\" “ ” '";
    // Classes told from the form of a word or from the irregular verbs, in Word::new; PAST has these besides.
    PAST = "was were had wasn't weren't hadn't didn't";
    BASE = "";
    THIRD = "";
    OPEN = "";
    NUMBER = "";
    CAPITAL = "";
    SHOUTED = "";
}

/// The closed classes. An ordinary word is in none of them and no adverb: OPEN.
#[rustfmt::skip]
const CLOSED: u64 = HAVE | BE | BASE_BEFORE | DET | PRONOUN | ONE | OBJECT | RELATIVE | SUBORDINATE | PREPOSITION
    | CONJUNCTION | FINITE;

/// Irregular verbs whose past is spelled apart from the base: base, past, participle.
const IRREGULAR: &str = "awake awoke awoken,become became become,begin began begun,bend bent bent,\
    blow blew blown,break broke broken,bring brought brought,build built built,buy bought bought,\
    catch caught caught,choose chose chosen,cling clung clung,come came come,creep crept crept,deal dealt dealt,dig dug dug,\
    do did done,draw drew drawn,drink drank drunk,drive drove driven,eat ate eaten,fall fell fallen,\
    feed fed fed,feel felt felt,fight fought fought,find found found,flee fled fled,fly flew flown,\
    forbid forbade forbidden,foresee foresaw foreseen,forget forgot forgotten,forgive forgave forgiven,freeze froze frozen,get got gotten,give gave given,\
    go went gone,grow grew grown,hang hung hung,hear heard heard,hide hid hidden,hold held held,\
    keep kept kept,kneel knelt knelt,know knew known,lay laid laid,lead led led,leave left left,lend lent lent,lose lost lost,\
    make made made,mean meant meant,overwrite overwrote overwritten,meet met met,pay paid paid,rebuild rebuilt rebuilt,redo redid redone,rewrite rewrote rewritten,ride rode ridden,\
    rise rose risen,run ran run,say said said,see saw seen,seek sought sought,sell sold sold,send sent sent,\
    shake shook shaken,shine shone shone,shoot shot shot,show showed shown,shrink shrank shrunk,sing sang sung,sink sank sunk,sit sat sat,\
    sleep slept slept,speak spoke spoken,spend spent spent,stand stood stood,spin spun spun,steal stole stolen,\
    stick stuck stuck,strike struck struck,swear swore sworn,sweep swept swept,swim swam swum,take took taken,\
    teach taught taught,tear tore torn,tell told told,think thought thought,throw threw thrown,\
    undergo underwent undergone,understand understood understood,undertake undertook undertaken,uphold upheld upheld,wake woke woken,wear wore worn,weave wove woven,weep wept wept,win won won,withdraw withdrew withdrawn,withhold withheld withheld,write wrote written";

/// The classes of every listed word.
static WORDS: LazyLock<HashMap<&str, u64>> = LazyLock::new(|| {
    let mut words = HashMap::new();
    for (class, list) in LISTS {
        for word in list.split_ascii_whitespace() {
            *words.entry(word).or_default() |= class;
        }
    }
    for verb in IRREGULAR.split(',') {
        for (form, class) in verb.split_ascii_whitespace().zip([BASE, PAST, PAST]) {
            let classes: &mut u64 = words.entry(form).or_default();
            if *classes & (BASE | PAST) == 0 {
                *classes |= class; // (run is the base, not the participle)
            }
        }
    }
    words
});

/// The classes `w` is listed in.
fn listed(w: &str) -> u64 {
    WORDS.get(w).copied().unwrap_or(0)
}

/// A word as the auxiliary its contraction holds: I'll as will, we've as have, it's as is.
fn expand(w: &str) -> &str {
    match w.rsplit_once('\'') {
        Some((_, "ll")) => "will",
        Some((_, "ve")) => "have",
        Some((_, "re" | "m")) => "are",
        Some((stem, "s")) if listed(stem) & WITH_IS != 0 => "is",
        Some((stem, "d")) if listed(stem) & (PRONOUN | ONE) != 0 => "would",
        _ => w,
    }
}

/// A word of the sentence: as written but in lower case, the same with a contraction expanded, and its classes.
#[derive(Clone, Copy, Default)]
struct Word<'a> {
    written: &'a str,
    text: &'a str,
    classes: u64,
}

impl<'a> Word<'a> {
    fn new(raw: &str, written: &'a str) -> Self {
        let w = expand(written);
        let known = listed(w);
        let ends = |e: &[&str]| e.iter().any(|e| w.ends_with(e));
        let base = |w: &str| listed(w) & BASE != 0;
        let adverb = w.ends_with("ly") && w.len() > 4;
        let open =
            w.starts_with(char::is_alphanumeric) && !adverb && known & (ADVERB | CLOSED) == 0;
        let past = w.ends_with("ed") && w.len() > 4 && known & NOT_PAST == 0;
        let plural = w.ends_with('s') && w.len() > 2 && !ends(&["ss", "us", "is", "'s"]);
        // Gives, takes: a verb in the present, where its spelling is sure.
        let third = w
            .strip_suffix('s')
            .is_some_and(|b| base(b) || b.strip_suffix('e').is_some_and(base));
        // 40, 2,000, 1.5, 24h, 3rd; not a name that starts with a digit, such as 4f2a9c.
        let number = w.starts_with(|c: char| c.is_ascii_digit())
            && w.chars().filter(|c| c.is_alphabetic()).count() < 3;
        let told = [
            (ADVERB, adverb),
            (OPEN, open),
            (PAST, past),
            (PLURAL, open && plural),
            (THIRD, third),
            (NUMBER, number),
            (DET, ends(&["'s", "s'"])),
            (CAPITAL, raw.starts_with(char::is_uppercase)),
            (SHOUTED, raw == "READ"),
        ];
        let told = told.iter().map(|&(class, is)| if is { class } else { 0 });
        Word {
            written,
            text: w,
            classes: told.fold(known, |all, class| all | class),
        }
    }

    /// Whether it is in any of `classes`.
    fn is(self, classes: u64) -> bool {
        self.classes & classes != 0
    }
}

impl PartialEq<&str> for Word<'_> {
    fn eq(&self, w: &&str) -> bool {
        self.text == *w
    }
}

struct Sentence<'a> {
    words: Vec<Word<'a>>,
    /// The sentence before it, as written and in lower case; empty where there is none.
    before: (&'a str, &'a str),
}

impl<'a> Sentence<'a> {
    /// Of words as written and in lower case.
    fn new(words: impl Iterator<Item = (&'a str, &'a str)>, before: (&'a str, &'a str)) -> Self {
        let words = words.map(|(raw, low)| Word::new(raw, low)).collect();
        Sentence { words, before }
    }

    /// The word at `k`, or none outside the sentence.
    fn w(&self, k: usize) -> Word<'a> {
        self.words.get(k).copied().unwrap_or_default()
    }

    /// The word `n` places before `k`, or none.
    fn left(&self, k: usize, n: usize) -> Word<'a> {
        k.checked_sub(n).map(|j| self.w(j)).unwrap_or_default()
    }

    /// Whether the word at `k` is in any of `classes`.
    fn is(&self, k: usize, classes: u64) -> bool {
        self.w(k).is(classes)
    }

    /// Whether a clause starts at `k`.
    fn starts(&self, k: usize) -> bool {
        let before = self.left(k, 1);
        before == "" || before.is(ENDS | COMMA)
    }

    /// Whether the sentence breaks off at `k`: a colon, a bracket, a table's bar, but not a quotation mark.
    fn stops(&self, k: usize) -> bool {
        self.is(k, ENDS) && !self.is(k, QUOTE)
    }

    /// The first word of the part `k` is in, and the end of it, where `cut` tells what parts them.
    fn from(&self, k: usize, cut: impl Fn(usize) -> bool) -> usize {
        (0..k).rev().find(|&j| cut(j)).map_or(0, |j| j + 1)
    }

    fn to(&self, k: usize, cut: impl Fn(usize) -> bool) -> usize {
        let all = self.words.len();
        (k + 1..all).find(|&j| cut(j)).unwrap_or(all)
    }

    /// Whether `k` parts two clauses.
    fn edge(&self, k: usize) -> bool {
        self.is(k, ENDS | COMMA | CONJUNCTION | SUBORDINATE | RELATIVE)
    }

    /// A capital that is not just the start of a sentence.
    fn name(&self, k: usize) -> bool {
        self.is(k, CAPITAL) && k > 0 && !self.is(k - 1, ENDS)
    }

    fn adverb(&self, k: usize) -> bool {
        self.is(k, ADVERB) || self.w(k) == "no" && self.w(k + 1) == "longer"
    }

    /// A count of things: both, 40; but not the number of one, as in "page 40".
    fn quantity(&self, k: usize) -> bool {
        self.is(k, QUANTITY) || self.is(k, NUMBER) && !(k > 0 && self.is(k - 1, OPEN))
    }

    /// Whether what starts at `k` can be what is read: the file, it, what he said, 40 lines, "yes".
    fn object(&self, k: usize) -> bool {
        let (w, next) = (self.w(k), self.w(k + 1));
        let verb = if self.adverb(k + 1) { k + 2 } else { k + 1 };
        let relative =
            self.is(verb, FINITE | THIRD) || self.is(verb, PLURAL) && !self.is(verb + 1, FINITE); // that misses
        if matches!(w.text, "every" | "each") && next.is(NUMBER | PERIOD) || w == "that" && relative
        {
            return false; // one read every second, a read that has its problems
        }
        w.is(DET | OBJECT | CONTENT | NUMBER | QUOTE)
            || matches!(w.text, "about" | "over" | "under") && next.is(NUMBER)
            || w.is(CAPITAL) && w != "i"
            || w.text
                .contains(|c: char| c.is_ascii_digit() || "./_".contains(c))
                && w.text.len() > 1 // a name: read v2, read lib.rs
    }

    /// A past form used as a verb: after its subject, or joined to one, but not before the noun it describes.
    fn past_verb(&self, k: usize) -> bool {
        let before = self.left(k, 1);
        // Read annotated files; with a cable connected.
        if before == "read"
            || k > 0 && matches!(self.left(self.phrase(k - 1), 1).text, "with" | "without")
        {
            return false;
        }
        let subject = before.is(PRONOUN | ONE | RELATIVE | CONJUNCTION)
            || k > 0
                && (self.is(k - 1, OPEN) && !before.is(PAST) && !self.quantity(k - 1)
                    || self.adverb(k - 1));
        self.is(k, PAST) && (subject || self.is(k, PAST_AUXILIARY))
    }

    /// The first word of the noun phrase that ends at `k`: its determiner, or its first ordinary word.
    fn phrase(&self, k: usize) -> usize {
        let mut q = k;
        while q > 0
            && !self.is(q, DET | PRONOUN)
            && (self.is(q - 1, OPEN | DET) || self.adverb(q - 1))
        {
            q -= 1;
        }
        q
    }

    /// Whether it is read out loud: my father read to me, the judges read out the names.
    fn read_out(&self, i: usize) -> bool {
        let (next, then) = (self.w(i + 1), self.w(i + 2));
        next == "to" && (then.is(OBJECT) || then == "each") || next == "out" && self.object(i + 2)
    }

    /// Whether the clause has an auxiliary after `i`.
    fn verb_after(&self, i: usize) -> bool {
        (i + 1..self.to(i, |j| self.edge(j))).any(|j| self.is(j, FINITE))
    }

    /// Whether the subject at `k` opens a clause that describes a noun: the book we read, the letters the teachers read.
    fn describes(&self, k: usize) -> bool {
        let start = self.phrase(k);
        let near = |q: usize| {
            self.is(q, RELATIVE | SUBORDINATE) && !(self.w(q) == "that" && self.starts(q))
        };
        let noun = |q: usize| self.is(q, OPEN) && !self.is(q, BASE) || self.is(q, DESCRIBED);
        (self.is(k, PRONOUN) || self.is(start, DET)) && start > 0 && noun(start - 1)
            || start > 0 && near(start - 1)
    }

    fn sense(&self, i: usize) -> Sense {
        self.compound(i)
            .or_else(|| self.governed(i))
            .or_else(|| self.noun(i))
            .or_else(|| self.joined(i))
            .unwrap_or_else(|| self.finite(i))
    }

    /// 1. A compound: read-only, cache-read, well-read; and the word itself, quoted or in a title.
    fn compound(&self, i: usize) -> Option<Sense> {
        let w = self.w(i);
        if w != "read" {
            let joined = |by: &str| {
                let prefix = w.text.strip_suffix("read")?.strip_suffix(by)?;
                Some(Word::new(prefix, prefix))
            };
            return match (joined("-"), joined("/")) {
                (Some(p), _) if p.is(VERB_PREFIX) => None,
                (Some(p), _) if p.is(PARTICIPLE_PREFIX | PAST) || p.text.ends_with("ly") => {
                    Some(Red)
                }
                (_, Some(p)) if p.is(PAST) => Some(Red),
                _ => Some(Reed),
            };
        }
        let quoted = self.left(i, 1).is(QUOTE) && self.is(i + 1, QUOTE);
        let title = self.is(i, CAPITAL) && !self.starts(i) || self.is(i, SHOUTED);
        (quoted || title).then_some(Reed)
    }

    /// The nearest word before `k` that is not an adverb.
    fn before(&self, k: usize) -> Option<usize> {
        (0..k).rev().find(|&j| !self.adverb(j))
    }

    /// 2. A closed-class word that sets its form.
    fn governed(&self, i: usize) -> Option<Sense> {
        let k = self.before(i)?;
        let p = self.w(k);
        // I'd already read, what I'd read: had, not would.
        let had = p.written.ends_with("'d")
            && (self.left(i, 1).is(ALREADY)
                || matches!(self.left(k, 1).text, "what" | "that" | "which")
                || k > 0 && self.is(k - 1, OPEN) && p.written != "you'd");
        if p.is(BASE_BEFORE) && !had || matches!(p.text, "rather" | "why") {
            return Some(Reed);
        }
        if p == "had" && matches!(self.w(k + 1).text, "better" | "best") {
            return Some(Reed); // you had better read it
        }
        if p.is(HAVE | BE) || had {
            return Some(if self.w(i + 1) == "access" { Reed } else { Red });
        }
        // Its subject between the auxiliary and it: did the agent read it, have you read it, let it read.
        let pronoun = p.is(PRONOUN | ONE);
        // It marks the chat read; a chat marked read.
        let marked = |q: usize| {
            matches!(self.w(q).text, "mark" | "marks" | "marked" | "marking")
                && !self.is(k, DET)
                && !self.is(i + 1, OPEN)
        };
        if marked(k) {
            return Some(Red);
        }
        for q in (k.saturating_sub(9)..k).rev() {
            let (w, before) = (self.w(q), self.left(q, 1));
            let noun = self.is(q + 1, DET | CAPITAL | PLURAL)
                || self.w(q + 1).text.starts_with("any")
                || pronoun;
            // Did the agent read it; which files did the agent read?
            let front = self.starts(q)
                || before.is(QUESTION)
                || matches!(before.text, "and" | "but" | "so");
            let asks = front || self.is(self.from(q, |j| self.stops(j)), QUESTION);
            if w.is(BASE_BEFORE) && w != "to" && (noun && asks || pronoun && q + 1 == k) {
                return Some(Reed);
            }
            // Have you read it; has the agent read it? But: have the agent read it.
            let mark = self.words.last().is_some_and(|w| *w == "?");
            let question = noun && (front && w != "have" || asks && mark);
            if w.is(HAVE) && (q + 1 == k && pronoun && (front || p != "it") || question) {
                return Some(Red);
            }
            let object = !self.adverb(q + 1) && !self.is(q + 1, PAST | PREPOSITION);
            let subject = p.is(OPEN | OBJECT) || p.is(ONE) && !matches!(p.text, "he" | "she");
            if marked(q) {
                return Some(Red);
            }
            // He suggested Merton read it, but: the reply suggests the class read it.
            let person = q > 0 && self.is(q - 1, CAPITAL) || before.is(PRONOUN | ONE);
            let asked = w.is(MANDATIVE) && (person || !w.text.starts_with("suggest"));
            let sees = w.is(WITNESS);
            if (sees || w.is(CAUSATIVE)) && q + 6 > k && object && subject || asked {
                let next = self.w(i + 1);
                let done = matches!(next.text, "from" | "by")
                    || next.is(CONJUNCTION) && self.is(i + 2, PAST);
                return Some(if sees && done { Red } else { Reed });
            }
            if w.is(ENDS | COMMA | RELATIVE | FINITE | SUBORDINATE) || self.past_verb(q) || pronoun
            {
                break;
            }
        }
        None
    }

    /// 3. A noun: a quick read of it, the read position, one more read before lunch.
    fn noun(&self, i: usize) -> Option<Sense> {
        let next = self.w(i + 1);
        if next == "of" || next == "access" {
            return Some(Reed);
        }
        let p = i.checked_sub(1)?;
        let object = self.object(i + 1);
        let bare = self.is(i + 1, OPEN) && !next.is(VERB_NEXT);
        let closed = next == "" || next.is(ENDS | COMMA);
        // The word before "read" and what describes it: the last read, the best early read, on first read.
        let q = (0..=p).rev().find(|&q| !self.is(q, ATTRIBUTE)).unwrap_or(0);
        let w = self.w(q);
        if next.is(CONJUNCTION) && self.is(i + 2, PAST) && !self.is(p, DET) {
            return None; // facts read and recorded, what a kernel read or wrote
        }
        let degree = self.is(p, DEGREE) || self.w(p).text.ends_with("ly") && !self.is(p, ATTRIBUTE);
        if degree && bare && p > 0 && self.is(p - 1, DET | NUMBER) {
            return Some(Red); // five recently read files, the most read book
        }
        if q == p
            && w.text.ends_with("'s")
            && self.is(i + 1, DET | OBJECT)
            && !self.is(i + 2, PERIOD)
        {
            return Some(Red); // Tom's read this book: he has
        }
        if self.is(q, DET) || w.is(PREPOSITION) && !matches!(w.text, "as" | "than") {
            let counts = (w.is(QUANTITY) || w == "each") && !self.left(q, 1).is(PREPOSITION);
            return (!counts || !object).then_some(Reed); // but: each read it
        }
        if w == "that" {
            // That read failed; moving that read; but: a tool that read it.
            let before = self.left(q, 1);
            let verb =
                before.is(BASE) || before.text.ends_with("ing") && !before.text.ends_with("thing");
            let points = before == ""
                || before.is(ENDS | PREPOSITION)
                || before == "what"
                || verb && !self.is(self.phrase(q - 1), DET);
            return (points && !object).then_some(Reed);
        }
        if self.is(p, PAST) && self.is(p.max(1) - 1, DET) {
            return Some(Reed); // a missed read
        }
        // If read counts drop; it gives him read access.
        if bare
            && (w.is(SUBORDINATE) && !matches!(w.text, "as" | "than")
                || matches!(w.text, "me" | "us" | "him" | "them") && self.left(q, 1) != "of")
        {
            return Some(Reed);
        }
        if self.is(p, NUMBER) && !(p > 0 && self.is(p - 1, OPEN)) {
            return self.is(i + 1, OPEN).then_some(Reed); // 0 read failures
        }
        if object
            || self.read_out(i)
            || next.is(VERB_NEXT)
            || next.text.ends_with("ly")
            || !self.is(p, OPEN)
        {
            return None;
        }
        let start = self.phrase(p);
        if self.is(p, PLURAL) && !self.is(start, SINGLE) {
            return None;
        }
        if self.is(start, DET) {
            return Some(Reed);
        }
        if self.name(p) {
            return None;
        }
        // Show read positions; Second read, for sense; $5 disk read and $9 write.
        (bare || closed || next.is(CONJUNCTION)).then_some(Reed)
    }

    /// 4. A verb it is joined to, whose form it shares: read or write, wrote it and read it; or no subject at all.
    fn joined(&self, i: usize) -> Option<Sense> {
        let next = self.w(i + 1);
        if next.is(CONJUNCTION) {
            let j = if self.adverb(i + 2) { i + 3 } else { i + 2 };
            let other = self.w(j);
            let noun = other.is(CAPITAL | PLURAL | NUMBER) || other.text.ends_with("ing");
            if other.is(BASE) || other.is(OPEN) && !other.is(PAST | UNCHANGED) && !noun {
                return Some(Reed); // read and write, read or listen
            }
            if other.is(PAST) {
                return Some(Red);
            }
        }
        let undone = self.left(i, 1).is(UNDONE) && !self.object(i + 1);
        let Some(k) = self.before(i) else {
            return Some(if undone { Red } else { self.opening(i) });
        };
        let p = self.w(k);
        let subject = !p.is(ENDS | COMMA | CONJUNCTION) && !matches!(p.text, "so" | "than" | "as");
        if subject || p.is(QUOTE) && next.is(VERB_NEXT) {
            return (k + 1..i).any(|j| self.w(j) == "not").then_some(Red); // rules not yet read
        }
        if p == "as" {
            return Some(Red); // as read from the page
        }
        if undone {
            return Some(self.parallel(k).unwrap_or(Red)); // seen but not read
        }
        if p.is(ENDS) {
            return Some(self.opening(i));
        }
        let then = if next == "only" { self.w(i + 2) } else { next };
        let first = self.w(self.from(k, |j| self.is(j, COMMA) || self.stops(j)));
        let last = !(i + 1..self.words.len()).any(|j| self.is(j, COMMA));
        let when = p.is(COMMA) && last && (first.is(UNREAL) || first == "after");
        if p == "so" && self.left(k, 1) != "and" || when && next != "by" {
            return Some(Reed); // it is done, so read the log; when it ends, read the log
        }
        if p.is(COMMA) && (then.is(PREPOSITION | VERB_NEXT) || then.text.ends_with("ly")) {
            return Some(Red); // the total, read from the meter
        }
        if p.is(COMMA) && self.is(i + 1, OPEN) && !self.is(i + 1, PLURAL) && !self.is(i + 2, OPEN) {
            return Some(Reed); // failed, read error
        }
        Some(self.parallel(k).unwrap_or(Reed))
    }

    /// "Read" with nothing before it: an instruction, unless it is a participle: Read from the page, it is 5.
    fn opening(&self, i: usize) -> Sense {
        let next = self.w(i + 1);
        let then = if next == "only" { self.w(i + 2) } else { next };
        // Read literally, it bans both; read that way, it is a joke; but: read that closely, please.
        let end = (i + 1..i + 6).find(|&j| self.is(j, COMMA)).unwrap_or(i);
        let manner = !matches!(self.w(end + 1).text, "then" | "and")
            && (self.left(end, 1) == "way"
                || end > i + 1 && (i + 1..end).all(|j| self.adverb(j) || self.w(j) == "less"));
        // Read as many as you can; but: read as a warning, it fits.
        let compares = next == "as"
            && matches!(
                self.w(i + 2).text,
                "many" | "much" | "few" | "little" | "often" | "far"
            );
        let participle = then.is(PREPOSITION) && then != "through" && !compares
            || matches!(then.text, "back" | "so" | "alone")
            || manner;
        if participle { Red } else { Reed }
    }

    /// The form of the verb that the conjunction or comma at `k` joins "read" to.
    fn parallel(&self, k: usize) -> Option<Sense> {
        let mut q = k;
        while q > 0 {
            q -= 1;
            let w = self.w(q);
            if self.stops(q) {
                break;
            }
            let to = w == "to" && self.is(q + 1, DET | NUMBER); // saved to a file
            if w.is(BASE_BEFORE) && !to || matches!(w.text, "let" | "lets") {
                return Some(Reed);
            }
            if w.is(HAVE) && self.is(q + 1, DET | OBJECT) {
                return Some(Reed); // have the agent pull and read it
            }
            if w.is(HAVE)
                || w.is(BE) && self.is(q + 1, PAST)
                || w.is(PAST) && self.starts(q) && !self.is(q + 1, OPEN)
            {
                return Some(Red);
            }
            if self.past_verb(q) {
                // A verb inside "that it ran" or "what each search tried" is not the one joined.
                let edge = |&j: &usize| self.is(j, RELATIVE | SUBORDINATE | ENDS | COMMA);
                match (q.saturating_sub(4)..q).rev().find(edge) {
                    Some(j)
                        if !self.is(j, ENDS | COMMA)
                            && (!self.starts(j) || self.left(j, 1).is(QUOTE)) =>
                    {
                        q = j
                    }
                    _ => return Some(Red),
                }
            }
        }
        None
    }

    /// 5. A verb with its subject.
    fn finite(&self, i: usize) -> Sense {
        let Some(k) = self.before(i) else { return Reed };
        let p = self.w(k);
        if p.is(ONE) || self.w(i + 1) == "by" {
            return Red;
        }
        // Its subject, which in "the checks that read it" is the noun before "that".
        let relative = p.is(RELATIVE) && k > 0;
        let adjacent = k + 1 == i && !relative;
        let mut k = if relative { k - 1 } else { k };
        let mut start = self.phrase(k);
        let many = |k: usize| self.is(k, PLURAL) || self.quantity(k);
        let (near, described) = (many(k), self.describes(k));
        // The noun before a preposition's: many of the notes on the page read well; two of them read it.
        let head = |j: usize| {
            let noun = self.is(j, OPEN) && !self.is(j, PAST) && !self.left(j, 1).is(ONE);
            noun || self.is(j, QUANTITY) || matches!(self.w(j).text, "one" | "each" | "none")
        };
        while self.is(k, OPEN | OBJECT)
            && !self.name(k)
            && (!many(k)
                || !relative && self.left(start, 1) != "of"
                || matches!(self.left(start, 2).text, "one" | "each"))
            && start > 1
            && self.is(start - 1, OF)
            && head(start - 2)
        {
            k = start - 2;
            start = self.phrase(k);
        }
        let s = self.w(k);
        // Until you read it; while it boils, I read the paper.
        let first = self.from(start, |j| self.is(j, ENDS));
        let unreal = (0..start).rev().take(2).any(|q| self.is(q, UNREAL))
            || self.is(first, UNREAL) && !self.w(first + 1).text.ends_with("ing");
        // The more you read, the more you know.
        let more = |j: usize| {
            let degree = self.w(j + 1).text;
            self.w(j) == "the" && (matches!(degree, "more" | "less") || degree.ends_with("er"))
        };
        let next = self.to(i, |j| self.is(j, COMMA)) + 1;
        let unreal =
            unreal || more(self.from(start, |j| self.edge(j))) && (more(i + 1) || more(next));
        if s.is(PRONOUN) {
            let default = if unreal || s == "they" { Reed } else { Red };
            let own = matches!(self.left(k, 1).text, "how" | "way")
                || matches!(s.text, "i" | "we") && !unreal; // that changes how I read it
            let earlier = || if s == "they" { self.earlier() } else { None };
            return self.tense(i, k, own).or_else(earlier).unwrap_or(default);
        }
        let joined = self.left(start, 1) == "and" && start > 1 && self.is(start - 2, OPEN); // Ann and Ben read it
        let many = many(k) || (k + 1..i).any(|j| matches!(self.w(j).text, "both" | "all"));
        if !many && !joined {
            return Red;
        }
        // What follows "read" and any "so far" or "again", and what follows its adverbs.
        let after = (i + 1..).find(|&j| !self.is(j, TRAILING));
        let after = after.map(|j| self.w(j)).unwrap_or_default();
        let next = (i + 1..).find(|&j| !self.adverb(j));
        let next = next.map(|j| self.w(j)).unwrap_or_default();
        let participle = after == ""
            || after.is(ENDS | COMMA) && !after.is(QUOTE)
            || matches!(next.text, "from" | "by")
            || after.is(PREPOSITION) && !matches!(after.text, "as" | "like")
            || after.is(FINITE) && !after.is(SINGULAR);
        // So files read from the cache are stale: the clause has its own verb.
        let own = self.left(start, 1).is(SUBORDINATE) && self.verb_after(i);
        let participle = participle && adjacent && !self.read_out(i);
        if (near || many) && participle && (own || !described) {
            return Red; // the pages read so far; files read later are checked
        }
        // Daggs read four scenes: a name that only looks plural.
        let default = if self.is(k, PLURAL) && self.name(k) {
            Red
        } else {
            Reed
        };
        self.tense(i, k, false)
            .or_else(|| self.earlier())
            .unwrap_or(default)
    }

    /// Past or present: from the time words of its own clause, then a verb it is joined to, then (unless `own`)
    /// the other verbs of the sentence. Its own clause's verb is "read" itself, so verbs there say nothing.
    fn tense(&self, i: usize, subject: usize, own: bool) -> Option<Sense> {
        let edge = |j: usize| self.edge(j);
        let clause = (self.from(subject, edge)..self.to(i, edge)).filter(|&j| j != i);
        let ahead = self
            .words
            .windows(3)
            .any(|w| w[0] == "from" && w[1] == "now" && w[2] == "on");
        let time = clause.map(|j| self.time(j, i)).sum::<i32>() + 3 * ahead as i32;
        if time != 0 {
            return Some(if time < 0 { Red } else { Reed });
        }
        // I read it once more and commit; I read it and found.
        for j in (i + 1..self.to(i, |j| self.is(j, ENDS))).filter(|&j| self.w(j) == "and") {
            let verb = if self.adverb(j + 1) { j + 2 } else { j + 1 };
            if self.is(verb, PAST) && (!self.is(verb + 1, OPEN) || self.is(verb + 1, NUMBER)) {
                return Some(Red);
            }
            if self.is(verb, OPEN) && self.adverb(j - 1) || self.is(verb, BASE) {
                return Some(Reed);
            }
        }
        if own {
            return None;
        }
        // The rest of the sentence, up to a colon, a bracket or the like.
        let stops = |j: usize| self.stops(j);
        let others =
            (self.from(subject, stops)..self.to(i, stops)).filter(|&j| j != i && j != subject);
        self.points(others, i)
    }

    /// Past or present from the time words and verbs at `places`.
    fn points(&self, places: impl Iterator<Item = usize>, i: usize) -> Option<Sense> {
        let sum: i32 = places.map(|j| self.time(j, i) + self.mood(j)).sum();
        (sum != 0).then_some(if sum < 0 { Red } else { Reed })
    }

    /// The same from the sentence before: the visitors sat down; they read the menu.
    fn earlier(&self) -> Option<Sense> {
        let (plain, low) = self.before;
        let words = spans(low).map(|at| (&plain[at.clone()], &low[at]));
        let before = Sentence::new(words, ("", ""));
        before.points(0..before.words.len(), usize::MAX)
    }

    /// How a time word points: negative for the past, positive for the present.
    fn time(&self, j: usize, i: usize) -> i32 {
        let (w, before, after) = (self.w(j), self.left(j, 1), self.w(j + 1));
        let year = after.is(NUMBER)
            && (after.text.starts_with("19") || after.text.starts_with("20"))
            && after.text.len() > 3;
        let date = matches!(w.text, "in" | "on" | "since") && (year || after.is(MONTH));
        // Last week; since they last read it.
        if w.is(PAST_TIME) || w == "last" && (after.is(PERIOD) || j + 1 == i) || date {
            -2
        } else if w.is(PRESENT_TIME)
            || w == "every" && after.is(PERIOD)
            || w == "now" && before != "just"
            || w == "still" && j + 1 == i
        {
            2
        } else {
            0
        }
    }

    /// How a verb points: -1 for the past, 1 for the present.
    fn mood(&self, j: usize) -> i32 {
        let (w, before) = (self.w(j), self.left(j, 1));
        let one =
            before.is(ONE | RELATIVE) || j > 0 && self.is(j - 1, OPEN) && !self.is(j - 1, PLURAL);
        if w.is(PRESENT) || w.is(THIRD) && one {
            1
        } else {
            -(self.past_verb(j) as i32)
        }
    }
}

/// How the "read" at `toks[i]` is said, in the sentence `toks` holds.
pub fn sense_at(toks: &[String], i: usize) -> Sense {
    let low: Vec<String> = toks.iter().map(|t| t.to_lowercase()).collect();
    let words = toks.iter().zip(&low).map(|(t, l)| (t.as_str(), l.as_str()));
    Sentence::new(words, ("", "")).sense(i)
}

/// Each "read" in `text`, "misread", "reread" and "proofread" too: its place in bytes and how it is said, judged from
/// its own sentence and, for "they read it" and "the visitors read it" with no other sign of the tense, from the one
/// before. In a compound ("read-only", "re-read", cache_read_tokens) the place is that of the word alone.
pub fn senses(text: &str) -> Vec<(usize, usize, Sense)> {
    let told = |f: Found| Some((f.span.start, f.span.end, f.sense?));
    find(text, false).1.into_iter().filter_map(told).collect()
}

/// A word said in two ways, found in a text.
struct Found {
    /// Its place in the text.
    span: Range<usize>,
    /// Its sentence in the text with straight apostrophes, and its place there.
    sentence: Range<usize>,
    at: Range<usize>,
    word: &'static Homograph,
    /// Which of the two it is: at first what the rules say, and none for a word they do not know.
    sense: Option<Sense>,
}

/// The text with straight apostrophes, and each "read" in it, or each word in [`HOMOGRAPHS`] for `all`.
fn find(text: &str, all: bool) -> (String, Vec<Found>) {
    // Curly apostrophes as straight ones, which are two bytes shorter; `place` is where a byte was.
    let plain = text.replace('’', "'");
    let curly = text.match_indices('’').enumerate();
    let curly: Vec<usize> = curly.map(|(n, (at, _))| at - 2 * n).collect();
    let place = |k: usize| k + 2 * curly.partition_point(|&c| c < k);
    let low = plain.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut last = 0..0;
    for Range { start, end } in sentences(&low) {
        let before = std::mem::replace(&mut last, start..end);
        let known = |at: Range<usize>| {
            let at = start + at.start..start + at.end;
            let word = HOMOGRAPHS.get(&low[at.clone()])?;
            let read = word.fits[0] == "past"; // (one the rules know)
            // Left as written before an 's, where a speech model may not know the new spelling.
            let owns = low[at.end..].starts_with("'s");
            (read || all && !owns).then_some((at, read, word))
        };
        let found: Vec<_> = runs(&low[start..end]).filter_map(known).collect();
        if found.is_empty() {
            continue;
        }
        let spans = spans(&low[start..end]).map(|at| start + at.start..start + at.end);
        let toks: Vec<Range<usize>> = spans.collect();
        let bare = toks.first().map_or(start, |t| t.start)..toks.last().map_or(end, |t| t.end);
        // The rules judge "misread" as they do "read".
        let words = toks.iter().map(|at| match &low[at.clone()] {
            "misread" | "reread" | "proofread" => at.end - 4..at.end,
            _ => at.clone(),
        });
        let words = words.map(|at| (&plain[at.clone()], &low[at]));
        let sentence =
            LazyCell::new(|| Sentence::new(words, (&plain[before.clone()], &low[before.clone()])));
        for (at, read, word) in found {
            let i = toks.partition_point(|t| t.end < at.end);
            out.push(Found {
                span: place(at.start)..place(at.end),
                at: at.start - bare.start..at.end - bare.start,
                sentence: bare.clone(),
                word,
                sense: read.then(|| sentence.sense(i)),
            });
        }
    }
    (plain, out)
}

/// Each run of letters and digits in `text`.
fn runs(text: &str) -> impl Iterator<Item = Range<usize>> {
    let other = |c: char| !c.is_alphanumeric();
    let mut at = 0;
    text.split_inclusive(other).map(move |run| {
        let start = at;
        at += run.len();
        start..start + run.trim_end_matches(other).len()
    })
}

/// Each word of `text` that is respelled: its place in bytes, and how it is written, "red" or "reed" for "read" (in a
/// compound the word alone: "read-only" is "reed" and "-only"), with a capital where it had one.
pub fn spellings(text: &str) -> Vec<(Range<usize>, String)> {
    spelled(text, find(text, false).1)
}

fn spelled(text: &str, found: Vec<Found>) -> Vec<(Range<usize>, String)> {
    let one = |f: Found| {
        let said = f.word.said[f.sense? as usize];
        let capital = text[f.span.clone()].starts_with(char::is_uppercase);
        // (not all in capitals, which a speech model may spell out: "YOOZ")
        let first = &said[..1];
        let first = if capital {
            first.to_uppercase()
        } else {
            first.into()
        };
        Some((f.span, first + &said[1..]))
    };
    found.into_iter().filter_map(one).collect()
}

/// `text` with each "read" written as it is said, "red" or "reed" (in a compound too: "reed-only", "re-red"), for a
/// speech model that reads letters or works out sounds itself.
pub fn respell(text: &str) -> String {
    written(text, spellings(text))
}

fn written(text: &str, spellings: Vec<(Range<usize>, String)>) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut at = 0;
    for (span, said) in spellings {
        out.push_str(&text[at..span.start]);
        out.push_str(&said);
        at = span.end;
    }
    out + &text[at..]
}
