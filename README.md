# redreed

Text-to-speech (TTS) models say "read" wrongly: "The agent read the file" comes out as "reed", and "a good read" as "red". redreed decides which one each "read" in a text is, from English grammar alone, and writes it as it is said, so any TTS model in front of which it runs says it rightly:

```
$ echo "The agent read the file; please read it read-only." | redreed
The agent red the file; please reed it reed-only.
```

On 400 sentences from coding-agent sessions that no rule was written on, it says "read" rightly 90% of the time, against 80% for [misaki](https://github.com/hexgrad/misaki), the front end of the [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) TTS model, 79% for [spaCy](https://spacy.io/)'s medium English tagger and 78% for the homograph model inside [kale-tts-1-nano](https://huggingface.co/KaleComputer/kale-tts-1-nano), with no model, no weights and no dependencies. It takes about 5 microseconds a sentence on one desktop core.

With `--model` it also asks a small language model trained for this word, a file of 48 MB. On 6,573 newer sentences, all with a clear answer, it is then right 99.1% of the time, against 95.7% from grammar alone. A sentence then takes about 20 milliseconds on one core.

The same model also tells the two sounds of 38 other words apart, such as "live", "close", "record" and "resume", though it was not trained on them. In replies by Claude, kale-tts-1-nano picks the right sound for these words 86.3% of the time by itself and 96.9% after redreed.

## How it decides

It asks five questions, in order:

1. Is it part of a compound? "read-only" and "read-write" are reed, and an adjective made of the participle, "well-read" or "much-read", is red.
2. Does a small grammar word govern it? After to, a modal, had better, do, let or please it is the base form, reed: "to read", "will read", "did the teacher read it", "let the test read". After have or be it is the participle, red: "has read", "was read", "gets read".
3. Is it a noun? "A good read", "my read on it" and "read positions" are reed: a determiner comes before it and no object after it, or it describes the noun that follows.
4. Is it joined to another verb? Then it has that verb's form: "wrote it and read it" is red, "open it and read it" is reed. With nothing before it, it is an instruction, "Read the log", unless what follows makes it a participle, "Read literally, the rule bans both".
5. Otherwise it is a verb with a subject. After he, she, it or a singular noun a bare "read" can only be past, since the present would be "reads": "The agent read the file" is red. After I, you, we, they or a plural, the tense of its clause decides, from time words ("yesterday", "every day"), then a verb it is joined to, then the other verbs of the sentence. Where all that leaves it open after they or a plural, the sentence before decides.

The word lists are mostly English's closed classes: pronouns, determiners, auxiliaries, prepositions, conjunctions, common adverbs and the irregular verbs' forms.

## With a language model

`redreed --model FILE` asks a language model about each "read" too. The model is [DistilRoBERTa](https://huggingface.co/distilbert/distilroberta-base), which learned English by filling gaps in text, trained further on this one question. The "read" is hidden, and the model says how well the forms of 53 other verbs fit the gap: past forms such as "wrote" speak for red, base forms such as "write" for reed. Where one side is more than 2.7 times as likely as the other, the model's answer counts. Elsewhere the five questions decide.

The file is on [Hugging Face](https://huggingface.co/wakamex/redreed-distilroberta-gguf), with a list of the public text it was trained on:

```
curl -LO https://huggingface.co/wakamex/redreed-distilroberta-gguf/resolve/main/redreed-distilroberta-Q4_0.gguf
echo "A book read in childhood stays with you." | redreed --model redreed-distilroberta-Q4_0.gguf
```

This prints "A book red in childhood stays with you.", where the five questions alone say "reed".

`uv run tools/convert.py redreed-distilroberta-Q4_0.gguf`, with [uv](https://docs.astral.sh/uv/), makes the same file from the trained weights on that page. It rounds them to 4 bits, in the formats of [ggml](https://github.com/ggml-org/ggml) (GGUF and Q4_0).

### Other words said in two ways

With the model, redreed also respells words whose sound depends on whether they are a verb, a noun or an adjective:

```
$ echo "They live near the live music, and record every record." | redreed --model redreed-distilroberta-Q4_0.gguf
They liv near the lyve music, and recoard every rekord.
```

The word is hidden, as "read" is, and the model says whether general verbs, nouns or adjectives fit the gap better. The lists of about 40 each are the same for every word. Only "resume" has its own: words for going on, such as "restart", against words for a job application. Where neither side is 2.7 times as likely as the other, the word is left as written and the speech model decides.

The words are affect, close, compound, conflict, conflicts, construct, contract, discount, duplicate, duplicates, estimate, estimates, excuse, export, exports, extracts, import, imports, increases, live, lives, objects, present, presents, produce, produces, projects, record, records, refuse, reject, rejects, resume, resumes, separate, transform, use and uses. Their spellings are in [src/words.rs](src/words.rs). They were checked with kale-tts-1-nano, whose front end turns each into the sounds meant, the stress too, and with no other speech model.

"misread", "reread" and "proofread" are respelled as "read" is, without the model too: "mis-red" or "misreed".

redreed runs the model with code of its own, [src/model.rs](src/model.rs), so it still has no dependencies. Measured on an AMD Ryzen 5 3600XT, a desktop processor from 2020:

- Time: 24 ms for a sentence of the Wikipedia set below on one core (median; the slowest takes 35 ms). No text takes more than about 65 ms, because the model is given at most 32 pieces of words on each side of the gap. Several "read"s in a line are judged at the same time, so ten sentences in one line take 50 ms. Each of the other words takes as long as a "read".
- Start: 40 ms to load the file.
- Memory: 57 MB, and 67 MB while it judges ten sentences at once.
- Older processors: one without AVX2 takes about five times as long.
- A busy computer: on a 16-core server with more programs running than it has cores, 31 ms for a sentence and 49 ms for ten in one line (medians).

## Benchmarks

A tool is right when it gives the first "read" of a sentence the sense its label gives. Two held-out sets test sentences that were not looked at while the rules were written:

- Agent replies: 400 sentences with "read" from coding agents' replies, labelled by a language model. In 15 of them the sentence alone does not settle the sense, as in "I read it as a warning", so the table also gives scores without those.
- Swapped verbs: 7,751 sentences from the same kind of text in which a verb that shows its tense, such as "checked" or "write", is replaced by "read". The verb the author wrote is the label.

| Tool | Agent replies, all 400 | Agent replies, the 385 the sentence settles | Swapped verbs, 7,751 |
| --- | --- | --- | --- |
| redreed | 360 (90.0%) | 354 (91.9%) | 6,564 (84.7%) |
| redreed with its language model | 368 (92.0%) | 363 (94.3%) | 7,084 (91.4%) |
| redreed with the same model before its training for "read" | 376 (94.0%) | 367 (95.3%) | 7,046 (90.9%) |
| redreed's first version | 331 (82.8%) | 325 (84.4%) | 6,034 (77.8%) |
| RoBERTa base, a general language model, asked which verbs fit in place of "read" | 377 (94.2%) | 367 (95.3%) | 7,126 (91.9%) |
| Neural classifier, RoBERTa base, trained on the sentences the rules were written on | 371 (92.8%) | 363 (94.3%) | 7,161 (92.4%) |
| Neural classifier, ALBERT base, trained on the same sentences | 367 (91.8%) | 360 (93.5%) | 7,030 (90.7%) |
| Neural classifier, ALBERT base, trained as published | 361 (90.2%) | 351 (91.2%) | 6,410 (82.7%) |
| hyperbox, given the rules' answer | 364 (91.0%) | 356 (92.5%) | 6,788 (87.6%) |
| hyperbox | 359 (89.8%) | 352 (91.4%) | 6,707 (86.5%) |
| Linear model | 354 (88.5%) | 345 (89.6%) | 6,581 (84.9%) |
| misaki 0.9.4 | 319 (79.8%) | 312 (81.0%) | 6,259 (80.8%) |
| spaCy en_core_web_md 3.8.0 | 317 (79.2%) | 310 (80.5%) | 6,110 (78.8%) |
| kale-tts-1-nano's frontend | 310 (77.5%) | 301 (78.2%) | not run |
| spaCy en_core_web_sm 3.8.0 | 303 (75.8%) | 296 (76.9%) | 5,861 (75.6%) |
| [eSpeak NG](https://github.com/espeak-ng/espeak-ng) 1.52.0 | 290 (72.5%) | 281 (73.0%) | 4,915 (63.4%) |
| Always "reed" | 227 (56.8%) | 218 (56.6%) | 3,801 (49.0%) |
| [g2p_en](https://github.com/Kyubyong/g2p) 2.1.0 | 171 (42.8%) | 164 (42.6%) | 3,589 (46.3%) |

The language model's training was tested on newer agent replies: 6,573 sentences from 878 sessions of two coding agents, which no rule, training or choice had used. Each has a clear answer, because those that could go either way are left out:

| Tool | Claude Code, 2,182 | Codex, 4,391 | Both, 6,573 |
| --- | --- | --- | --- |
| redreed | 2,082 (95.4%) | 4,211 (95.9%) | 6,293 (95.7%) |
| redreed with its language model | 2,141 (98.1%) | 4,373 (99.6%) | 6,514 (99.1%) |
| redreed with the same model before its training for "read" | 2,127 (97.5%) | 4,331 (98.6%) | 6,458 (98.3%) |

The 38 other words were tested as kale-tts-1-nano's front end says them, by itself and after redreed. One set is replies by Claude, the other the test half of the [Wikipedia Homograph Data](https://github.com/google-research-datasets/WikipediaHomographData), where people labelled the words. The front end was trained on that data's other half:

| Words said rightly | Replies by Claude, 15,234 uses, estimated from 814 | Wikipedia Homograph Data, 240 sentences with 24 of the words |
| --- | --- | --- |
| kale-tts-1-nano's front end | 86.3% | 232 (96.7%) |
| kale-tts-1-nano's front end after redreed with its language model | 96.9% | 240 (100%) |

Two public sets are in this repository. The rules were written with both in view, so redreed's scores on them guard against mistakes in later changes and do not estimate its accuracy on new text:

| Tool | Wikipedia Homograph Data, its 125 "read" sentences, labelled by people | Everyday agent sentences, 13, written for this |
| --- | --- | --- |
| redreed | 118 | 13 |
| redreed with its language model | 120 | 13 |
| redreed with the same model before its training for "read" | 117 | 13 |
| redreed's first version | 113 | 12 |
| misaki 0.9.4 | 108 | 11 |
| spaCy en_core_web_md 3.8.0 | 105 | 11 |
| spaCy en_core_web_sm 3.8.0 | 107 | 11 |
| eSpeak NG 1.52.0 | 86 | 10 |
| g2p_en 2.1.0 | 40 | 2 |
| kale-tts-1-nano's frontend | trained on 112 of them, 11 of the other 13 | not run |

### How the benchmarks were made

The 400 agent replies were drawn at random, once the rules were final, from 2,052 sentences in 148 sessions that no development set had used, and scored once. Claude Opus 5.6 labelled each from the sentence alone, before any tool's answer was seen, and no person has checked the labels. The 15 open sentences count with the likelier sense. Sentences from one session resemble each other, so intervals come from resampling the 53 sessions behind the 400: redreed's 95% interval is 86% to 94%, and its lead is 6 to 15 points over misaki and 3 to 17 over spaCy's medium tagger.

The swapped sentences use 26 verbs, such as check, load, write and take. Scores are lower on them because the sentence often no longer shows the tense: "They take six seats" and "They took six seats" both become "They read six seats". Those verbs also describe nouns more often than "read" does: "the checked files" becomes "the read files", with the label red. Where "read" stands straight before its noun like that, it is red in 266 of 593 swapped sentences (45%) but in only 9 of 272 agent replies (3%). Without those 593 sentences redreed gets 86.9% of the swapped verbs right, misaki 82.3%, hyperbox 87.8% and the best neural classifier 93.7%.

The rules were written on about 2,600 other sentences with "read" from agent replies, 4,033 other swapped sentences and the public sets. Where the sentence settles the sense they are right on 98% of the first group and 92% of the held-out sample, so only the held-out scores say how they do on new text.

Two additions made later leave the 400 answers as they were. Each was tested once, on text it was not written on:

- Phrases such as "had better", "read as many as you can", "the more you read" and "Anna's read this" come from half of 1,200 everyday sentences from [Tatoeba](https://tatoeba.org/), labelled by the tense of their German and French translations. On the other 602 redreed gets 546 right (90.7%), three more than before, 575 (95.5%) with its language model, and misaki 466 (77.4%).
- The sentence before, used after they or a plural, was tested on 299,702 swapped verbs from 51,638 Wikipedia articles. It corrects 2,140 answers and spoils 462. On the 7,751 from agent sessions it corrects 14 and spoils 8, because agents change tense from one sentence to the next.

The language model corrects 245 of the rules' answers on the newer replies and spoils 24, a gain of 3.4 points (95% range 2.1 to 4.8). On the 400 replies it gains 2.0 (0.0 to 4.7) and on the swapped verbs 6.7 (5.7 to 7.7). The cut-off of 2.7 was chosen on the 400 before the training and matters little: anywhere from 1.6 to 7.4 it gets 98.7% to 99.1% of the newer replies right.

Its training alone is worth 0.9 points on the newer replies (0.4 to 1.2): 88 answers of the untrained model corrected and 32 spoiled. On the replies from Codex most of the corrected ones are the noun or a compound, such as "the current best read is" and "cache-read tokens". On the replies from Claude Code by themselves the gain could be chance, with 35 corrected and 21 spoiled (-0.3 to 1.5), and on the 400 older replies the training corrects 6 and spoils 14. The version tested was picked among several on 4,917 other agent replies.

Claude Opus 5.6 labelled the newer replies wherever the rules or one of six language models, trained and untrained, gave another answer than the rest, without seeing which said what. Everywhere else the common answer counts as right. Among 300 of those drawn at random, 294 had a clear answer, and it was the common one each time. Under 1% of each test set also stands in the training text, as stock phrases such as "Let me read the results."

The other words occur 15,567 times in 20,000 replies by Claude. Once the words and lists were final, 822 of these uses were drawn at random for each word and each pair of sounds before and after redreed, and each such group counts by its size. Groups whose sentences had all been used before, 333 uses, are left out. Claude Opus 5.6 labelled the 822 from the sentence alone, without seeing either sound, and 8 that could go either way are not counted. At 160 words a minute the front end says 6.2 of these words an hour wrongly by itself (95% range 5.7 to 6.8), and 1.4 after redreed (0.9 to 2.0). Where redreed changes the sound, in 1,808 uses, it is right 94.5% of the time. The words and lists were chosen on 3,957 other sentences and on the training half of the Wikipedia data, where the model is sure of 95% of the sentences and right on 98.6% of those. On the test half it is sure of 225 of the 240 and right on all of them. The rule that a word joined to itself is a noun, as in "close-to-close", came after the test on replies.

spaCy counts as red where it tags "read" as past tense or past participle (VBD or VBN). The other tools count by the vowel in the pronunciation they write. misaki uses spaCy's small tagger, and also says red for a present verb after I, you, we, they or a plural (VBP). eSpeak NG has a rule: red after a form of have, be or get, otherwise reed. g2p_en uses the tagger of [NLTK](https://www.nltk.org/) (3.8.1 here), and its table says reed for the past tense and red for everything else, so "He read it yesterday" comes out as "reed". kale's tables were trained on the Wikipedia data's train split.

The speed is `redreed --spans` on the 125 Wikipedia sentences repeated 400 times: 50,000 sentences in 0.24 seconds on one core of an AMD Ryzen 9 3950X.

The neural classifier rows are the best published method for words like this, by [Nicolis and Klimkov (2021)](https://www.isca-archive.org/ssw_2021/nicolis21_ssw.html): a language model's vector for "read" in its sentence, then logistic regression. As published it uses [ALBERT base](https://huggingface.co/albert/albert-base-v2) and learns from the 112 "read" sentences in the Wikipedia data's train split. The other two learned from 6,725 of the sentences the rules were written on, and cross-validation on those chose [RoBERTa base](https://huggingface.co/FacebookAI/roberta-base) over three other models. Each was scored once. The best one's lead over redreed is 6 to 9 points on the swapped verbs, but anywhere from 1 behind to 7 ahead on the agent replies. In PyTorch it takes about 90 ms a sentence on the same core.

The row above it uses the same RoBERTa base with no training for this word. The model learned English by filling gaps in text, so "read" is hidden and the model says how well other verbs fit there: red when past forms such as "wrote" fit better, reed when base forms such as "write" do. It is ahead of redreed by 0 to 9 points on the agent replies and 6 to 9 on the swapped verbs, and too close to call against the trained classifier on both. It takes about 125 ms a sentence.

[hyperbox](https://github.com/wakamex/hyperbox) (boosted trees, version 0.1.0 with default settings) and the linear model (logistic regression) use no language model. They learned from what redreed sees: the words near "read", their grammar classes and what the rest of the sentence holds. The table has them trained on 53,885 sentences, the same 6,725 and 47,160 more swapped verbs. From the 6,725 alone they get 352 and 347 of the agent replies. On those replies hyperbox and redreed are too close to call, whether hyperbox is given the rules' answer (2 points behind to 4 ahead) or not (3 behind to 3 ahead), and its model is 33 to 43 MB.

Score other sentences, `sense<TAB>sentence` a line after a header line, with `cargo run --release --example score -- FILE`.

## Install

```
cargo install --git https://github.com/wakamex/redreed
```

It needs Rust 1.88 or later, and has no dependencies.

## Use

- Command line: `redreed` respells each line of standard input; `redreed --senses` prints each line's new spellings alone, one "red" or "reed" per "read". `redreed --spans` prints each respelled word as its byte offsets in the line and what to write there (`4 8 red`), a line out for each line in, for a program that respells the text itself, as [gear](https://github.com/wakamex/gear) does to keep track of where each spoken word came from.
- Language model: `--model FILE` goes with each of these. Without the file, or with a damaged one, redreed says so and stops.
- Rust: `redreed::respell(text)`, or `redreed::spellings(text)` for each respelled word's place in bytes and what to write there. `redreed::Model::load(file)?` has the same two functions.
- C: link the static or shared library and call `char *redreed_respell(const char *text)`, then `redreed_free` on what it returns.

Respelled text suits a TTS model that reads letters, such as [Pocket TTS](https://github.com/kyutai-labs/pocket-tts), and one that works out sounds itself, such as kale-tts-1-nano, which says "red" and "reed" as written.

## Limits

- It is for English. Without the language model it decides "read" alone. With it, words that are said in two ways and are not in its list, such as "lead", "minute" and "content", are still left as written.
- Among the other words, "close" is most often wrong after redreed, mostly as the noun in "at the close".
- On the 400 agent replies it is wrong on one "read" in ten, and with the language model on one in 12. On the newer replies, where the answer is always clear, it is wrong on one in 23, and with the language model on one in 111. Of the rules' mistakes with a clear answer, the largest group is a participle right after a singular noun, "no page read so far", which looks like the noun in "a page read". Others are headings and table cells, and sentences whose tense only the context shows, such as "I read the report", which is correct English in both tenses.
- A sentence is judged from its own words, and after they or a plural also from the sentence before. After I, you and we the sentence before does not count, because in agent replies it misleads more often than it helps.

## Development

```
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

The tests score the public sets and fail when a score falls below its floor (90% on the Wikipedia sentences, 12 of 13 everyday sentences), or when any sentence of `tests/data/rules.tsv`, which has a short one for each thing the rules know, is wrong.

`REDREED_MODEL=FILE cargo test --release --locked` also checks the language model's code against [PyTorch](https://pytorch.org/): for each of the 125 Wikipedia sentences, its score is within 0.03 of the one in `tests/data/wikipedia-scores.txt`, which PyTorch gave for the same rounded weights. And it checks both sounds of each other word with the sentences in `tests/data/words.tsv`.

## License

redreed is under the MIT license in [LICENSE](LICENSE). The language model's file is not part of it. It is under the Apache License 2.0, as DistilRoBERTa is, and [its page](https://huggingface.co/wakamex/redreed-distilroberta-gguf) credits the text it was trained on. `tests/data/wikipedia-read.tsv` holds the "read" sentences of Google Research's Wikipedia Homograph Data, under the Apache License 2.0 in [tests/data/WIKIPEDIA-HOMOGRAPH-LICENSE](tests/data/WIKIPEDIA-HOMOGRAPH-LICENSE), reformatted to one tab-separated line each.
