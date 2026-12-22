//! How "read" is said in a sentence: red (past tense, past participle) or reed (present, base form, noun),
//! from English grammar alone. Five questions, in order:
//!
//! 1. Is it part of a compound? "read-only" is reed, "well-read" is red.
//! 2. Does a closed-class word govern it? "to read", "did it read", "let it read" are reed; "has read", "was
//!    read" are red.
//! 3. Is it a noun? "a quick read of it", "the read position" are reed.
//! 4. Is it joined to another verb? "wrote and read" is red, "open it and read it" is reed.
//! 5. Otherwise it is a verb with a subject. One person or thing makes it past, since the present would be
//!    "reads"; after I, you, we, they or a plural, the tense of its clause decides.
//!
//! Only closed word classes are listed (pronouns, determiners, auxiliaries, prepositions, conjunctions, common
//! adverbs, irregular verbs). [`respell`] writes "read" as "red" or "reed" for a speech model.

mod ffi;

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
    let b: Vec<(usize, char)> = text.char_indices().collect();
    let is = |k: usize, f: fn(char) -> bool| b.get(k).is_some_and(|&(_, c)| f(c));
    let word: fn(char) -> bool = |c| c.is_alphanumeric() || c == '_';
    let digit: fn(char) -> bool = |c| c.is_ascii_digit();
    let (mut out, mut k) = (Vec::new(), 0);
    while k < b.len() {
        let start = k;
        k += 1;
        if is(start, char::is_whitespace) {
            continue;
        }
        if is(start, word) {
            while is(k, word)
                || is(k, |c| matches!(c, '\'' | '’' | '-' | '.' | '/')) && is(k + 1, word)
                || is(k, |c| c == ',') && is(k - 1, digit) && is(k + 1, digit)
            {
                k += 1;
            }
        }
        let (start, end) = (b[start].0, b.get(k).map_or(text.len(), |&(i, _)| i));
        let text = text[start..end].replace('’', "'");
        out.push(Token { text, start, end });
    }
    out
}

// The closed classes, space-separated.
const HAVE: &str = "have has had having haven't hasn't hadn't";
const BE: &str =
    "am is are was were be been being get gets got gotten getting isn't aren't wasn't weren't";
/// What a base form follows: modals, do, to, let's and please.
const BASE_BEFORE: &str = "to will would shall should can could may might must do does did don't doesn't didn't \
    won't wouldn't can't cannot couldn't shouldn't mustn't let's please";
const CAUSATIVE: &str = "let lets letting make makes made making help helps helped helping";
/// The same, or a participle: I saw it read the file; I saw it read from the file, or read and answered.
const WITNESS: &str = "have has had having watch watched see saw seen hear heard";
/// Verbs whose clause takes the base form: suggested that Merton read it.
const MANDATIVE: &str = "suggest suggests suggested recommend recommends recommended insist insists insisted \
    demand demands demanded propose proposes proposed";
/// What opens a noun phrase, with a possessive ('s) and a number.
const DET: &str = "a an the this these those my your his her its our their every each another no some any one \
    two three four five six seven eight nine ten both few many several most";
/// Those of them that count, and so can be the subject: both read it, each read a page.
const QUANTITY: &str = "these those both few many several most all some two three four five six seven eight nine ten eleven twelve";
/// What stands between a determiner and the noun and is no thing that reads: the best early read, a single read.
const ATTRIBUTE: &str = "first second third last next best better early earlier later only more same own single daily nightly \
    hourly weekly monthly yearly";
const PRONOUN: &str = "i you we they";
const ONE: &str = "he she it everyone someone anyone nobody everything something anything nothing";
const OBJECT: &str = "me us him her them it you";
const RELATIVE: &str = "who which that what";
const QUESTION: &str = "what which who whose how why when where";
const SUBORDINATE: &str = "if until unless while when whenever before after as because since so though although \
    how why where whether once than";
/// Conditions and habits, which put I, you, we, they or a plural in the present.
const UNREAL: &str = "before if until unless while when whenever once as how way";
const PREPOSITION: &str = "of on at in for with over under to before after during between against without within \
    from by off into out onto via across through as like per than about beside among past beyond";
/// Prepositions and particles that follow the verb or participle, not the noun: read from, read by, read back.
const VERB_NEXT: &str =
    "from by off into out onto via past as like back aloud alone up through straight well better";
const ADVERB: &str = "also just only even still always often never ever not now then again already almost first \
    last once really actually simply all both each later earlier soon somehow sometimes usually generally rarely \
    seldom well best better more much too very yet quite longer therefore thus hence instead";
const CONJUNCTION: &str = "and or but and/or";
const PRESENT: &str =
    "am is are do does don't doesn't isn't aren't has have can can't will won't may";
const FINITE: &str = "is are was were has have had does do did will would can could should must may might isn't \
    aren't wasn't weren't doesn't don't didn't won't can't couldn't wouldn't";
const PAST_TIME: &str = "yesterday ago previously earlier originally";
const PRESENT_TIME: &str =
    "currently usually always often sometimes rarely seldom whenever nowadays longer";
/// After "last" or "every", these make a time, not a thing: last week, every day.
const PERIOD: &str =
    "time day night week month year hour minute second morning evening session round run turn";
const MONTH: &str = "january february march april may june july august september october november december jan feb mar \
    apr jun jul aug sep sept oct nov dec monday tuesday wednesday thursday friday saturday sunday";
const PLURAL: &str = "people men women children folks rest others menus gpus cpus apis";
/// Verbs whose past is spelled as the base, so that they say nothing of the tense.
const UNCHANGED: &str = "put set cut let hit shut quit split cost reset output input read";
/// Prefixes that leave "read" a verb (re-read) or make an adjective of its participle (well-read).
const VERB_PREFIX: &str = "re pre proof sight speed double cross under over mis lip";
const PARTICIPLE_PREFIX: &str =
    "well much little best most least un just already newly never hand human machine";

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

fn is(list: &str, w: &str) -> bool {
    !w.is_empty() && list.split_ascii_whitespace().any(|x| x == w)
}

/// Which form of an irregular verb `w` is: 0 the base, 1 the past, 2 the participle.
fn irregular(w: &str) -> Option<usize> {
    let verb = |v: &str| v.split_ascii_whitespace().position(|f| f == w);
    IRREGULAR.split(',').find_map(verb)
}

fn past(w: &str) -> bool {
    let regular = w.ends_with("ed") && w.len() > 4;
    regular
        && !is(
            "need seed feed speed embed exceed proceed succeed indeed",
            w,
        )
        || matches!(irregular(w), Some(1 | 2))
        || is("was were had wasn't weren't hadn't didn't", w)
}

/// A verb in the present with -s, where its spelling is sure: gives, takes.
fn third_person(w: &str) -> bool {
    let base = |b: &str| irregular(b) == Some(0);
    w.strip_suffix('s')
        .is_some_and(|b| base(b) || b.strip_suffix('e').is_some_and(base))
}

fn ends(w: &str) -> bool {
    is(". ; : ! ? ( ) [ ] | \" “ ” – — - * • /", w)
}

fn quote(w: &str) -> bool {
    is("\" “ ” '", w)
}

/// 40, 2,000, 1.5, 24h, 3rd; not a name that starts with a digit, such as 4f2a9c.
fn number(w: &str) -> bool {
    let letters = w.chars().filter(|c| c.is_alphabetic()).count();
    w.starts_with(|c: char| c.is_ascii_digit()) && letters < 3
}

/// A word as the auxiliary its contraction holds: I'll as will, we've as have, it's as is.
fn norm(w: &str) -> String {
    let w = w.to_lowercase();
    let of = |stem: &str| is("it that what where there he she who here how", stem);
    match w.rsplit_once('\'') {
        Some((_, "ll")) => "will".into(),
        Some((_, "ve")) => "have".into(),
        Some((_, "re" | "m")) => "are".into(),
        Some((stem, "s")) if of(stem) => "is".into(),
        Some((stem, "d")) if is(PRONOUN, stem) || is(ONE, stem) => "would".into(),
        _ => w,
    }
}

struct Sentence<'a> {
    raw: &'a [String],
    low: Vec<String>,
}

impl Sentence<'_> {
    fn new(raw: &[String]) -> Sentence<'_> {
        let low = raw.iter().map(|t| norm(t)).collect();
        Sentence { raw, low }
    }

    /// The word at `k`, or "" outside the sentence.
    fn w(&self, k: usize) -> &str {
        self.low.get(k).map_or("", |w| w)
    }

    /// The word `n` places before `k`, or "".
    fn left(&self, k: usize, n: usize) -> &str {
        k.checked_sub(n).map_or("", |j| self.w(j))
    }

    /// Whether a clause starts at `k`.
    fn starts(&self, k: usize) -> bool {
        let before = self.left(k, 1);
        before.is_empty() || ends(before) || before == ","
    }

    /// Whether the sentence breaks off at `k`: a colon, a bracket, a table's bar, but not a quotation mark.
    fn stops(&self, k: usize) -> bool {
        ends(self.w(k)) && !quote(self.w(k))
    }

    /// The first word of the part `k` is in, and the end of it, where `cut` tells what parts them.
    fn from(&self, k: usize, cut: impl Fn(usize) -> bool) -> usize {
        (0..k).rev().find(|&j| cut(j)).map_or(0, |j| j + 1)
    }

    fn to(&self, k: usize, cut: impl Fn(usize) -> bool) -> usize {
        let all = self.low.len();
        (k + 1..all).find(|&j| cut(j)).unwrap_or(all)
    }

    /// Whether `k` parts two clauses.
    fn edge(&self, k: usize) -> bool {
        let w = self.w(k);
        ends(w) || w == "," || is(CONJUNCTION, w) || is(SUBORDINATE, w) || is(RELATIVE, w)
    }

    fn capital(&self, k: usize) -> bool {
        self.raw
            .get(k)
            .is_some_and(|t| t.starts_with(char::is_uppercase))
    }

    /// A capital that is not just the start of a sentence.
    fn name(&self, k: usize) -> bool {
        self.capital(k) && k > 0 && !ends(self.w(k - 1))
    }

    fn adverb(&self, k: usize) -> bool {
        let w = self.w(k);
        is(ADVERB, w) || w.ends_with("ly") && w.len() > 4 || w == "no" && self.w(k + 1) == "longer"
    }

    /// A plural noun: files, people.
    fn plural(&self, k: usize) -> bool {
        let w = self.w(k);
        let ending = w.ends_with('s') && !["ss", "us", "is", "'s"].iter().any(|e| w.ends_with(e));
        is(PLURAL, w) || w.len() > 2 && self.open(k) && ending
    }

    /// A count of things: both, 40; but not the number of one, as in "page 40".
    fn quantity(&self, k: usize) -> bool {
        is(QUANTITY, self.w(k)) || number(self.w(k)) && !(k > 0 && self.open(k - 1))
    }

    /// An ordinary word: in no closed class.
    fn open(&self, k: usize) -> bool {
        let w = self.w(k);
        let closed = [
            HAVE,
            BE,
            BASE_BEFORE,
            DET,
            PRONOUN,
            ONE,
            OBJECT,
            RELATIVE,
            SUBORDINATE,
            PREPOSITION,
            CONJUNCTION,
            FINITE,
        ];
        w.starts_with(char::is_alphanumeric) && !self.adverb(k) && !closed.iter().any(|c| is(c, w))
    }

    fn determiner(&self, k: usize) -> bool {
        let w = self.w(k);
        is(DET, w) || w.ends_with("'s") || w.ends_with("s'")
    }

    /// Whether what starts at `k` can be what is read: the file, it, what he said, 40 lines, "yes".
    fn object(&self, k: usize) -> bool {
        let (w, next) = (self.w(k), self.w(k + 1));
        let verb = if self.adverb(k + 1) { k + 2 } else { k + 1 };
        let relative = self.verb(verb) || self.plural(verb) && !is(FINITE, self.w(verb + 1)); // that misses
        if is("every each", w) && (number(next) || is(PERIOD, next)) || w == "that" && relative {
            return false; // one read every second, a read that has its problems
        }
        self.determiner(k)
            || is(OBJECT, w)
            || is(
                "that how why whether where all zero everything nothing something anything",
                w,
            )
            || number(w)
            || is("about over under", w) && number(next)
            || quote(w)
            || self.capital(k) && !is("i", w)
            || w.contains(|c: char| c.is_ascii_digit() || "./_".contains(c)) && w.len() > 1 // a name: read v2, read lib.rs
    }

    /// A word that can only be a verb in the present, or an auxiliary.
    fn verb(&self, k: usize) -> bool {
        is(FINITE, self.w(k)) || third_person(self.w(k))
    }

    /// A past form used as a verb: after its subject, or joined to one, but not before the noun it describes.
    fn past_verb(&self, k: usize) -> bool {
        let before = self.left(k, 1);
        // Read annotated files; with a cable connected.
        if before == "read" || k > 0 && is("with without", self.left(self.phrase(k - 1), 1)) {
            return false;
        }
        let subject = is(PRONOUN, before)
            || is(ONE, before)
            || is(RELATIVE, before)
            || is(CONJUNCTION, before)
            || k > 0
                && (self.open(k - 1) && !past(before) && !self.quantity(k - 1)
                    || self.adverb(k - 1));
        past(self.w(k))
            && (subject || is("was were had wasn't weren't hadn't did didn't", self.w(k)))
    }

    /// The first word of the noun phrase that ends at `k`: its determiner, or its first ordinary word.
    fn phrase(&self, k: usize) -> usize {
        let mut q = k;
        while q > 0
            && !self.determiner(q)
            && !is(PRONOUN, self.w(q))
            && (self.open(q - 1) || self.determiner(q - 1) || self.adverb(q - 1))
        {
            q -= 1;
        }
        q
    }

    /// Whether it is read out loud: my father read to me, the judges read out the names.
    fn read_out(&self, i: usize) -> bool {
        let (next, then) = (self.w(i + 1), self.w(i + 2));
        next == "to" && (is(OBJECT, then) || then == "each") || next == "out" && self.object(i + 2)
    }

    /// Whether the clause has an auxiliary after `i`.
    fn verb_after(&self, i: usize) -> bool {
        (i + 1..self.to(i, |j| self.edge(j))).any(|j| is(FINITE, self.w(j)))
    }

    /// Whether the subject at `k` opens a clause that describes a noun: the book we read, the letters the teachers read.
    fn describes(&self, k: usize) -> bool {
        let start = self.phrase(k);
        let near = |q: usize| {
            (is(RELATIVE, self.w(q)) || is(SUBORDINATE, self.w(q)))
                && !(self.w(q) == "that" && self.starts(q))
        };
        let noun = |q: usize| {
            self.open(q) && irregular(self.w(q)) != Some(0)
                || is("one all everything anything nothing", self.w(q))
        };
        (is(PRONOUN, self.w(k)) || self.determiner(start)) && start > 0 && noun(start - 1)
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
            let (prefix, joint) = w
                .strip_suffix("read")
                .map_or(("", ""), |p| p.split_at(p.len().max(1) - 1));
            if joint == "-" && is(VERB_PREFIX, prefix) {
                return None;
            }
            let participle =
                is(PARTICIPLE_PREFIX, prefix) || prefix.ends_with("ly") || past(prefix);
            return Some(
                if joint == "-" && participle || joint == "/" && past(prefix) {
                    Red
                } else {
                    Reed
                },
            );
        }
        let quoted = quote(self.left(i, 1)) && quote(self.w(i + 1));
        let title = self.capital(i) && !self.starts(i) || self.raw[i] == "READ";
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
        let had = self.raw[k].to_lowercase().ends_with("'d")
            && (is("already just only previously", self.left(i, 1))
                || is("what that which", self.left(k, 1))
                || k > 0 && self.open(k - 1) && self.raw[k].to_lowercase() != "you'd");
        if is(BASE_BEFORE, p) && !had || is("rather why", p) {
            return Some(Reed);
        }
        if is(HAVE, p) || is(BE, p) || had {
            return Some(if self.w(i + 1) == "access" { Reed } else { Red });
        }
        // Its subject between the auxiliary and it: did the agent read it, have you read it, let it read.
        let pronoun = is(PRONOUN, p) || is(ONE, p);
        // It marks the chat read; a chat marked read.
        let marked = |q: usize| {
            is("mark marks marked marking", self.w(q)) && !self.determiner(k) && !self.open(i + 1)
        };
        if marked(k) {
            return Some(Red);
        }
        for q in (k.saturating_sub(9)..k).rev() {
            let (w, before) = (self.w(q), self.left(q, 1));
            let noun = self.determiner(q + 1)
                || self.capital(q + 1)
                || self.plural(q + 1)
                || self.w(q + 1).starts_with("any")
                || pronoun;
            // Did the agent read it; which files did the agent read?
            let front = self.starts(q) || is(QUESTION, before) || is("and but so", before);
            let asks = front || is(QUESTION, self.w(self.from(q, |j| self.stops(j))));
            if is(BASE_BEFORE, w) && w != "to" && (noun && asks || pronoun && q + 1 == k) {
                return Some(Reed);
            }
            // Have you read it; has the agent read it? But: have the agent read it.
            let mark = self.raw.last().is_some_and(|t| t == "?");
            let question = noun && (front && w != "have" || asks && mark);
            if is(HAVE, w) && (q + 1 == k && pronoun && (front || p != "it") || question) {
                return Some(Red);
            }
            let object =
                !self.adverb(q + 1) && !past(self.w(q + 1)) && !is(PREPOSITION, self.w(q + 1));
            let subject = self.open(k) || is(OBJECT, p) || is(ONE, p) && !is("he she", p);
            if marked(q) {
                return Some(Red);
            }
            // He suggested Merton read it, but: the reply suggests the class read it.
            let person = q > 0 && self.capital(q - 1) || is(PRONOUN, before) || is(ONE, before);
            let asked = is(MANDATIVE, w) && (person || !w.starts_with("suggest"));
            let sees = is(WITNESS, w);
            if (sees || is(CAUSATIVE, w)) && q + 6 > k && object && subject || asked {
                let next = self.w(i + 1);
                let done = is("from by", next) || is(CONJUNCTION, next) && past(self.w(i + 2));
                return Some(if sees && done { Red } else { Reed });
            }
            if ends(w)
                || w == ","
                || is(RELATIVE, w)
                || is(FINITE, w)
                || is(SUBORDINATE, w)
                || self.past_verb(q)
                || pronoun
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
        let bare = self.open(i + 1) && !is(VERB_NEXT, next);
        let closed = next.is_empty() || ends(next) || next == ",";
        // The word before "read" and what describes it: the last read, the best early read, on first read.
        let q = (0..=p)
            .rev()
            .find(|&q| !is(ATTRIBUTE, self.w(q)))
            .unwrap_or(0);
        let w = self.w(q);
        if is(CONJUNCTION, next) && past(self.w(i + 2)) && !self.determiner(p) {
            return None; // facts read and recorded, what a kernel read or wrote
        }
        let degree = is("already just never most least", self.w(p))
            || self.w(p).ends_with("ly") && !is(ATTRIBUTE, self.w(p));
        if degree && bare && p > 0 && (self.determiner(p - 1) || number(self.w(p - 1))) {
            return Some(Red); // five recently read files, the most read book
        }
        if self.determiner(q) || is(PREPOSITION, w) && !is("as than", w) {
            let counts = (is(QUANTITY, w) || w == "each") && !is(PREPOSITION, self.left(q, 1));
            return (!counts || !object).then_some(Reed); // but: each read it
        }
        if w == "that" {
            // That read failed; moving that read; but: a tool that read it.
            let before = self.left(q, 1);
            let verb = irregular(before) == Some(0)
                || before.ends_with("ing") && !before.ends_with("thing");
            let points = before.is_empty()
                || ends(before)
                || is(PREPOSITION, before)
                || before == "what"
                || verb && !self.determiner(self.phrase(q - 1));
            return (points && !object).then_some(Reed);
        }
        if past(self.w(p)) && self.determiner(p.max(1) - 1) {
            return Some(Reed); // a missed read
        }
        // If read counts drop; it gives him read access.
        if bare
            && (is(SUBORDINATE, w) && !is("as than", w)
                || is("me us him them", w) && self.left(q, 1) != "of")
        {
            return Some(Reed);
        }
        if number(self.w(p)) && !(p > 0 && self.open(p - 1)) {
            return self.open(i + 1).then_some(Reed); // 0 read failures
        }
        if object
            || self.read_out(i)
            || is(VERB_NEXT, next)
            || next.ends_with("ly")
            || !self.open(p)
        {
            return None;
        }
        let start = self.phrase(p);
        let single = is("a an one this each every another", self.w(start));
        if self.plural(p) && !single {
            return None;
        }
        if self.determiner(start) {
            return Some(Reed);
        }
        if self.name(p) {
            return None;
        }
        // Show read positions; Second read, for sense; $5 disk read and $9 write.
        (bare || closed || is(CONJUNCTION, next)).then_some(Reed)
    }

    /// 4. A verb it is joined to, whose form it shares: read or write, wrote it and read it; or no subject at all.
    fn joined(&self, i: usize) -> Option<Sense> {
        let next = self.w(i + 1);
        if is(CONJUNCTION, next) {
            let j = if self.adverb(i + 2) { i + 3 } else { i + 2 };
            let other = self.w(j);
            let noun = self.capital(j) || self.plural(j) || number(other) || other.ends_with("ing");
            if irregular(other) == Some(0)
                || self.open(j) && !past(other) && !noun && !is(UNCHANGED, other)
            {
                return Some(Reed); // read and write, read or listen
            }
            if past(other) {
                return Some(Red);
            }
        }
        let undone = is("not never already just yet once", self.left(i, 1)) && !self.object(i + 1);
        let Some(k) = self.before(i) else {
            return Some(if undone { Red } else { self.opening(i) });
        };
        let p = self.w(k);
        let subject = !(ends(p) || p == "," || is(CONJUNCTION, p) || is("so than as", p));
        if subject || quote(p) && is(VERB_NEXT, next) {
            return (k + 1..i).any(|j| self.w(j) == "not").then_some(Red); // rules not yet read
        }
        if p == "as" {
            return Some(Red); // as read from the page
        }
        if undone {
            return Some(self.parallel(k).unwrap_or(Red)); // seen but not read
        }
        if ends(p) {
            return Some(self.opening(i));
        }
        let then = if next == "only" { self.w(i + 2) } else { next };
        let first = self.w(self.from(k, |j| self.w(j) == "," || self.stops(j)));
        let last = !(i + 1..self.low.len()).any(|j| self.w(j) == ",");
        let when = p == "," && last && (is(UNREAL, first) || first == "after");
        if p == "so" && self.left(k, 1) != "and" || when && next != "by" {
            return Some(Reed); // it is done, so read the log; when it ends, read the log
        }
        if p == "," && (is(PREPOSITION, then) || is(VERB_NEXT, then) || then.ends_with("ly")) {
            return Some(Red); // the total, read from the meter
        }
        if p == "," && self.open(i + 1) && !self.plural(i + 1) && !self.open(i + 2) {
            return Some(Reed); // failed, read error
        }
        Some(self.parallel(k).unwrap_or(Reed))
    }

    /// "Read" with nothing before it: an instruction, unless it is a participle: Read from the page, it is 5.
    fn opening(&self, i: usize) -> Sense {
        let next = self.w(i + 1);
        let then = if next == "only" { self.w(i + 2) } else { next };
        // Read literally, it bans both; read that way, it is a joke; but: read that closely, please.
        let end = (i + 1..i + 6).find(|&j| self.w(j) == ",").unwrap_or(i);
        let manner = !is("then and", self.w(end + 1))
            && (self.left(end, 1) == "way"
                || end > i + 1 && (i + 1..end).all(|j| self.adverb(j) || self.w(j) == "less"));
        let participle =
            is(PREPOSITION, then) && then != "through" || is("back so alone", then) || manner;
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
            let to = w == "to" && (self.determiner(q + 1) || number(self.w(q + 1))); // saved to a file
            if is(BASE_BEFORE, w) && !to || is("let lets", w) {
                return Some(Reed);
            }
            if is(HAVE, w) && (self.determiner(q + 1) || is(OBJECT, self.w(q + 1))) {
                return Some(Reed); // have the agent pull and read it
            }
            if is(HAVE, w)
                || is(BE, w) && past(self.w(q + 1))
                || past(w) && self.starts(q) && !self.open(q + 1)
            {
                return Some(Red);
            }
            if self.past_verb(q) {
                // A verb inside "that it ran" or "what each search tried" is not the one joined.
                let edge = |&j: &usize| {
                    is(RELATIVE, self.w(j))
                        || is(SUBORDINATE, self.w(j))
                        || self.w(j) == ","
                        || ends(self.w(j))
                };
                match (q.saturating_sub(4)..q).rev().find(edge) {
                    Some(j)
                        if !ends(self.w(j))
                            && self.w(j) != ","
                            && (!self.starts(j) || quote(self.left(j, 1))) =>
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
        if is(ONE, p) || self.w(i + 1) == "by" {
            return Red;
        }
        // Its subject, which in "the checks that read it" is the noun before "that".
        let relative = is(RELATIVE, p) && k > 0;
        let adjacent = k + 1 == i && !relative;
        let mut k = if relative { k - 1 } else { k };
        let mut start = self.phrase(k);
        let many = |k: usize| self.plural(k) || self.quantity(k);
        let (near, described) = (many(k), self.describes(k));
        // The noun before a preposition's: many of the notes on the page read well; two of them read it.
        let head = |j: usize| {
            let noun = self.open(j) && !past(self.w(j)) && !is(ONE, self.left(j, 1));
            noun || is(QUANTITY, self.w(j)) || is("one each none", self.w(j))
        };
        while (self.open(k) || is(OBJECT, self.w(k)))
            && !self.name(k)
            && (!many(k)
                || !relative && self.left(start, 1) != "of"
                || is("one each", self.left(start, 2)))
            && start > 1
            && is("of in on from for with at", self.w(start - 1))
            && head(start - 2)
        {
            k = start - 2;
            start = self.phrase(k);
        }
        let s = self.w(k);
        // Until you read it; while it boils, I read the paper.
        let first = self.from(start, |j| ends(self.w(j)));
        let unreal = (0..start).rev().take(2).any(|q| is(UNREAL, self.w(q)))
            || is(UNREAL, self.w(first)) && !self.w(first + 1).ends_with("ing");
        if is(PRONOUN, s) {
            let default = if unreal || s == "they" { Reed } else { Red };
            let own = is("how way", self.left(k, 1)) || is("i we", s) && !unreal; // that changes how I read it
            return self.tense(i, k, own).unwrap_or(default);
        }
        let joined = self.left(start, 1) == "and" && start > 1 && self.open(start - 2); // Ann and Ben read it
        let many = many(k) || (k + 1..i).any(|j| is("both all", self.w(j)));
        if !many && !joined {
            return Red;
        }
        // What follows "read" and any "so far" or "again", and what follows its adverbs.
        let so_far = |j: &usize| !is("straight again later earlier so far aloud back", self.w(*j));
        let after = (i + 1..).find(so_far).map_or("", |j| self.w(j));
        let next = (i + 1..)
            .find(|&j| !self.adverb(j))
            .map_or("", |j| self.w(j));
        let participle = after.is_empty()
            || ends(after) && !quote(after)
            || after == ","
            || is("from by", next)
            || is(PREPOSITION, after) && !is("as like", after)
            || is(FINITE, after) && !is("is was has does isn't wasn't doesn't", after);
        // So files read from the cache are stale: the clause has its own verb.
        let own = is(SUBORDINATE, self.left(start, 1)) && self.verb_after(i);
        let participle = participle && adjacent && !self.read_out(i);
        if (near || many) && participle && (own || !described) {
            return Red; // the pages read so far; files read later are checked
        }
        // Daggs read four scenes: a name that only looks plural.
        let default = if self.plural(k) && self.name(k) {
            Red
        } else {
            Reed
        };
        self.tense(i, k, false).unwrap_or(default)
    }

    /// Past or present: from the time words of its own clause, then a verb it is joined to, then (unless `own`)
    /// the other verbs of the sentence. Its own clause's verb is "read" itself, so verbs there say nothing.
    fn tense(&self, i: usize, subject: usize, own: bool) -> Option<Sense> {
        let edge = |j: usize| self.edge(j);
        let clause = (self.from(subject, edge)..self.to(i, edge)).filter(|&j| j != i);
        let ahead = self.low.windows(3).any(|w| w == ["from", "now", "on"]);
        let time = clause.map(|j| self.time(j, i)).sum::<i32>() + 3 * ahead as i32;
        if time != 0 {
            return Some(if time < 0 { Red } else { Reed });
        }
        // I read it once more and commit; I read it and found.
        for j in (i + 1..self.to(i, |j| ends(self.w(j)))).filter(|&j| self.w(j) == "and") {
            let verb = if self.adverb(j + 1) { j + 2 } else { j + 1 };
            if past(self.w(verb)) && (!self.open(verb + 1) || number(self.w(verb + 1))) {
                return Some(Red);
            }
            if self.open(verb) && self.adverb(j - 1) || irregular(self.w(verb)) == Some(0) {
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
        let sum: i32 = others.map(|j| self.time(j, i) + self.mood(j)).sum();
        (sum != 0).then_some(if sum < 0 { Red } else { Reed })
    }

    /// How a time word points: negative for the past, positive for the present.
    fn time(&self, j: usize, i: usize) -> i32 {
        let (w, before, after) = (self.w(j), self.left(j, 1), self.w(j + 1));
        let year = number(after)
            && (after.starts_with("19") || after.starts_with("20"))
            && after.len() > 3;
        let date = is("in on since", w) && (year || is(MONTH, after));
        // Last week; since they last read it.
        if is(PAST_TIME, w) || w == "last" && (is(PERIOD, after) || j + 1 == i) || date {
            -2
        } else if is(PRESENT_TIME, w)
            || w == "every" && is(PERIOD, after)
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
        let one = is(ONE, before)
            || is(RELATIVE, before)
            || j > 0 && self.open(j - 1) && !self.plural(j - 1);
        if is(PRESENT, w) || third_person(w) && one {
            1
        } else {
            -(self.past_verb(j) as i32)
        }
    }
}

/// How the "read" at `toks[i]` is said, in the sentence `toks` holds.
pub fn sense_at(toks: &[String], i: usize) -> Sense {
    Sentence::new(toks).sense(i)
}

/// Whether a token is a "read" this crate decides: read itself, or a compound holding it.
fn is_read(t: &str) -> bool {
    t.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|part| part == "read")
}

/// Each "read" in `text`: its place in bytes and how it is said, judged from its own sentence. A compound is given
/// whole ("read-only", "re-read"), so "read" is always the first or last four bytes; inside an identifier
/// (cache_read_tokens) only the "read" is given.
pub fn senses(text: &str) -> Vec<(usize, usize, Sense)> {
    let toks = tokens(text);
    let words: Vec<String> = toks.iter().map(|t| t.text.clone()).collect();
    let mut out = Vec::new();
    let mut from = 0;
    for words in words.split_inclusive(|w| matches!(w.as_str(), "." | "!" | "?")) {
        let sentence = Sentence::new(words);
        for i in (0..words.len()).filter(|&i| is_read(&words[i])) {
            let Token { start, end, .. } = toks[from + i];
            let low = text[start..end].to_ascii_lowercase();
            let inside = if low.starts_with("read") || low.ends_with("read") {
                None
            } else {
                low.find("read")
            };
            let (start, end) = inside.map_or((start, end), |r| (start + r, start + r + 4));
            out.push((start, end, sentence.sense(i)));
        }
        from += words.len();
    }
    out
}

/// `text` with each "read" written as it is said, "red" or "reed" (in a compound too: "reed-only", "re-red"),
/// its capitals kept, for a speech model that reads letters or works out sounds itself.
pub fn respell(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut at = 0;
    for (start, end, sense) in senses(text) {
        let word = &text[start..end];
        let lower = word.to_lowercase();
        let r = lower
            .find("read")
            .map(|r| {
                if lower.starts_with("read") {
                    0
                } else {
                    lower.rfind("read").unwrap_or(r)
                }
            })
            .unwrap_or(0);
        out.push_str(&text[at..start + r]);
        let original = &word[r..r + 4];
        let said = match sense {
            Sense::Red => "red",
            Sense::Reed => "reed",
        };
        let upper = original.chars().all(char::is_uppercase);
        let capital = original.starts_with(char::is_uppercase);
        out.push_str(&if upper {
            said.to_uppercase()
        } else if capital {
            let mut c = said.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        } else {
            said.to_string()
        });
        at = start + r + 4;
    }
    out.push_str(&text[at..]);
    out
}
