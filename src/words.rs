//! The words that are said in two ways, how each is written for each of them, and what fits in its place then.
//!
//! "read", "misread", "reread" and "proofread" are for the rules and the language model, the others for the model
//! alone. Their spellings are letters that kale-tts-1-nano's front end turns into the right sounds, the stress too:
//! "the rekord" and "they recoard it".

use std::{collections::HashMap, sync::LazyLock};

/// A word said in two ways.
pub(crate) struct Homograph {
    /// How it is written for each.
    pub said: [&'static str; 2],
    /// Which of the lists below fit in its place then, their -s forms if the word has one.
    pub fits: [&'static str; 2],
}

/// Each word, then twice its spelling and what fits.
const TABLE: &str = "
    read       red       past          reed       base
    misread    mis-red   past          misreed    base
    reread     re-red    past          rereed     base
    proofread  proof-red past          proofreed  base

    affect     afekt     verb          affehckt   noun
    close      cloze     verb+noun     clohss     adjective
    compound   compounde verb          kompound   noun+adjective
    conflict   conflickt verb          konnflict  noun
    conflicts  conflickts verb         konnflicts noun
    construct  konstruct verb          konnstruct noun
    contract   contracct verb          kontract   noun
    discount   diskount  verb          dyskount   noun
    duplicate  duplicayt verb          duplicut   noun+adjective
    duplicates dooplicayts verb        dooplicuts noun+adjective
    estimate   estimayt  verb          estimut    noun
    estimates  estimayts verb          estimuts   noun
    excuse     excuze    verb          excuce     noun
    export     expoart   verb          eksport    noun
    exports    expoarts  verb          eksports   noun
    extracts   extractss verb          extrakts   noun
    import     impoart   verb          impohrt    noun
    imports    impoarts  verb          immpohrts  noun
    increases  increeses verb          ihncreehses noun
    live       liv       verb          lyve       adjective
    lives      livz      verb          lyves      noun
    objects    objekts   verb          obdjects   noun
    present    prezennt  verb          prezzent   noun+adjective
    presents   presentz  verb          prezzents  noun
    produce    prodooce  verb          prohduce   noun
    produces   prodooces verb          prohduces  noun
    projects   prejects  verb          prodjects  noun
    record     recoard   verb          rekord     noun
    records    recoards  verb          rekords    noun
    refuse     refuze    verb          rehfuse    noun
    reject     rejekt    verb          reajekt    noun
    rejects    rejekts   verb          reajekts   noun
    resume     rezoom    verb+going_on rezumay    cv
    resumes    rezooms   verb+going_on rezumays   cv
    separate   separayt  verb          sepprut    noun+adjective
    transform  transfohrm verb         tranceform noun
    use        yooz      verb          yoose      noun
    uses       yoozes    verb          yoosiz     noun
";

/// The table by word, in lower case.
pub(crate) static HOMOGRAPHS: LazyLock<HashMap<&str, Homograph>> = LazyLock::new(|| {
    let rows = TABLE.lines().map(|row| row.split_whitespace().collect());
    let row = |row: Vec<&'static str>| match row[..] {
        [word, a, fits_a, b, fits_b] => Some((
            word,
            Homograph {
                said: [a, b],
                fits: [fits_a, fits_b],
            },
        )),
        _ => None,
    };
    rows.filter_map(row).collect()
});

/// The words of the list `name`. For "read" they are the past and base forms of 53 verbs. The other lists serve all
/// the other words, so no verb of theirs is a noun too, as "check" is, and no adjective a verb, as "clear" is.
pub(crate) fn list(name: &str) -> &'static str {
    match name {
        "past" => {
            "wrote written heard saw seen knew known told taught sang sung spoke spoken sent took taken gave given \
            chose chosen understood held brought bought sold built drew drawn kept wore worn checked published \
            translated examined described interpreted learned received followed performed collected compared \
            considered discussed explained identified observed recognized remembered rejected selected verified \
            reviewed scanned copied edited opened loaded printed quoted cited studied"
        }
        "base" => {
            "write hear see know tell teach sing speak send take give choose understand hold bring buy sell build \
            draw keep wear check publish translate examine describe interpret learn receive follow perform collect \
            compare consider discuss explain identify observe recognize remember reject select verify review scan \
            copy edit open load print quote cite study"
        }
        "verb" => {
            "write hear see know tell teach sing speak send give choose understand bring buy sell keep get become \
            include provide allow require avoid prevent explain describe create receive follow improve reduce add \
            remove replace compare ask decide"
        }
        "noun" => {
            "thing person idea reason method system version company data information evidence money story problem \
            example history article product law policy theory statement situation event option difference amount \
            area level type city country world game team day year number file word page question answer"
        }
        "adjective" => {
            "new different good great large small big real old single other similar current actual full recent \
            important strong possible main common special simple certain bad high low long short available \
            ready true active public final near next"
        }
        "going_on" => {
            "restart continue recovery recover retry run rerun restore launch start stop pause finish proceed \
            return session work load update go"
        }
        "cv" => {
            "CV application portfolio website letter profile LinkedIn page document essay job school list \
            experience career interview"
        }
        _ => "",
    }
}

/// The -s form of a verb or noun: writes, teaches, studies.
pub(crate) fn with_s(word: &str) -> String {
    let ends = |e: &[&str]| e.iter().any(|e| word.ends_with(e));
    match word.strip_suffix('y') {
        Some(stem) if !ends(&["ay", "ey", "oy", "uy"]) => format!("{stem}ies"),
        _ if ends(&["ch", "sh", "s", "x", "o"]) => format!("{word}es"),
        _ => format!("{word}s"),
    }
}
