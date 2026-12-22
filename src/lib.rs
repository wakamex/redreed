//! How "read" is said in a sentence: red (past tense, past participle) or reed (present, base form, noun),
//! from English grammar alone. The word's slot decides most cases (after an auxiliary, a determiner, to or a
//! modal); subject-verb agreement decides more (a third-person singular subject with bare "read" can only be
//! past, since the present would be "reads"); and for the ambiguous rest (I, you, we, they, plurals) the tense
//! of the clause around it does. Only closed word classes are listed: pronouns, determiners, auxiliaries,
//! prepositions and English's irregular past forms.
//!
//! [`respell`] gives text a speech model reads rightly, "read" written as "red" or "reed".

mod ffi;

/// How a "read" is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// Past tense or past participle: "I read it yesterday", "it was read".
    Red,
    /// Present tense, base form or noun: "I read every day", "to read", "a good read", "read-only".
    Reed,
}

/// A word, number or punctuation mark, with its place in the text in bytes. Curly apostrophes are straight.
#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// The text's tokens: words (letters, joined by apostrophes and hyphens), numbers (digits, joined by . or ,)
/// and every other character but spaces on its own.
pub fn tokens(text: &str) -> Vec<Token> {
    let b: Vec<(usize, char)> = text.char_indices().collect();
    let at = |k: usize| b.get(k).map(|&(_, c)| c);
    let end_of = |k: usize| b.get(k).map_or(text.len(), |&(i, _)| i);
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphabetic());
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let mut out = Vec::new();
    let mut k = 0;
    while k < b.len() {
        let c = b[k].1;
        let start = k;
        if c.is_ascii_alphabetic() {
            while letter(at(k)) {
                k += 1;
            }
            while matches!(at(k), Some('\'' | '’' | '-')) && letter(at(k + 1)) {
                k += 1;
                while letter(at(k)) {
                    k += 1;
                }
            }
        } else if c.is_ascii_digit() {
            while digit(at(k)) {
                k += 1;
            }
            while matches!(at(k), Some('.' | ',')) && digit(at(k + 1)) {
                k += 1;
                while digit(at(k)) {
                    k += 1;
                }
            }
        } else if c.is_whitespace() {
            k += 1;
            continue;
        } else {
            k += 1;
        }
        let (s, e) = (b[start].0, end_of(k));
        out.push(Token {
            text: text[s..e].replace('’', "'"),
            start: s,
            end: e,
        });
    }
    out
}

const HAVE: &[&str] = &[
    "have", "has", "had", "having", "'ve", "'d", "haven't", "hasn't", "hadn't", "i've", "you've",
    "we've", "they've",
];
const BE: &[&str] = &[
    "am", "is", "are", "was", "were", "be", "been", "being", "get", "gets", "got", "gotten",
    "getting", "isn't", "aren't", "wasn't", "weren't",
];
const BASE_BEFORE: &[&str] = &[
    "to",
    "will",
    "would",
    "shall",
    "should",
    "can",
    "could",
    "may",
    "might",
    "must",
    "do",
    "does",
    "did",
    "don't",
    "doesn't",
    "didn't",
    "won't",
    "wouldn't",
    "can't",
    "cannot",
    "couldn't",
    "shouldn't",
    "let",
    "let's",
    "please",
    "'ll",
];
const DET: &[&str] = &[
    "a", "an", "the", "this", "these", "those", "my", "your", "his", "her", "its", "our", "their",
    "every", "each", "another", "no", "some", "any",
];
const NOUN_PHRASE_START: &[&str] = &[
    "a", "an", "my", "your", "his", "her", "our", "their", "the", "this", "its", "every", "each",
    "no", "one", "both", "per",
];
const SUBJ_AMBIG: &[&str] = &["i", "you", "we", "they"];
const SUBJ_SING: &[&str] = &["he", "she", "it"];
const REL: &[&str] = &["who", "which", "that", "what"];
const OBJ: &[&str] = &["me", "us", "him", "her", "them"];
const ADV: &[&str] = &[
    "also",
    "just",
    "only",
    "even",
    "still",
    "always",
    "often",
    "never",
    "not",
    "now",
    "then",
    "again",
    "already",
    "first",
    "once",
    "really",
    "actually",
    "simply",
    "directly",
    "carefully",
    "quickly",
    "finally",
    "each",
    "all",
    "both",
    "later",
    "earlier",
    "soon",
    "somehow",
    "sometimes",
    "usually",
    "generally",
    "rarely",
    "seldom",
    "widely",
    "best",
];
const PREP: &[&str] = &[
    "from", "by", "in", "at", "as", "into", "via", "with", "through", "off", "onto", "across",
    "over", "under", "on", "of", "for",
];
const PAST_TIME: &[&str] = &[
    "yesterday",
    "ago",
    "already",
    "earlier",
    "last",
    "previously",
    "before",
];
const PRESENT_TIME: &[&str] = &[
    "now",
    "while",
    "whenever",
    "every",
    "each",
    "currently",
    "usually",
    "always",
    "today",
];
const PRESENT_FINITE: &[&str] = &[
    "am", "is", "are", "do", "does", "don't", "doesn't", "isn't", "aren't", "'m", "'re",
];
const FINITE_LATER: &[&str] = &[
    "is", "are", "was", "were", "has", "have", "had", "does", "do", "did", "will", "would", "can",
    "could", "should", "must", "may", "might", "isn't", "aren't", "wasn't", "weren't", "doesn't",
    "don't", "didn't", "won't", "can't",
];
const CONJ: &[&str] = &["and", "or", "but", "then", "so"];
const SUBORDINATE: &[&str] = &[
    "if", "until", "unless", "while", "as", "before", "once", "how", "whenever",
];
/// Verbs whose object takes a bare infinitive (let the test read), and the mandative verbs whose clause takes
/// the base form (suggested that Merton read).
const CAUSATIVE: &[&str] = &[
    "let",
    "lets",
    "make",
    "makes",
    "made",
    "help",
    "helps",
    "watch",
    "letting",
    "making",
    "suggest",
    "suggests",
    "suggested",
    "recommend",
    "recommends",
    "recommended",
    "insist",
    "insists",
    "insisted",
    "demand",
    "demanded",
    "propose",
    "proposed",
];
/// English's irregular past participles, which "read" joined to one by and or or shares the form of.
const IRREGULAR_PARTICIPLE: &[&str] = &[
    "written",
    "taken",
    "given",
    "seen",
    "known",
    "shown",
    "done",
    "eaten",
    "chosen",
    "spoken",
    "broken",
    "driven",
    "forgotten",
    "hidden",
    "ridden",
    "risen",
    "stolen",
    "sworn",
    "thrown",
    "worn",
    "beaten",
    "bitten",
    "frozen",
    "gotten",
    "grown",
    "drawn",
    "flown",
    "sung",
    "begun",
    "drunk",
    "been",
    "fallen",
    "forgiven",
    "mistaken",
    "proven",
    "shaken",
    "torn",
    "woken",
];
/// The base forms of English's irregular verbs, which "read" joined to one shares the tense of: read or write.
const IRREGULAR_BASE: &[&str] = &[
    "write",
    "take",
    "give",
    "see",
    "know",
    "show",
    "eat",
    "choose",
    "speak",
    "break",
    "drive",
    "forget",
    "hide",
    "ride",
    "rise",
    "steal",
    "throw",
    "wear",
    "beat",
    "bite",
    "freeze",
    "grow",
    "draw",
    "fly",
    "sing",
    "begin",
    "drink",
    "fall",
    "shake",
    "tear",
    "wake",
    "bring",
    "build",
    "buy",
    "catch",
    "come",
    "dig",
    "feel",
    "fight",
    "find",
    "hear",
    "hold",
    "keep",
    "lead",
    "leave",
    "lose",
    "make",
    "meet",
    "pay",
    "run",
    "say",
    "sell",
    "send",
    "sit",
    "sleep",
    "spend",
    "stand",
    "teach",
    "tell",
    "think",
    "understand",
    "win",
    "go",
    "get",
    "do",
];
/// English's irregular past forms (simple past), which mark a clause as past as an -ed verb does.
const IRREGULAR_PAST: &[&str] = &[
    "awoke",
    "became",
    "began",
    "bent",
    "bet",
    "bit",
    "bled",
    "blew",
    "broke",
    "brought",
    "built",
    "burnt",
    "burst",
    "bought",
    "caught",
    "chose",
    "clung",
    "came",
    "cost",
    "crept",
    "cut",
    "dealt",
    "dug",
    "did",
    "drew",
    "drank",
    "drove",
    "ate",
    "fell",
    "fed",
    "felt",
    "fought",
    "found",
    "fled",
    "flew",
    "forbade",
    "forgot",
    "forgave",
    "froze",
    "got",
    "gave",
    "went",
    "ground",
    "grew",
    "hung",
    "had",
    "heard",
    "hid",
    "hit",
    "held",
    "hurt",
    "kept",
    "knelt",
    "knew",
    "laid",
    "led",
    "leant",
    "leapt",
    "learnt",
    "left",
    "lent",
    "let",
    "lay",
    "lit",
    "lost",
    "made",
    "meant",
    "met",
    "paid",
    "put",
    "quit",
    "ran",
    "rang",
    "rose",
    "said",
    "saw",
    "sought",
    "sold",
    "sent",
    "set",
    "shook",
    "shone",
    "shot",
    "showed",
    "shut",
    "sang",
    "sank",
    "sat",
    "slept",
    "slid",
    "spoke",
    "spent",
    "spun",
    "split",
    "spread",
    "sprang",
    "stood",
    "stole",
    "stuck",
    "stung",
    "struck",
    "swore",
    "swept",
    "swam",
    "swung",
    "took",
    "taught",
    "tore",
    "told",
    "thought",
    "threw",
    "understood",
    "woke",
    "wore",
    "wove",
    "wept",
    "won",
    "wound",
    "wrote",
    "was",
    "were",
];

fn is(list: &[&str], w: &str) -> bool {
    list.contains(&w)
}

fn clause_end(t: &str) -> bool {
    matches!(
        t,
        "." | ";" | ":" | "!" | "?" | "(" | ")" | "[" | "]" | "|" | "\"" | "“" | "”"
    )
}

fn alpha(s: &str) -> bool {
    !s.is_empty() && s.chars().all(char::is_alphabetic)
}

fn alnum(s: &str) -> bool {
    !s.is_empty() && s.chars().all(char::is_alphanumeric)
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
}

/// A plural by its spelling: an -s not of -ss, -us or -is.
fn plural(w: &str) -> bool {
    w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is")
}

/// A word as the auxiliary a contraction holds: I'll as will, we've as have, it's as is.
fn norm(w: &str) -> String {
    let l = w.to_lowercase();
    if l.ends_with("'ll") {
        return "will".into();
    }
    if l.ends_with("'ve") {
        return "have".into();
    }
    if l.ends_with("'re") || l.ends_with("'m") {
        return "are".into();
    }
    if let Some(stem) = l.strip_suffix("'s")
        && is(
            &[
                "it", "that", "what", "where", "there", "he", "she", "who", "here",
            ],
            stem,
        )
    {
        return "is".into();
    }
    l
}

fn is_past_verb(w: &str) -> bool {
    let l = w.to_lowercase();
    is(IRREGULAR_PAST, &l)
        || (l.ends_with("ed")
            && l.chars().count() > 4
            && !is(&["need", "seed", "feed", "speed", "embed"], &l))
}

/// Past or present from the clause's other verbs and time words, or None when they do not say.
fn clause_tense(toks: &[String], i: usize) -> Option<Sense> {
    let mut s = i;
    while s > 0 && !clause_end(&toks[s - 1]) {
        s -= 1;
    }
    let mut e = i;
    while e + 1 < toks.len() && !clause_end(&toks[e + 1]) {
        e += 1;
    }
    let (mut past, mut present) = (0, 0);
    for k in s..=e {
        if k == i {
            continue;
        }
        let l = toks[k].to_lowercase();
        let prev = if k > s {
            toks[k - 1].to_lowercase()
        } else {
            String::new()
        };
        if is(PAST_TIME, &l) {
            past += 2;
        } else if is(PRESENT_TIME, &l) {
            present += 2;
        } else if is(PRESENT_FINITE, &l) {
            present += 1;
        } else if l == "was"
            || l == "were"
            || (is_past_verb(&l) && !is(HAVE, &prev) && !is(BE, &prev) && !is(DET, &prev))
        {
            past += 1;
        }
    }
    match past.cmp(&present) {
        std::cmp::Ordering::Greater => Some(Sense::Red),
        std::cmp::Ordering::Less => Some(Sense::Reed),
        std::cmp::Ordering::Equal => None,
    }
}

/// Whether the clause has a finite verb after "read": then "read" is a participle inside its subject.
fn has_verb_after(toks: &[String], i: usize) -> bool {
    for k in i + 1..toks.len() {
        let l = toks[k].to_lowercase();
        if clause_end(&toks[k])
            || is(
                &[
                    "and", "or", "but", "so", "which", "that", "who", "where", "when", "while",
                    "because", "if",
                ],
                &l,
            )
        {
            return false;
        }
        if is(FINITE_LATER, &l) {
            return true;
        }
        let prev = toks[k - 1].to_lowercase();
        if plural(&l)
            && !is(DET, &prev)
            && k > i + 1
            && is(&["now", "then", "also", "still", "only"], &prev)
        {
            return true;
        }
    }
    false
}

/// Whether a token is a "read" this crate decides: read itself, or a compound ending or starting with it.
fn is_read(t: &str) -> bool {
    let l = t.to_lowercase();
    l == "read" || l.starts_with("read-") || l.ends_with("-read")
}

/// How the "read" at `toks[i]` is said, in the sentence `toks` holds.
pub fn sense_at(toks: &[String], i: usize) -> Sense {
    use Sense::{Red, Reed};
    let low: Vec<String> = toks.iter().map(|t| t.to_lowercase()).collect();
    let w = &low[i];
    if w.starts_with("read-") {
        return Reed; // read-only, read-write: the verb's base
    }
    if toks[i].ends_with("-Read") {
        return Reed; // a name: Compu-Read
    }
    if let Some(prefix) = w.strip_suffix("-read") {
        if !is(
            &["re", "pre", "proof", "sight", "speed", "double", "cross"],
            prefix,
        ) {
            return Red; // well-read, much-read, widely-read: an adjective made of the participle
        }
        if i > 0 && {
            let n = norm(&toks[i - 1]);
            is(BASE_BEFORE, &n) || is(OBJ, &n)
        } {
            return Reed; // to re-read, let me re-read
        }
    }
    if toks[i] == "Read"
        && i > 0
        && toks[i - 1].chars().next().is_some_and(char::is_uppercase)
        && !clause_end(&toks[i - 1])
    {
        return Reed; // a title: The Morning Read
    }
    let before = if i > 0 { toks[i - 1].as_str() } else { "" };
    if matches!(before, "\"" | "“" | "'")
        && i + 1 < toks.len()
        && matches!(toks[i + 1].as_str(), "\"" | "”" | "'")
    {
        return Reed; // the word itself
    }
    // The word before it, past any adverbs.
    let mut k = i as isize - 1;
    while k >= 0
        && (is(ADV, &low[k as usize])
            || (low[k as usize].ends_with("ly") && toks[k as usize].chars().count() > 3))
    {
        k -= 1;
    }
    let p = if k >= 0 {
        norm(&toks[k as usize])
    } else {
        String::new()
    };
    let p2 = if k >= 1 {
        norm(&toks[k as usize - 1])
    } else {
        String::new()
    };
    let nxt = low.get(i + 1).cloned().unwrap_or_default();
    let takes_object = is(DET, &nxt)
        || is(OBJ, &nxt)
        || is(
            &[
                "it", "what", "how", "why", "whether", "all", "both", "through", "back",
            ],
            &nxt,
        )
        || nxt.chars().next().is_some_and(|c| c.is_ascii_digit());
    // What can follow a noun but not a verb's object: a preposition, a clause's end, a conjunction or a verb.
    let noun_next = is(PREP, &nxt)
        || clause_end(&nxt)
        || is(
            &[",", "and", "or", "but", "to", "", "that", "which", "best"],
            &nxt,
        )
        || is(FINITE_LATER, &nxt)
        || is(&["matters", "manage", "takes", "costs"], &nxt);
    // Before a noun it modifies: "read positions", "the game's read limit".
    let modifier = i + 2 < toks.len()
        && alpha(&nxt)
        && !is(DET, &nxt)
        && !is(OBJ, &nxt)
        && !is(PREP, &nxt)
        && nxt.chars().next().is_some_and(char::is_lowercase)
        && (clause_end(&toks[i + 2])
            || is(PREP, &low[i + 2])
            || is(&[",", "and", "or", "instead"], &low[i + 2]));
    // A subordinating word earlier in the clause: if, until, while, as, before...
    let mut sub = false;
    for q in (0..i).rev() {
        if clause_end(&toks[q]) || toks[q] == "," {
            break;
        }
        if is(SUBORDINATE, &low[q]) {
            sub = true;
            break;
        }
    }
    if is(OBJ, &p) && is(&["let", "help", "make"], &p2) {
        return Reed; // let me read
    }
    // Inside a noun phrase: a determiner, then only modifiers, then "read" with no object: the noun.
    let mut q = i as isize - 1;
    while q >= 0 && q >= i as isize - 5 {
        let (t, l) = (&toks[q as usize], &low[q as usize]);
        let n = norm(t);
        if matches!(t.as_str(), "\"" | "“" | "'") {
            q -= 1;
            continue; // a quoted phrase: an "engrossing" read
        }
        let modifier_word = q < i as isize - 1; // (not the word right before "read")
        let blocked = !alpha(t)
            || [
                BASE_BEFORE,
                HAVE,
                BE,
                SUBJ_AMBIG,
                SUBJ_SING,
                REL,
                OBJ,
                PREP,
                ADV,
            ]
            .iter()
            .any(|c| is(c, &n))
            || is(&["and", "or", "but", "so", "then", "not", "never"], l)
            || is(IRREGULAR_PAST, l)
            || (l.ends_with("ly") && l.len() > 3)
            || (!modifier_word && plural(l) && !t.starts_with(char::is_uppercase));
        if blocked {
            break; // (a plural just before "read" is its subject: the translations read)
        }
        if is(NOUN_PHRASE_START, l)
            && q < i as isize - 1
            && !takes_object
            && (noun_next || modifier)
        {
            return Reed;
        }
        q -= 1;
    }
    if is(HAVE, &p) || is(BE, &p) {
        return Red; // have read, was read, gets read
    }
    if is(BASE_BEFORE, &p) {
        return Reed; // to read, will read, did ... read, please read
    }
    if is(DET, &p) || p == "both" || p == "per" {
        return Reed; // the read, a read, my read: the noun
    }
    if p.chars().next().is_some_and(|c| c.is_ascii_digit()) && !takes_object {
        return Reed; // 0 read failures
    }
    // A bare infinitive after a causative or perception verb: let the test read, makes the sim read.
    for q in (i.saturating_sub(5)..i).rev() {
        if clause_end(&toks[q]) {
            break;
        }
        if is(CAUSATIVE, &low[q])
            && !(q > 0 && is(BE, &low[q - 1]))
            && !(q + 1 < i && is(PREP, &low[q + 1]))
        {
            return Reed;
        }
        // have someone read: a causative too, with a noun phrase between (not "have already read")
        if is(&["have", "has", "had", "having"], &low[q])
            && q + 1 < i
            && (q + 1..i).any(|m| !is(ADV, &low[m]) && alpha(&toks[m]) && !is(PREP, &low[m]))
            && (q + 1..i).all(|m| !is(SUBJ_AMBIG, &low[m]) && !is(SUBJ_SING, &low[m]))
            && !is(BE, &low[q + 1])
            && !is(&["not", "never"], &low[q + 1])
        {
            return Reed;
        }
    }
    // Joined by and or or to a verb whose forms differ: read or write, read and wrote.
    if i + 2 < toks.len() && is(&["and", "or"], &nxt) {
        if is(IRREGULAR_BASE, &low[i + 2]) {
            return Reed;
        }
        if is(IRREGULAR_PAST, &low[i + 2]) && low[i + 2] != "let" {
            return Red;
        }
    }
    let subject = is(SUBJ_AMBIG, &p) || is(SUBJ_SING, &p);
    if subject && is(BASE_BEFORE, &p2) {
        return Reed; // did you read, can they read
    }
    if subject && is(HAVE, &p2) {
        return Red; // have you read
    }
    if k < 0 || clause_end(&p) || is(&["-", "*", "•", ","], &p) {
        if !takes_object && (is(PREP, &nxt) || nxt == "straight") {
            return Red; // (it was) read in its help page, read with no parsing
        }
        if p != "," {
            return Reed; // an instruction: Read the file.
        }
    }
    // A finite verb with its subject.
    if is(SUBJ_SING, &p) {
        return Red; // it read: the present would be "reads"
    }
    if is(REL, &p) && alnum(&p2) && !is(DET, &p2) && !plural(&p2) && !is(SUBJ_AMBIG, &p2) {
        return Red; // a command that read the quota: one, so past
    }
    if is(SUBJ_AMBIG, &p) || is(REL, &p) {
        if let Some(t) = clause_tense(toks, i) {
            return t;
        }
        if sub {
            return Reed; // until you read it, as I read: the present
        }
        return if is(SUBJ_AMBIG, &p) && p != "you" {
            Red
        } else {
            Reed
        };
    }
    if alnum(&p) && !digits(&p) && !is(PREP, &p) && !is(CONJ, &p) {
        let name = k > 0 && toks[k as usize].starts_with(char::is_uppercase); // Daggs read: a name, one
        let many = plural(&p) && !name;
        if many && !takes_object && is(&["at", "from", "with", "by", "into", "via"], &nxt) {
            return Red; // questions read at their token
        }
        if !takes_object && has_verb_after(toks, i) {
            return Red; // the value read from the entry now compiles: a participle
        }
        if !many {
            return Red; // the agent read the file: the present would be "reads"
        }
        return clause_tense(toks, i).unwrap_or(Reed);
    }
    if digits(&p) {
        return clause_tense(toks, i).unwrap_or(Reed);
    }
    // After and, or, then: the same form as the verb it joins.
    if is(CONJ, &p) {
        for q in (0..k.max(0) as usize).rev() {
            let l = &low[q];
            if clause_end(&toks[q]) {
                break;
            }
            if l == "let" || l == "lets" {
                return Reed;
            }
            if is_past_verb(l) || is(IRREGULAR_PARTICIPLE, l) {
                return Red;
            }
            if is(BASE_BEFORE, &norm(l)) {
                return Reed;
            }
        }
        return clause_tense(toks, i).unwrap_or(Reed);
    }
    clause_tense(toks, i).unwrap_or(Reed)
}

/// Each "read" in `text`: its place in bytes and how it is said.
pub fn senses(text: &str) -> Vec<(usize, usize, Sense)> {
    let toks = tokens(text);
    let words: Vec<String> = toks.iter().map(|t| t.text.clone()).collect();
    (0..toks.len())
        .filter(|&i| is_read(&words[i]))
        .map(|i| (toks[i].start, toks[i].end, sense_at(&words, i)))
        .collect()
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
