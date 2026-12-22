# redreed

Text-to-speech (TTS) models say "read" wrongly: "The agent read the file" comes out as "reed", and "a good read" as "red". redreed decides which one each "read" in a text is, from English grammar alone, and writes it as it is said, so any TTS model in front of which it runs says it rightly:

```
$ echo "The agent read the file; please read it read-only." | redreed
The agent red the file; please reed it reed-only.
```

On agent replies it says "read" rightly 88% of the time, against 84% for the homograph model inside [kale-tts-1-nano](https://huggingface.co/KaleComputer/kale-tts-1-nano) and 87% for [spaCy](https://spacy.io/)'s medium English tagger, with no model, no weights and no dependencies.

## How it decides

In order, each from English grammar:

1. Fixed forms: "read-only" and "read-write" are the base form (reed), and an adjective made of the participle, "well-read" or "much-read", is red.
2. The slot it is in: after have or be ("have read", "was read", "gets read") it is the participle; after to, a modal, do, let or please ("to read", "will read", "did you read") the base form; after a determiner with no object following ("a good read", "my read on it", "read positions") the noun.
3. Subject-verb agreement: with he, she, it or a singular noun, a bare "read" can only be past, since the present would be "reads": "The agent read the file" is red.
4. The base form a causative or mandative verb asks for: "let the test read", "suggested that Merton read".
5. The form of the verb it is joined to by and or or: "written and read by", "read or write".
6. For the cases left (I, you, we, they and plurals), the tense of its clause: its time words ("yesterday", "now"), its other verbs, and a subordinate clause's present ("until you read it").

The word lists are English's closed classes: pronouns, determiners, auxiliaries, prepositions, and the irregular verbs' past forms, participles and bases.

## Benchmarks

Each "read" is labelled red or reed, and a tool is right when it says the same. The benchmark sets:

| Set | Sentences | Labels | Public |
| --- | --- | --- | --- |
| [Wikipedia Homograph Data](https://github.com/google-research-datasets/WikipediaHomographData), "read" | 125 (13 in its eval split) | by people, Google Research | yes, `tests/data/wikipedia-read.tsv` |
| Everyday agent sentences | 13 | written for this | yes, `tests/data/everyday.tsv` |
| Agent replies, held out | 808 | where two language models agreed | no (private sessions) |
| Agent replies, hard | 92 | by hand | no |

| Tool | Wikipedia, all 125 | Wikipedia eval split (13) | Agent replies, held out (808) | Agent replies, hard (92) | Everyday (13) |
| --- | --- | --- | --- | --- | --- |
| redreed | 113 | 10 | 711 (88.0%) | 80 | 12 |
| spaCy en_core_web_md 3.8.0 | 105 | 9 | 705 (87.3%) | 61 | 11 |
| spaCy en_core_web_sm 3.8.0 | 107 | 10 | 687 (85.0%) | 58 | 11 |
| kale-tts-1-nano's frontend | trained on 112 of them | 11 | 677 (83.8%) | 34 | not run |

### How the benchmarks were made

The agent sentences are every sentence with "read" in about 6,800 coding-agent sessions' replies. Each was labelled by Qwen3.5 9B (run locally, asked for one sentence on the grammar before its answer) and by OpenAI's gpt-6-luna; only those both labelled the same were kept, 1,608, and on a hand-checked set the two agreeing were right 97% of the time. The rules were written against half of them (800) and the 92 hard ones, where kale and spaCy disagreed and each was labelled by hand; the other 808 were scored once the rules were done. The Wikipedia sentences' train split was used to add the rules Wikipedia's prose needs (reviews' "a fine read", subjunctives, names ending in s), which cost 4 of the 808 held-out agent sentences; its eval split's 13 sentences were seen in a failure list during that work, so its score is not a clean held-out result. spaCy counts as red where it tags "read" VBD or VBN. kale's tables were trained on the Wikipedia data's train split, so it is scored on the eval split alone.

Score the private sets, `sense<TAB>sentence` a line, with `cargo run --release --example score -- FILE`.

## Install

```
cargo install --git https://github.com/wakamex/redreed
```

It needs Rust 1.88 or later, and has no dependencies.

## Use

- Command line: `redreed` respells each line of standard input; `redreed --senses` prints each line's readings, one "red" or "reed" per "read". `redreed --spans` prints each "read" as its byte offsets in the line and its reading (`4 8 red`), a line out for each line in, for a program that respells the text itself, as [gear](https://github.com/wakamex/gear) does to keep track of where each spoken word came from.
- Rust: `redreed::respell(text)`, or `redreed::senses(text)` for each "read"'s place in bytes and its [`Sense`](src/lib.rs).
- C: link the static or shared library and call `char *redreed_respell(const char *text)`, then `redreed_free` on what it returns.

Respelled text suits a TTS model that reads letters, such as [Pocket TTS](https://github.com/kyutai-labs/pocket-tts), and one that works out sounds itself, such as kale-tts-1-nano, which says "red" and "reed" as written.

## Limits

- It decides "read" alone, in English; other homographs ("lead", "live", "record") are left as written.
- It is wrong on about one "read" in eight in agent replies. The cases left are mostly ones only meaning decides: "I read the diff once more and commit" (present, from the later "commit"), generic statements ("what we read"), and quoted speech whose tense the sentence around it sets.
- A sentence is judged from its own words; the sentence before it does not count.

## Development

```
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The tests score the public sets and fail when the score falls below its floor (80% on the Wikipedia sentences, 12 of 13 everyday sentences). A private set in `data/`, ignored by Git, is scored with the `score` example.

## License

redreed is under the MIT license in [LICENSE](LICENSE). `tests/data/wikipedia-read.tsv` holds the "read" sentences of Google Research's Wikipedia Homograph Data, under the Apache License 2.0 in [tests/data/WIKIPEDIA-HOMOGRAPH-LICENSE](tests/data/WIKIPEDIA-HOMOGRAPH-LICENSE), reformatted to one tab-separated line each.
