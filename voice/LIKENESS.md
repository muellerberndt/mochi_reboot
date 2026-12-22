# When two utterances are one word

The measurement record of the likeness measures on the ear's 16-frame code, on recorded voices
and on the table of made-up words ([README.md](README.md#a-table-of-word-codes)). Its finding:
no measure on that code takes a speaker's repetitions of a short word for one word often enough
for a spoken command. [KEYS.md](KEYS.md) holds the proposal that answers it, a key at the ear's
own frame rate, with its measurements on the same recordings and the same table.

| part | numbers from |
|---|---|
| [Two rules](#two-rules) | both |
| [The measures](#the-measures) | |
| [Recorded voices](#recorded-voices) | `examples/clips.rs` and `check/voices.py` on the Speech Commands dataset |
| [The table of made-up words](#the-table-of-made-up-words) | `cargo run --release --example table -- <out_dir>` |
| [What was not measured](#what-was-not-measured) | |

## Two rules

A rule that gathers the utterances of one word needs a key for an utterance, a likeness of two
keys and a threshold. The nursery's repertoire is such a rule: every heard utterance joins the
trace it is like, or begins a trace of its own. Two rules on one key stand side by side in this
record: the nursery's rule, and the warped rule, which is the best rule measured on the
16-frame code.

```
key(code)  = the code, 16 frames of 13 bands, with each band's mean over the 16 frames and
             each frame's mean over its 13 bands taken out, at unit length

the nursery's rule:  like(a, b) = cosine(key(a), key(b)) >= 0.75
the warped rule:     like(a, b) = warped(key(a), key(b)) >= 0.8

d(i, j)    = the squared distance of frame i of one key and frame j of the other
c(0, 0)    = 2 d(0, 0)
c(i, j)    = min(c(i-1, j) + d(i, j), c(i, j-1) + d(i, j), c(i-1, j-1) + 2 d(i, j))
             for frames no more than 2 apart, |i - j| <= 2
warped     = 1 - c(15, 15) / 4
```

`key` is the nursery's `contract.keyed`. It takes nothing from a table, and a constant that a
voice or a microphone lays on a band goes out with the band's mean. `warped` is the likeness of
the two keys along the best path from their first frames to their last: a step in one key
counts the distance once, a step in both counts it twice. The straight path gives the cosine of
the two keys, so the warped likeness is never under the cosine. With a reach of 2 it takes 74
frame distances of 13 values, about 1000 multiplications, against 208 for a cosine. A trace is
the mean of the keys of its takes, brought to unit length when it is compared.

| | the warped rule | the nursery's rule: the cosine of the two keys at 0.75 |
|---|---|---|
| recorded voices, complete utterances of one speaker: two takes of one word called unlike / two different words called alike | 0.5000 / 0.0082 | 0.6818 / 0.0032 |
| ten short words (yes, no, up, go, on, off, stop, dog, cat, bed): two takes of one word called unlike | 0.540 | 0.696 |
| one take against a trace of one other take, among the traces of 14.6 words: taken for its own word / for another word | 0.489 / 0.043 | 0.298 / 0.030 |
| the same with two takes in each trace | 0.559 / 0.047 | 0.383 / 0.042 |
| a take of a word that has no trace, taken for one of 13.6 other words | 0.121 | 0.056 |
| a stream of 54 takes of 14.6 words: hearings in their word's largest trace / in a trace of another word | 0.647 / 0.078 | 0.532 / 0.045 |
| complete utterances and those an end of the clip cuts, together: two takes of one word called unlike / two different words called alike | 0.7085 / 0.0051 | 0.8431 / 0.0018 |
| there, one take against a trace of one other take, among the traces of 14 words: taken for its own word / for another word | 0.266 / 0.025 | 0.137 / 0.013 |
| there, four takes in each trace, their mean | 0.325 / 0.025 | 0.204 / 0.017 |
| there, four takes in each trace, the nearest counting | 0.512 / 0.022 | 0.343 / 0.018 |
| there, a stream of 75 takes of 14.0 words: hearings in their word's largest trace / in a trace of another word | 0.462 / 0.040 | 0.356 / 0.020 |
| one word said by two speakers: called unlike | 0.949 | 0.976 |
| the table of made-up words: two takes of one word called unlike / two different words called alike | 0.0777 / 0.0055 | 0.0879 / 0.0030 |
| the table's words of one syllable | 0.3242 / 0.0296 | 0.3269 / 0.0306 |
| 24 words of the table heard 960 times: hearings in their word's largest trace / in a trace of another word | 0.8978 / 0.0501 | 0.9129 / 0.0244 |
| a new word of the table is like one of 64 traces | 0.3230 | 0.1952 |

**What this ear gives a player.** Under the warped rule a speaker's two takes of a short word
are taken for one word in 46 of 100 pairs of complete utterances: 20 for "up", 24 for "bed", 38
for "go", 39 for "cat", 43 for "off", 45 for "no", 49 for "on", 51 for "dog", 68 for "stop" and
75 for "yes". Under the cosine at 0.75 it is 30 of 100, from 13 for "up" to 47 for "yes" and
"stop". With the utterances that an end of the clip cuts counted in, the warped rule takes 27
of 100 pairs of takes of a short word for one word and the cosine at 0.75 takes 15. A
repetition that is turned away begins a trace of its own: in a stream with four takes of each
word a word ends with about two traces. The share that goes to a wrong word is 4 of 100 takes
among 15 words. One word said by two people is taken for one word in 5 of 100 pairs: each voice
of a household gets traces of its own.

A spoken command needs about 85 of 100 repetitions taken. Neither rule reaches that, and the
cause lies in the code: its 16 frames are spread over whatever the ear cut, and the cuts of two
takes differ ([what makes two takes of one word
unlike](#what-makes-two-takes-of-one-word-unlike)). [KEYS.md](KEYS.md) measures a key at the
ear's own frame rate on the same takes: against two kept takes 79 of 100 repetitions are taken,
and 90 of 100 where the voice stands 26 dB over the room.

The threshold sets the trade. At 0.85 the warped likeness takes as many repetitions as the
cosine does at 0.75 (0.307 against 0.298 of the takes against a trace of one take) and sends
half as many to a wrong word (0.015 against 0.030). At 0.75 it takes 0.616 and sends 0.097 to a
wrong word, and a word with no trace is taken for another word in 0.285 of its takes.

## The measures

A measure is a key and a likeness. A key is the ear's code with a part taken out, at unit
length; the likeness is the cosine of two keys, or their warped likeness.

1. The code as it is.
2. A mean code taken out.
3. A running mean taken out: it starts at zero and moves 2 % of the way to each heard code. On
   the table alone.
4. Each band's mean over the utterance's 16 frames taken out. The nursery's `contract.adapted`.
5. A mean code taken out, and then each frame's level, the mean of the frame's 13 values.
6. Each band's mean over the 16 frames and each frame's level taken out. The nursery's
   `contract.keyed`. It uses no mean of other utterances.
7. A level for each band, 13 values, taken out, and then each frame's level. On recorded voices
   alone.

The mean code of measures 2 and 5 and the band levels of measure 7 come from one of three
places: the table (`mean_code` of `words.json`, and its mean over the frames for each band),
the speaker's own other utterances, or a mean that starts at the table's and moves a share of
the way to each utterance of the speaker in the order of the stream.

"Along a warped path, reach r" names the warped likeness of [the warped rule](#two-rules) with
frames paired no more than r apart. Where nothing is said the likeness is the cosine.

A trace of several takes is the mean of their keys. Two other traces were measured: the takes
themselves with the nearest counting, and the mean of the takes each laid on the trace first. A
take is laid on a trace by the path of their warped likeness: each frame of the trace gets the
mean of the frames of the take that the path pairs with it.

## Recorded voices

### The recordings

The Speech Commands dataset, version 0.02: P. Warden, "Speech Commands: A Dataset for
Limited-Vocabulary Speech Recognition", arXiv:1804.03209 (2018). It is published under the
Creative Commons Attribution 4.0 licence. The archive `speech_commands_v0.02.tar.gz` has the
SHA-256 `af14739ee7dc311471de98f5f9d2c9191b18aedfe957f4a6ff791c709868ff58`.

It holds 105,829 clips of one second by 2,618 speakers, each one word of 35, at 16 kHz and 16
bits, 28.8 hours in all. A file is named `<speaker>_nohash_<take>.wav` in the folder of its
word, so one speaker's takes of one word and that speaker's other words can be paired. A
speaker has about 5 takes of each of the 20 words the dataset calls core words (the digits,
yes, no, up, down, left, right, on, off, stop, go) and one or two of the others. "sit" is no
word of the dataset. Its folder of background noise is passed over.

Nothing of the dataset is in this repository: no sound and no codes. This file holds numbers
measured on it.

### How the clips were heard

The ear is this crate, built on the machine that held the dataset. The `table` example built
there writes `words.bin` and `words.json` with the SHA-256 of the files in `nursery/words/`, so
that build gives the codes of the table's 1280 takes bit for bit.

`examples/clips.rs` hears every clip in a stream of its own, in a room of its own: 3.5 s of
room, the clip, 0.6 s of room, pushed to `Ear::push` 160 samples at a time. The room is made of
the clip's quietest tenth of frames: grains of 400 samples under sine windows, half overlapped,
in a drawn order, with the clip's mean added. The ear has its 3 s of room before the clip
begins, and after the clip it has the 0.3 s of quiet that end an utterance.

| the ear heard the clip as | clips | share |
|---|---|---|
| `one`: one utterance that begins after the clip's first 3 frames and ends before its last 3 | 25,097 | 0.2371 |
| `edge`: one utterance that an end of the clip cuts or touches | 58,417 | 0.5520 |
| `none`: no utterance | 11,221 | 0.1060 |
| `several`: more than one utterance | 7,078 | 0.0669 |
| `silent`: one of the clip's quietest frames is digital silence, which no microphone gives | 4,016 | 0.0379 |

Every utterance's code was compared with the code of its span of the stream: of 91,689
utterances none differs by more than 1e-6, and the largest difference is 2.88e-8.

Of the clips heard as `one` or `edge`, 5,596 lie in a room within 1.5 nats of digital silence
(1,134 of them `one`) and are left out too. The utterances compared:

| | utterances | speakers | utterances a speaker, median | frames of an utterance: median (5 %, 95 %) | nats over its room: median (5 %, 95 %) |
|---|---|---|---|---|---|
| complete (`one`) | 23,963 | 1,901 | 8 | 58 (29, 85) | 6.0 (3.0, 9.8) |
| complete and cut by an end (`one` and `edge`) | 77,918 | 2,434 | 28 | 74 (31, 101) | 6.0 (3.0, 10.0) |

The complete utterances are the main population: a page's microphone gives a stream, and no
clip's end cuts a word there. They are the quarter of the clips with a word that lies clear of
both ends in a room the ear can tell from it, so they are the easier part of the recordings.
The clips an end cuts are given beside them as the harder part.

Two other ways to lay the clips into a stream were tried before and dropped. One stream a
speaker with the clips end to end: 81.4 % of the clips ran together with a neighbour (15.6 %
one utterance, 3.0 % none), since two words lie less than 0.3 s apart. Each clip alone with its
quietest stretch of 165 ms laid forwards and backwards as the room: 43.2 % one utterance,
42.4 % cut by an end, 12.9 % several, 1.5 % none, and the stretch often held a part of the
word.

### Two takes of one speaker

Pairs of utterances of one speaker: two takes of one word against two different words. The
1,403 speakers with 20 utterances or more of either kind give 11,343 pairs of takes of one word
and 336,955 pairs of two words among their complete utterances (every speaker: 1,611 speakers,
11,443 and 339,480 pairs, with the same shares to two places).

The level point is the threshold that gets as large a share of the pairs of one word wrong as
of the pairs of two words, with that share. "Order" is the chance that a pair of takes of one
word is more alike than a pair of two words. The last four columns give the threshold that
calls the given share of two words alike, and the share of takes of one word under it.

| measure | one word: 5 % | median | 95 % | two words: median | 95 % | 99 % | order | level point | two words alike in 0.05 | 0.02 | 0.01 | 0.005 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.216 | 0.871 | 0.976 | 0.637 | 0.889 | 0.933 | 0.777 | 0.755: 0.287 | 0.890, 0.553 | 0.919, 0.664 | 0.933, 0.731 | 0.945, 0.793 |
| 2, `mean_code` taken out | 0.234 | 0.853 | 0.972 | 0.599 | 0.871 | 0.925 | 0.784 | 0.723: 0.282 | 0.872, 0.552 | 0.908, 0.672 | 0.926, 0.747 | 0.939, 0.805 |
| 2 with the speaker's own mean code | -0.360 | 0.623 | 0.925 | 0.004 | 0.583 | 0.744 | 0.818 | 0.261: 0.253 | 0.584, 0.464 | 0.686, 0.570 | 0.745, 0.648 | 0.789, 0.716 |
| 2 with a mean from `mean_code` that moves 0.5 % a take | 0.091 | 0.812 | 0.962 | 0.496 | 0.825 | 0.893 | 0.790 | 0.645: 0.275 | 0.826, 0.527 | 0.870, 0.636 | 0.894, 0.711 | 0.913, 0.779 |
| 4, each band's mean taken out | 0.026 | 0.831 | 0.970 | 0.565 | 0.871 | 0.925 | 0.753 | 0.692: 0.307 | 0.871, 0.600 | 0.907, 0.714 | 0.926, 0.787 | 0.939, 0.839 |
| 5, `mean_code` and frame levels taken out | 0.518 | 0.853 | 0.966 | 0.609 | 0.839 | 0.891 | 0.859 | 0.739: 0.225 | 0.839, 0.451 | 0.873, 0.566 | 0.892, 0.645 | 0.907, 0.711 |
| 5 with the speaker's own mean code | -0.016 | 0.625 | 0.915 | -0.031 | 0.448 | 0.609 | 0.913 | 0.257: 0.168 | 0.448, 0.307 | 0.547, 0.409 | 0.609, 0.479 | 0.658, 0.550 |
| 5 with a mean from `mean_code` that moves 0.5 % a take | 0.387 | 0.804 | 0.954 | 0.478 | 0.778 | 0.849 | 0.863 | 0.645: 0.219 | 0.778, 0.442 | 0.824, 0.553 | 0.850, 0.627 | 0.871, 0.690 |
| 6, band means and frame levels taken out | -0.026 | 0.635 | 0.915 | 0.163 | 0.560 | 0.690 | 0.854 | 0.360: 0.222 | 0.561, 0.411 | 0.642, 0.512 | 0.690, 0.583 | 0.730, 0.648 |
| 7, the table's band levels and frame levels taken out | 0.514 | 0.853 | 0.966 | 0.603 | 0.837 | 0.891 | 0.859 | 0.736: 0.224 | 0.838, 0.453 | 0.872, 0.570 | 0.891, 0.645 | 0.906, 0.711 |
| 7 with the speaker's own band levels | 0.099 | 0.681 | 0.925 | 0.109 | 0.544 | 0.679 | 0.907 | 0.373: 0.174 | 0.544, 0.321 | 0.629, 0.425 | 0.679, 0.497 | 0.720, 0.563 |
| 7 with band levels that move 0.5 % a take | 0.409 | 0.808 | 0.956 | 0.490 | 0.780 | 0.851 | 0.867 | 0.653: 0.217 | 0.780, 0.434 | 0.826, 0.551 | 0.851, 0.621 | 0.871, 0.681 |
| 7 with band levels that move 2 % a take | 0.173 | 0.710 | 0.935 | 0.268 | 0.673 | 0.780 | 0.865 | 0.483: 0.219 | 0.673, 0.445 | 0.742, 0.561 | 0.781, 0.632 | 0.813, 0.699 |
| 7 with band levels that move 5 % a take | 0.081 | 0.663 | 0.919 | 0.157 | 0.587 | 0.718 | 0.880 | 0.392: 0.203 | 0.588, 0.398 | 0.671, 0.513 | 0.718, 0.592 | 0.757, 0.661 |
| 6 along a warped path, reach 1 | 0.250 | 0.768 | 0.933 | 0.351 | 0.675 | 0.770 | 0.886 | 0.538: 0.188 | 0.675, 0.334 | 0.736, 0.436 | 0.771, 0.506 | 0.801, 0.580 |
| 6 along a warped path, reach 2 | 0.411 | 0.800 | 0.935 | 0.435 | 0.710 | 0.792 | 0.909 | 0.614: 0.161 | 0.711, 0.287 | 0.763, 0.396 | 0.793, 0.479 | 0.818, 0.562 |
| 6 along a warped path, reach 3 | 0.492 | 0.810 | 0.935 | 0.480 | 0.724 | 0.798 | 0.922 | 0.646: 0.148 | 0.725, 0.263 | 0.772, 0.376 | 0.799, 0.462 | 0.823, 0.553 |
| 5 with the speaker's own mean code, along a warped path, reach 2 | 0.353 | 0.780 | 0.940 | 0.282 | 0.633 | 0.740 | 0.937 | 0.525: 0.139 | 0.633, 0.234 | 0.701, 0.328 | 0.740, 0.406 | 0.772, 0.479 |
| 7 with the speaker's own band levels, along a warped path, reach 2 | 0.458 | 0.827 | 0.948 | 0.395 | 0.708 | 0.794 | 0.937 | 0.622: 0.136 | 0.709, 0.231 | 0.763, 0.325 | 0.794, 0.400 | 0.820, 0.479 |
| 7 with band levels that move 2 % a take, along a warped path, reach 2 | 0.478 | 0.831 | 0.954 | 0.496 | 0.782 | 0.855 | 0.898 | 0.675: 0.182 | 0.783, 0.375 | 0.829, 0.496 | 0.855, 0.581 | 0.876, 0.659 |

Takes of one word called unlike / two different words called alike, at a threshold:

| measure | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.75 | 0.8 | 0.9 |
|---|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.0636 / 0.8646 | 0.0837 / 0.7951 | 0.1130 / 0.6957 | 0.1579 / 0.5611 | 0.2304 / 0.3897 | 0.2813 / 0.2947 | 0.3539 / 0.1978 | 0.5858 / 0.0375 |
| 2, `mean_code` taken out | 0.0629 / 0.8458 | 0.0881 / 0.7605 | 0.1214 / 0.6446 | 0.1787 / 0.4971 | 0.2561 / 0.3214 | 0.3136 / 0.2309 | 0.3909 / 0.1454 | 0.6407 / 0.0253 |
| 2 with the speaker's own mean code | 0.2729 / 0.2194 | 0.3259 / 0.1459 | 0.3916 / 0.0865 | 0.4795 / 0.0440 | 0.5844 / 0.0172 | 0.6551 / 0.0093 | 0.7352 / 0.0040 | 0.9178 / 0.0003 |
| 2 with a mean from `mean_code` that moves 0.5 % a take | 0.0947 / 0.7385 | 0.1290 / 0.6274 | 0.1764 / 0.4938 | 0.2373 / 0.3436 | 0.3287 / 0.1939 | 0.3938 / 0.1277 | 0.4755 / 0.0727 | 0.7301 / 0.0081 |
| 4, each band's mean taken out | 0.0999 / 0.7840 | 0.1302 / 0.6981 | 0.1699 / 0.5862 | 0.2262 / 0.4490 | 0.3146 / 0.2933 | 0.3720 / 0.2147 | 0.4479 / 0.1393 | 0.6896 / 0.0245 |
| 5, `mean_code` and frame levels taken out | 0.0090 / 0.8825 | 0.0209 / 0.8011 | 0.0450 / 0.6808 | 0.0872 / 0.5153 | 0.1741 / 0.3072 | 0.2411 / 0.1986 | 0.3414 / 0.1042 | 0.6802 / 0.0070 |
| 5 with the speaker's own mean code | 0.1978 / 0.1339 | 0.2677 / 0.0715 | 0.3598 / 0.0319 | 0.4681 / 0.0110 | 0.6130 / 0.0025 | 0.6914 / 0.0008 | 0.7839 / 0.0002 | 0.9361 / 0.0000 |
| 5 with a mean from `mean_code` that moves 0.5 % a take | 0.0285 / 0.7540 | 0.0542 / 0.6225 | 0.1012 / 0.4626 | 0.1727 / 0.2921 | 0.2920 / 0.1356 | 0.3822 / 0.0754 | 0.4917 / 0.0332 | 0.7853 / 0.0014 |
| 6, band means and frame levels taken out | 0.1806 / 0.2983 | 0.2502 / 0.1750 | 0.3429 / 0.0860 | 0.4534 / 0.0329 | 0.5985 / 0.0084 | 0.6824 / 0.0032 | 0.7764 / 0.0009 | 0.9339 / 0.0000 |
| 7, the table's band levels and frame levels taken out | 0.0093 / 0.8779 | 0.0222 / 0.7940 | 0.0463 / 0.6721 | 0.0896 / 0.5068 | 0.1788 / 0.3011 | 0.2469 / 0.1933 | 0.3455 / 0.1014 | 0.6847 / 0.0066 |
| 7 with the speaker's own band levels | 0.1305 / 0.2518 | 0.1922 / 0.1482 | 0.2753 / 0.0738 | 0.3846 / 0.0279 | 0.5317 / 0.0071 | 0.6162 / 0.0027 | 0.7151 / 0.0007 | 0.9187 / 0.0000 |
| 7 with band levels that move 0.5 % a take | 0.0235 / 0.7736 | 0.0462 / 0.6438 | 0.0898 / 0.4813 | 0.1593 / 0.3050 | 0.2805 / 0.1414 | 0.3672 / 0.0788 | 0.4827 / 0.0346 | 0.7827 / 0.0014 |
| 7 with band levels that move 2 % a take | 0.0950 / 0.4566 | 0.1549 / 0.3188 | 0.2332 / 0.1979 | 0.3431 / 0.1004 | 0.4862 / 0.0365 | 0.5745 / 0.0173 | 0.6731 / 0.0067 | 0.8897 / 0.0002 |
| 7 with band levels that move 5 % a take | 0.1398 / 0.3088 | 0.2093 / 0.1934 | 0.2953 / 0.1041 | 0.4146 / 0.0441 | 0.5576 / 0.0131 | 0.6478 / 0.0056 | 0.7458 / 0.0019 | 0.9241 / 0.0000 |
| 6 along a warped path, reach 1 | 0.0616 / 0.5885 | 0.0998 / 0.4116 | 0.1611 / 0.2432 | 0.2441 / 0.1130 | 0.3710 / 0.0353 | 0.4620 / 0.0155 | 0.5778 / 0.0051 | 0.8810 / 0.0001 |
| 6 along a warped path, reach 2 | 0.0257 / 0.7521 | 0.0465 / 0.5724 | 0.0875 / 0.3673 | 0.1485 / 0.1827 | 0.2693 / 0.0587 | 0.3657 / 0.0254 | 0.5001 / 0.0082 | 0.8701 / 0.0001 |
| 6 along a warped path, reach 3 | 0.0118 / 0.8453 | 0.0254 / 0.6775 | 0.0528 / 0.4547 | 0.1058 / 0.2305 | 0.2174 / 0.0732 | 0.3183 / 0.0310 | 0.4657 / 0.0096 | 0.8656 / 0.0002 |
| 5 with the speaker's own mean code, along a warped path, reach 2 | 0.0346 / 0.4702 | 0.0653 / 0.3054 | 0.1206 / 0.1672 | 0.2005 / 0.0713 | 0.3265 / 0.0202 | 0.4265 / 0.0081 | 0.5539 / 0.0023 | 0.8705 / 0.0000 |
| 7 with the speaker's own band levels, along a warped path, reach 2 | 0.0162 / 0.6593 | 0.0326 / 0.4921 | 0.0659 / 0.3168 | 0.1180 / 0.1627 | 0.2163 / 0.0561 | 0.2985 / 0.0255 | 0.4165 / 0.0086 | 0.8107 / 0.0001 |
| 7 with band levels that move 2 % a take, along a warped path, reach 2 | 0.0129 / 0.8053 | 0.0284 / 0.6669 | 0.0570 / 0.4922 | 0.1091 / 0.3064 | 0.2181 / 0.1430 | 0.3039 / 0.0807 | 0.4130 / 0.0367 | 0.7577 / 0.0017 |

- No measure parts a speaker's words well. The best cosine that needs nothing of the speaker,
  measure 6, gets 22 % of the pairs wrong at its level point of 0.36. At 0.75 it calls 68 % of
  the pairs of takes of one word unlike and 0.3 % of the pairs of two words alike.
- The two words of a pair lie as on the table: measure 6 at 0.75 calls 0.32 % of them alike
  here and 0.30 % there. The takes of one word do not: their median cosine is 0.635 here and
  0.921 on the table.
- With the table's `mean_code`, measures 2 and 5 leave what is the speaker's own in every key:
  two words of one speaker have a median cosine of 0.60 and 0.61, and measure 5 at 0.8 calls
  10 % of them alike. With the speaker's own mean code the median is -0.03 and measure 5 is the
  best cosine (17 % of the pairs wrong at its level point). A mean that moves 0.5 % a take from
  `mean_code` stays near `mean_code` over a speaker's utterances (22 % wrong), and the
  threshold that fits moves with it, from 0.74 to 0.26. The band levels of measure 7 do the
  same with 13 values in place of 208.
- The warped likeness of the keys of measure 6 gets 16 % of the pairs wrong at its level point
  with a reach of 2 (19 % with a reach of 1, 15 % with 3). At 0.8 it calls 50 % of the pairs of
  takes of one word unlike and 0.8 % of the pairs of two words alike. The cosine calls that
  share of two words alike at 0.70, where it calls 60 % of the takes of one word unlike.

Over the 119 speakers with 20 pairs of takes of one word or more, the cosine of the keys at
0.75 calls 0.63 / 0.76 / 0.84 of a speaker's pairs of one word unlike (lower quartile, median,
upper quartile) and the warped rule 0.39 / 0.54 / 0.69.

### By word

Takes of the word called unlike / another word of the speaker called alike to a take of it,
every speaker, the ten short words:

| word | pairs of one word | 1, at 0.9 | 2, at 0.7 | 4, at 0.65 | 5, at 0.8 | 6, at 0.75 | 6, at its level point 0.36 | 6 along a warped path (reach 2), at 0.8 |
|---|---|---|---|---|---|---|---|---|
| yes | 492 | 0.6463 / 0.0057 | 0.1545 / 0.3248 | 0.2073 / 0.3515 | 0.2012 / 0.1025 | 0.5285 / 0.0023 | 0.1565 / 0.1633 | 0.2541 / 0.0066 |
| no | 570 | 0.4263 / 0.0925 | 0.2263 / 0.4202 | 0.2123 / 0.4954 | 0.3719 / 0.1349 | 0.6825 / 0.0038 | 0.2333 / 0.2414 | 0.5456 / 0.0088 |
| up | 613 | 0.6362 / 0.0247 | 0.3214 / 0.2851 | 0.3475 / 0.3200 | 0.3214 / 0.1353 | 0.8711 / 0.0018 | 0.3344 / 0.2215 | 0.8042 / 0.0036 |
| go | 465 | 0.5484 / 0.0773 | 0.3011 / 0.4054 | 0.2602 / 0.4766 | 0.4344 / 0.1300 | 0.7570 / 0.0050 | 0.2559 / 0.2663 | 0.6215 / 0.0107 |
| on | 477 | 0.4759 / 0.0667 | 0.2642 / 0.3909 | 0.2537 / 0.4587 | 0.3417 / 0.1258 | 0.6981 / 0.0039 | 0.2159 / 0.2746 | 0.5136 / 0.0097 |
| off | 508 | 0.6339 / 0.0252 | 0.2559 / 0.3392 | 0.2835 / 0.3927 | 0.2795 / 0.1226 | 0.7165 / 0.0031 | 0.2382 / 0.2289 | 0.5748 / 0.0070 |
| stop | 472 | 0.7585 / 0.0094 | 0.3305 / 0.1759 | 0.3771 / 0.1835 | 0.2564 / 0.0918 | 0.5318 / 0.0064 | 0.1695 / 0.2030 | 0.3178 / 0.0169 |
| dog | 104 | 0.5673 / 0.0530 | 0.2308 / 0.3147 | 0.2019 / 0.3602 | 0.3558 / 0.1010 | 0.6442 / 0.0039 | 0.1250 / 0.2519 | 0.4904 / 0.0080 |
| cat | 114 | 0.6754 / 0.0057 | 0.2982 / 0.2717 | 0.3947 / 0.2995 | 0.3158 / 0.1120 | 0.7368 / 0.0008 | 0.2719 / 0.2209 | 0.6053 / 0.0021 |
| bed | 169 | 0.5089 / 0.0356 | 0.2249 / 0.3125 | 0.2544 / 0.3834 | 0.3254 / 0.1054 | 0.8166 / 0.0005 | 0.2544 / 0.2030 | 0.7574 / 0.0022 |

Every word, under the cosine of the two keys at 0.75 and under the warped rule:

| word | pairs of one word | 6, at 0.75 | 6 along a warped path (reach 2), at 0.8 |
|---|---|---|---|
| backward | 175 | 0.7886 / 0.0003 | 0.6343 / 0.0011 |
| bed | 169 | 0.8166 / 0.0005 | 0.7574 / 0.0022 |
| bird | 118 | 0.7119 / 0.0018 | 0.5593 / 0.0041 |
| cat | 114 | 0.7368 / 0.0008 | 0.6053 / 0.0021 |
| dog | 104 | 0.6442 / 0.0039 | 0.4904 / 0.0080 |
| down | 494 | 0.7065 / 0.0014 | 0.5445 / 0.0050 |
| eight | 514 | 0.7568 / 0.0016 | 0.6265 / 0.0036 |
| five | 495 | 0.7556 / 0.0030 | 0.5172 / 0.0083 |
| follow | 207 | 0.7729 / 0.0052 | 0.5362 / 0.0174 |
| forward | 156 | 0.7308 / 0.0047 | 0.4423 / 0.0171 |
| four | 407 | 0.6216 / 0.0067 | 0.3882 / 0.0177 |
| go | 465 | 0.7570 / 0.0050 | 0.6215 / 0.0107 |
| happy | 132 | 0.5076 / 0.0000 | 0.3030 / 0.0004 |
| house | 111 | 0.4234 / 0.0022 | 0.2613 / 0.0067 |
| learn | 168 | 0.8095 / 0.0031 | 0.6071 / 0.0086 |
| left | 473 | 0.7463 / 0.0020 | 0.5772 / 0.0064 |
| marvin | 84 | 0.5595 / 0.0012 | 0.3452 / 0.0030 |
| nine | 461 | 0.7310 / 0.0020 | 0.5792 / 0.0048 |
| no | 570 | 0.6825 / 0.0038 | 0.5456 / 0.0088 |
| off | 508 | 0.7165 / 0.0031 | 0.5748 / 0.0070 |
| on | 477 | 0.6981 / 0.0039 | 0.5136 / 0.0097 |
| one | 586 | 0.7048 / 0.0049 | 0.5068 / 0.0107 |
| right | 396 | 0.6591 / 0.0018 | 0.4949 / 0.0055 |
| seven | 403 | 0.5434 / 0.0083 | 0.2928 / 0.0214 |
| sheila | 95 | 0.2526 / 0.0072 | 0.1579 / 0.0155 |
| six | 428 | 0.6308 / 0.0013 | 0.3294 / 0.0041 |
| stop | 472 | 0.5318 / 0.0064 | 0.3178 / 0.0169 |
| three | 349 | 0.7364 / 0.0028 | 0.5530 / 0.0063 |
| tree | 113 | 0.4336 / 0.0032 | 0.2743 / 0.0082 |
| two | 442 | 0.6335 / 0.0042 | 0.4729 / 0.0091 |
| up | 613 | 0.8711 / 0.0018 | 0.8042 / 0.0036 |
| visual | 122 | 0.7377 / 0.0001 | 0.4426 / 0.0008 |
| wow | 134 | 0.5896 / 0.0018 | 0.3657 / 0.0043 |
| yes | 492 | 0.5285 / 0.0023 | 0.2541 / 0.0066 |
| zero | 396 | 0.6061 / 0.0033 | 0.4116 / 0.0087 |

### What makes two takes of one word unlike

Where the ear cut the two takes. The longer take of a pair of one word has 1.14 times the
frames of the shorter at the median, 1.30 at the upper quartile and 1.73 at 95 %, and the 16
frames of a code are spread over whatever the ear cut. The median cosine of two takes of one
word under measure 6, by that ratio and by how far the quieter take stands over its room:

| the longer take over the shorter | under 1.1 | 1.1 to 1.2 | 1.2 to 1.35 | 1.35 to 1.6 | over 1.6 |
|---|---|---|---|---|---|
| pairs of one word | 4,477 | 2,591 | 2,015 | 1,418 | 942 |
| median cosine, measure 6 | 0.755 | 0.678 | 0.567 | 0.433 | 0.249 |
| median cosine of two words | 0.174 | 0.172 | 0.165 | 0.151 | 0.133 |

| the quieter take stands over its room by | under 3 nats | 3 to 4.5 | 4.5 to 6 | 6 to 8 | 8 and more |
|---|---|---|---|---|---|
| pairs of one word | 542 | 1,939 | 3,172 | 3,906 | 1,884 |
| median cosine, measure 6 | 0.492 | 0.563 | 0.605 | 0.648 | 0.719 |
| median cosine of two words | 0.103 | 0.142 | 0.153 | 0.181 | 0.189 |

Among the pairs with lengths within 20 % and both takes 6 nats over the room (4,145 pairs of
one word, 87,574 of two words) measure 6 gets 15 % of the pairs wrong at its level point, the
cosine of two codes 23 % and measure 5 with `mean_code` 18 %. The median take of a word runs
from 46 frames ("up") to 70 ("forward", "visual").

Other keys on the same pairs, each as the share of pairs wrong at its level point (every
speaker; measure 6 as it is: 0.222). These were read once and are no part of `check/voices.py`.

| change to measure 6 | pairs wrong at the level point |
|---|---|
| the frames smoothed over time, weights 1-2-1 / 1-1-1 | 0.212 / 0.210 |
| the 16 frames pooled to 8 | 0.217 |
| each band over its spread | 0.215 |
| each frame at unit length | 0.223 |
| 8 / 6 cosine terms over the bands in place of the 13 bands | 0.225 / 0.230 |
| the two frames at each end at half weight | 0.234 |
| the differences of neighbouring frames added / alone | 0.242 / 0.306 |
| frame levels out alone, the band means kept | 0.242 |
| one key shifted against the other by up to 1 / 2 frames, the best counting | 0.183 / 0.161 |
| along a warped path, reach 1 / 2 / 3 | 0.189 / 0.161 / 0.148 |

### Clips an end cuts

The complete utterances and those an end of the clip cuts or touches, together: 77,918
utterances. The 1,667 speakers with 20 utterances or more give 74,272 pairs of takes of one
word and 2,317,798 pairs of two words.

| measure | one word: 5 % | median | 95 % | two words: median | 95 % | 99 % | order | level point | two words alike in 0.05 | 0.02 | 0.01 | 0.005 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes | -0.163 | 0.704 | 0.966 | 0.536 | 0.867 | 0.923 | 0.632 | 0.607: 0.413 | 0.868, 0.718 | 0.904, 0.790 | 0.923, 0.836 | 0.936, 0.871 |
| 2, `mean_code` taken out | -0.160 | 0.692 | 0.964 | 0.522 | 0.857 | 0.917 | 0.632 | 0.592: 0.414 | 0.858, 0.716 | 0.897, 0.793 | 0.917, 0.838 | 0.932, 0.875 |
| 2 with the speaker's own mean code | -0.577 | 0.325 | 0.901 | -0.029 | 0.631 | 0.792 | 0.667 | 0.107: 0.383 | 0.632, 0.701 | 0.737, 0.790 | 0.792, 0.843 | 0.833, 0.887 |
| 2 with a mean from `mean_code` that moves 0.5 % a take | -0.303 | 0.617 | 0.950 | 0.411 | 0.815 | 0.889 | 0.636 | 0.495: 0.410 | 0.815, 0.710 | 0.864, 0.787 | 0.889, 0.831 | 0.908, 0.868 |
| 4, each band's mean taken out | -0.410 | 0.633 | 0.958 | 0.458 | 0.849 | 0.913 | 0.614 | 0.529: 0.427 | 0.850, 0.740 | 0.892, 0.812 | 0.914, 0.857 | 0.929, 0.889 |
| 5, `mean_code` and frame levels taken out | 0.381 | 0.782 | 0.954 | 0.641 | 0.843 | 0.891 | 0.724 | 0.706: 0.344 | 0.843, 0.654 | 0.873, 0.737 | 0.891, 0.790 | 0.905, 0.830 |
| 5 with the speaker's own mean code | -0.203 | 0.359 | 0.869 | -0.035 | 0.395 | 0.560 | 0.802 | 0.110: 0.282 | 0.395, 0.533 | 0.498, 0.624 | 0.561, 0.681 | 0.614, 0.731 |
| 5 with a mean from `mean_code` that moves 0.5 % a take | 0.214 | 0.700 | 0.938 | 0.506 | 0.784 | 0.851 | 0.727 | 0.595: 0.340 | 0.784, 0.654 | 0.828, 0.742 | 0.852, 0.791 | 0.872, 0.830 |
| 6, band means and frame levels taken out | -0.247 | 0.377 | 0.873 | 0.097 | 0.512 | 0.653 | 0.704 | 0.195: 0.354 | 0.512, 0.617 | 0.600, 0.696 | 0.654, 0.749 | 0.698, 0.791 |
| 7, the table's band levels and frame levels taken out | 0.373 | 0.780 | 0.954 | 0.635 | 0.841 | 0.889 | 0.724 | 0.703: 0.344 | 0.841, 0.652 | 0.872, 0.738 | 0.890, 0.790 | 0.904, 0.829 |
| 7 with the speaker's own band levels | -0.145 | 0.435 | 0.887 | 0.065 | 0.492 | 0.639 | 0.781 | 0.204: 0.297 | 0.492, 0.552 | 0.583, 0.638 | 0.639, 0.695 | 0.684, 0.743 |
| 7 with band levels that move 0.5 % a take | 0.224 | 0.704 | 0.940 | 0.512 | 0.786 | 0.853 | 0.729 | 0.600: 0.339 | 0.786, 0.650 | 0.829, 0.738 | 0.853, 0.788 | 0.873, 0.828 |
| 7 with band levels that move 2 % a take | -0.051 | 0.538 | 0.907 | 0.254 | 0.679 | 0.788 | 0.729 | 0.380: 0.336 | 0.679, 0.669 | 0.749, 0.758 | 0.788, 0.808 | 0.819, 0.847 |
| 7 with band levels that move 5 % a take | -0.136 | 0.448 | 0.883 | 0.123 | 0.569 | 0.710 | 0.749 | 0.254: 0.322 | 0.570, 0.625 | 0.659, 0.719 | 0.711, 0.776 | 0.754, 0.824 |
| 6 along a warped path, reach 2 | 0.194 | 0.690 | 0.913 | 0.409 | 0.688 | 0.774 | 0.778 | 0.511: 0.290 | 0.688, 0.497 | 0.742, 0.587 | 0.774, 0.651 | 0.801, 0.711 |

| measure | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.75 | 0.8 | 0.9 |
|---|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.2324 / 0.7181 | 0.2824 / 0.6394 | 0.3401 / 0.5413 | 0.4082 / 0.4209 | 0.4953 / 0.2790 | 0.5481 / 0.2042 | 0.6107 / 0.1318 | 0.7810 / 0.0224 |
| 2, `mean_code` taken out | 0.2365 / 0.7099 | 0.2882 / 0.6268 | 0.3477 / 0.5257 | 0.4199 / 0.4030 | 0.5073 / 0.2604 | 0.5615 / 0.1863 | 0.6252 / 0.1162 | 0.7992 / 0.0179 |
| 4, each band's mean taken out | 0.3050 / 0.6310 | 0.3549 / 0.5523 | 0.4102 / 0.4573 | 0.4744 / 0.3449 | 0.5593 / 0.2199 | 0.6101 / 0.1571 | 0.6694 / 0.0985 | 0.8285 / 0.0156 |
| 5, `mean_code` and frame levels taken out | 0.0274 / 0.9237 | 0.0572 / 0.8561 | 0.1073 / 0.7469 | 0.1918 / 0.5832 | 0.3338 / 0.3585 | 0.4294 / 0.2334 | 0.5425 / 0.1202 | 0.8164 / 0.0063 |
| 5 with the speaker's own mean code | 0.4481 / 0.0984 | 0.5369 / 0.0479 | 0.6257 / 0.0194 | 0.7175 / 0.0060 | 0.8100 / 0.0012 | 0.8548 / 0.0004 | 0.8991 / 0.0001 | 0.9664 / 0.0000 |
| 6, band means and frame levels taken out | 0.4376 / 0.2170 | 0.5187 / 0.1194 | 0.6061 / 0.0554 | 0.6959 / 0.0199 | 0.7931 / 0.0047 | 0.8431 / 0.0018 | 0.8897 / 0.0005 | 0.9647 / 0.0000 |
| 7 with the speaker's own band levels | 0.3776 / 0.1866 | 0.4669 / 0.1015 | 0.5591 / 0.0462 | 0.6554 / 0.0163 | 0.7610 / 0.0037 | 0.8135 / 0.0014 | 0.8671 / 0.0004 | 0.9591 / 0.0000 |
| 6 along a warped path, reach 2 | 0.1163 / 0.7319 | 0.1953 / 0.5219 | 0.2788 / 0.3082 | 0.3805 / 0.1408 | 0.5162 / 0.0412 | 0.6036 / 0.0168 | 0.7085 / 0.0051 | 0.9317 / 0.0001 |

The ten short words, every speaker (2,309 speakers):

| word | pairs of one word | 1, at 0.9 | 2, at 0.7 | 4, at 0.65 | 5, at 0.8 | 6, at 0.75 | 6, at its level point 0.20 | 6 along a warped path (reach 2), at 0.8 |
|---|---|---|---|---|---|---|---|---|
| yes | 3499 | 0.7825 / 0.0040 | 0.4118 / 0.2586 | 0.4636 / 0.2643 | 0.3933 / 0.1094 | 0.7516 / 0.0009 | 0.2955 / 0.2595 | 0.5336 / 0.0028 |
| no | 3330 | 0.6955 / 0.0538 | 0.4787 / 0.3159 | 0.4574 / 0.3584 | 0.5712 / 0.1404 | 0.8637 / 0.0023 | 0.3634 / 0.3957 | 0.7559 / 0.0063 |
| up | 3082 | 0.8173 / 0.0122 | 0.5892 / 0.1986 | 0.6058 / 0.2100 | 0.5363 / 0.1350 | 0.9393 / 0.0008 | 0.4208 / 0.3527 | 0.9056 / 0.0022 |
| go | 3094 | 0.7699 / 0.0425 | 0.5346 / 0.3015 | 0.5149 / 0.3378 | 0.6060 / 0.1455 | 0.8946 / 0.0026 | 0.3665 / 0.4079 | 0.8193 / 0.0064 |
| on | 2990 | 0.7408 / 0.0415 | 0.5462 / 0.2954 | 0.5408 / 0.3265 | 0.5716 / 0.1425 | 0.8699 / 0.0024 | 0.3482 / 0.3865 | 0.7849 / 0.0058 |
| off | 2964 | 0.8161 / 0.0131 | 0.5493 / 0.2600 | 0.5739 / 0.2745 | 0.5074 / 0.1332 | 0.8775 / 0.0011 | 0.3957 / 0.3273 | 0.7790 / 0.0033 |
| stop | 3292 | 0.8606 / 0.0032 | 0.5592 / 0.1684 | 0.6012 / 0.1612 | 0.5018 / 0.1086 | 0.7634 / 0.0036 | 0.3311 / 0.3336 | 0.5744 / 0.0106 |
| dog | 484 | 0.7355 / 0.0319 | 0.4442 / 0.2801 | 0.4380 / 0.3091 | 0.5475 / 0.1224 | 0.8202 / 0.0021 | 0.2211 / 0.4217 | 0.7066 / 0.0052 |
| cat | 534 | 0.8052 / 0.0056 | 0.4906 / 0.2429 | 0.5487 / 0.2445 | 0.4120 / 0.1434 | 0.8427 / 0.0004 | 0.3427 / 0.3807 | 0.7154 / 0.0018 |
| bed | 558 | 0.6900 / 0.0228 | 0.4534 / 0.2634 | 0.4713 / 0.2932 | 0.4642 / 0.1501 | 0.8871 / 0.0006 | 0.3118 / 0.3619 | 0.8118 / 0.0020 |

Every measure parts these utterances worse. Measure 6 gets 35 % of the pairs wrong at its level
point (22 % among the complete utterances) and its warped likeness 29 % (16 %). The cosine at
0.75 calls 84 % of the pairs of takes of one word unlike and the warped rule 71 %. An utterance
that an end of the clip cuts lacks a part of the word, or begins and ends where the clip does,
and the 16 frames of two such takes fall on different parts of the word.

### Two speakers

One word said by two speakers against two different words by two speakers: 250 complete
utterances of each word drawn from the speakers with 20 utterances or more, 8,630 utterances,
1,059,500 pairs of one word and 36,121,955 pairs of two words (the warped likeness on a
twentieth of the pairs).

| measure | one word: 5 % | median | 95 % | two words: median | 95 % | 99 % | order | level point | two words alike in 0.05 | 0.02 | 0.01 | 0.005 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.036 | 0.629 | 0.867 | 0.502 | 0.794 | 0.859 | 0.641 | 0.564: 0.396 | 0.794, 0.829 | 0.837, 0.908 | 0.860, 0.942 | 0.879, 0.965 |
| 2, `mean_code` taken out | 0.004 | 0.581 | 0.847 | 0.440 | 0.762 | 0.841 | 0.643 | 0.508: 0.395 | 0.763, 0.824 | 0.813, 0.906 | 0.842, 0.944 | 0.864, 0.967 |
| 2 with the speaker's own mean code | -0.356 | 0.276 | 0.694 | 0.014 | 0.476 | 0.633 | 0.708 | 0.133: 0.344 | 0.476, 0.739 | 0.574, 0.849 | 0.634, 0.905 | 0.684, 0.943 |
| 2 with a mean from `mean_code` that moves 0.5 % a take | -0.065 | 0.540 | 0.825 | 0.379 | 0.724 | 0.812 | 0.653 | 0.455: 0.387 | 0.724, 0.804 | 0.780, 0.893 | 0.812, 0.935 | 0.837, 0.961 |
| 4, each band's mean taken out | -0.152 | 0.589 | 0.861 | 0.456 | 0.790 | 0.863 | 0.621 | 0.519: 0.408 | 0.791, 0.846 | 0.839, 0.921 | 0.864, 0.952 | 0.884, 0.972 |
| 5, `mean_code` and frame levels taken out | 0.155 | 0.585 | 0.829 | 0.435 | 0.726 | 0.798 | 0.686 | 0.510: 0.369 | 0.727, 0.789 | 0.773, 0.873 | 0.799, 0.914 | 0.821, 0.942 |
| 5 with the speaker's own mean code | -0.088 | 0.319 | 0.692 | -0.003 | 0.373 | 0.510 | 0.829 | 0.151: 0.254 | 0.373, 0.584 | 0.458, 0.710 | 0.511, 0.781 | 0.557, 0.836 |
| 5 with a mean from `mean_code` that moves 0.5 % a take | 0.109 | 0.532 | 0.808 | 0.359 | 0.673 | 0.760 | 0.706 | 0.444: 0.354 | 0.674, 0.762 | 0.728, 0.852 | 0.760, 0.897 | 0.785, 0.928 |
| 6, band means and frame levels taken out | -0.169 | 0.288 | 0.694 | 0.073 | 0.431 | 0.565 | 0.725 | 0.167: 0.338 | 0.432, 0.696 | 0.514, 0.796 | 0.566, 0.851 | 0.612, 0.893 |
| 7, the table's band levels and frame levels taken out | 0.147 | 0.581 | 0.827 | 0.431 | 0.724 | 0.798 | 0.686 | 0.506: 0.368 | 0.725, 0.789 | 0.771, 0.873 | 0.798, 0.914 | 0.819, 0.941 |
| 7 with the speaker's own band levels | -0.065 | 0.353 | 0.710 | 0.052 | 0.421 | 0.550 | 0.811 | 0.195: 0.269 | 0.421, 0.605 | 0.501, 0.726 | 0.550, 0.792 | 0.593, 0.845 |
| 7 with band levels that move 0.5 % a take | 0.107 | 0.528 | 0.806 | 0.357 | 0.671 | 0.756 | 0.705 | 0.441: 0.353 | 0.671, 0.761 | 0.726, 0.852 | 0.757, 0.896 | 0.783, 0.927 |
| 7 with band levels that move 2 % a take | -0.025 | 0.419 | 0.768 | 0.196 | 0.577 | 0.692 | 0.730 | 0.304: 0.335 | 0.577, 0.736 | 0.650, 0.833 | 0.692, 0.881 | 0.727, 0.916 |
| 7 with band levels that move 5 % a take | -0.087 | 0.355 | 0.732 | 0.093 | 0.486 | 0.623 | 0.764 | 0.218: 0.306 | 0.486, 0.694 | 0.572, 0.805 | 0.623, 0.860 | 0.666, 0.901 |
| 6 along a warped path, reach 2 | 0.188 | 0.538 | 0.802 | 0.351 | 0.611 | 0.702 | 0.758 | 0.434: 0.310 | 0.611, 0.644 | 0.666, 0.750 | 0.702, 0.817 | 0.732, 0.865 |

| measure | 0.3 | 0.4 | 0.5 | 0.6 | 0.7 | 0.75 | 0.8 | 0.9 |
|---|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.1457 / 0.7646 | 0.2137 / 0.6501 | 0.3123 / 0.5026 | 0.4506 / 0.3319 | 0.6340 / 0.1647 | 0.7383 / 0.0958 | 0.8409 / 0.0442 | 0.9832 / 0.0018 |
| 2, `mean_code` taken out | 0.1878 / 0.6954 | 0.2724 / 0.5608 | 0.3844 / 0.4050 | 0.5288 / 0.2450 | 0.7064 / 0.1088 | 0.8002 / 0.0595 | 0.8863 / 0.0261 | 0.9902 / 0.0010 |
| 4, each band's mean taken out | 0.2138 / 0.6885 | 0.2875 / 0.5746 | 0.3861 / 0.4365 | 0.5164 / 0.2850 | 0.6813 / 0.1437 | 0.7726 / 0.0864 | 0.8611 / 0.0427 | 0.9835 / 0.0024 |
| 5, `mean_code` and frame levels taken out | 0.1278 / 0.7062 | 0.2196 / 0.5571 | 0.3532 / 0.3842 | 0.5305 / 0.2113 | 0.7350 / 0.0753 | 0.8330 / 0.0329 | 0.9153 / 0.0097 | 0.9958 / 0.0000 |
| 5 with the speaker's own mean code | 0.4700 / 0.0940 | 0.6248 / 0.0379 | 0.7670 / 0.0116 | 0.8804 / 0.0023 | 0.9552 / 0.0002 | 0.9782 / 0.0000 | 0.9923 / 0.0000 | 0.9999 / 0.0000 |
| 6, band means and frame levels taken out | 0.5167 / 0.1537 | 0.6544 / 0.0677 | 0.7804 / 0.0235 | 0.8828 / 0.0060 | 0.9529 / 0.0009 | 0.9755 / 0.0002 | 0.9905 / 0.0000 | 0.9999 / 0.0000 |
| 6 along a warped path, reach 2 | 0.1349 / 0.6211 | 0.2588 / 0.3863 | 0.4267 / 0.1816 | 0.6219 / 0.0577 | 0.8129 / 0.0104 | 0.8905 / 0.0031 | 0.9490 / 0.0006 | 0.9989 / 0.0000 |

Two speakers' takes of one word have a median cosine of 0.29 under measure 6 (0.635 for one
speaker). At 0.75 the cosine calls 97.6 % of the pairs of one word unlike, and the warped rule
94.9 %. A speaker's own mean code helps most here: measure 5 with it gets 26 % of the pairs
wrong at its level point, against 34 % under measure 6.

### One take against traces

A take against the traces of a speaker's words: the 56 speakers who have 10 words or more with
3 complete takes or more (14.6 such words a speaker at the mean). Every word has a trace made
of other takes, and the take heard is left out of its own word's trace. The take is taken for
the word of the nearest trace when their likeness is at the threshold or more, and for a new
sound otherwise. Each cell: taken for its own word / for another word / and, with its own
word's trace away, taken for one of the other words all the same.

| rule | 1 take | 2 takes, the mean | 2 takes, the nearest | 2 takes, the mean, laid |
|---|---|---|---|---|
| 1, the cosine of two codes, at 0.9 | 0.364 / 0.177 / 0.319 | 0.436 / 0.172 / 0.365 | 0.529 / 0.156 / 0.402 |  |
| 2, `mean_code` taken out, at 0.7 | 0.519 / 0.431 / 0.889 | 0.606 / 0.357 / 0.898 | 0.671 / 0.305 / 0.921 |  |
| 4, each band's mean taken out, at 0.65 | 0.476 / 0.476 / 0.908 | 0.538 / 0.418 / 0.910 | 0.622 / 0.349 / 0.931 |  |
| 5, `mean_code` and frame levels taken out, at 0.7 | 0.645 / 0.288 / 0.825 | 0.750 / 0.214 / 0.866 | 0.768 / 0.200 / 0.876 |  |
| 5, `mean_code` and frame levels taken out, at 0.8 | 0.557 / 0.201 / 0.511 | 0.688 / 0.160 / 0.585 | 0.705 / 0.154 / 0.596 |  |
| 5 with the speaker's own mean code, at 0.4 | 0.648 / 0.230 / 0.617 | 0.749 / 0.177 / 0.651 | 0.783 / 0.176 / 0.748 |  |
| 5 with the speaker's own mean code, at 0.5 | 0.589 / 0.144 / 0.350 | 0.703 / 0.124 / 0.396 | 0.749 / 0.125 / 0.473 |  |
| 6, band means and frame levels taken out, no threshold | 0.611 / 0.389 / 1.000 | 0.705 / 0.295 / 1.000 | 0.742 / 0.258 / 1.000 |  |
| 6, band means and frame levels taken out, at 0.5 | 0.569 / 0.264 / 0.611 | 0.671 / 0.221 / 0.663 | 0.723 / 0.208 / 0.727 |  |
| 6, band means and frame levels taken out, at 0.6 | 0.506 / 0.157 / 0.339 | 0.601 / 0.149 / 0.402 | 0.673 / 0.142 / 0.436 |  |
| 6, band means and frame levels taken out, at 0.65 | 0.450 / 0.106 / 0.214 | 0.556 / 0.109 / 0.265 | 0.620 / 0.103 / 0.288 |  |
| 6, band means and frame levels taken out, at 0.7 | 0.386 / 0.062 / 0.120 | 0.477 / 0.073 / 0.155 | 0.550 / 0.065 / 0.173 |  |
| 6, band means and frame levels taken out, at 0.75 | 0.298 / 0.030 / 0.056 | 0.383 / 0.042 / 0.080 | 0.440 / 0.033 / 0.085 |  |
| 7 with the speaker's own band levels, at 0.5 | 0.637 / 0.226 / 0.598 | 0.741 / 0.174 / 0.640 | 0.780 / 0.164 / 0.699 |  |
| 7 with the speaker's own band levels, at 0.6 | 0.566 / 0.137 / 0.320 | 0.674 / 0.125 / 0.381 | 0.722 / 0.120 / 0.428 |  |
| 7 with band levels that move 5 % a take, at 0.5 | 0.575 / 0.275 / 0.611 | 0.682 / 0.222 / 0.666 | 0.717 / 0.224 / 0.739 |  |
| 7 with band levels that move 5 % a take, at 0.6 | 0.502 / 0.171 / 0.343 | 0.608 / 0.161 / 0.390 | 0.660 / 0.164 / 0.457 |  |
| 6 along a warped path, reach 2, no threshold | 0.754 / 0.246 / 1.000 | 0.815 / 0.185 / 1.000 | 0.849 / 0.151 / 1.000 | 0.820 / 0.180 / 1.000 |
| 6 along a warped path, reach 2, at 0.7 | 0.687 / 0.149 / 0.492 | 0.767 / 0.122 / 0.542 | 0.813 / 0.109 / 0.588 | 0.777 / 0.120 / 0.543 |
| 6 along a warped path, reach 2, at 0.75 | 0.616 / 0.097 / 0.285 | 0.690 / 0.083 / 0.320 | 0.754 / 0.076 / 0.363 | 0.715 / 0.086 / 0.335 |
| 6 along a warped path, reach 2, at 0.8 | 0.489 / 0.043 / 0.121 | 0.559 / 0.047 / 0.149 | 0.639 / 0.039 / 0.160 | 0.605 / 0.045 / 0.160 |
| 6 along a warped path, reach 2, at 0.85 | 0.307 / 0.015 / 0.031 | 0.360 / 0.019 / 0.048 | 0.430 / 0.013 / 0.048 | 0.426 / 0.018 / 0.052 |
| 6 along a warped path, reach 3, at 0.8 | 0.527 / 0.047 / 0.135 | 0.590 / 0.049 / 0.166 | 0.669 / 0.039 / 0.175 | 0.656 / 0.044 / 0.183 |
| 6 along a warped path, reach 3, at 0.85 | 0.325 / 0.017 / 0.036 | 0.376 / 0.021 / 0.054 | 0.445 / 0.015 / 0.054 | 0.456 / 0.020 / 0.059 |
| 7 with the speaker's own band levels, along a warped path, reach 2, at 0.8 | 0.574 / 0.047 / 0.138 | 0.647 / 0.049 / 0.169 | 0.731 / 0.039 / 0.192 | 0.685 / 0.048 / 0.171 |

The share of takes taken for their own word, by short word:

| rule, trace | yes | no | up | go | on | off | stop | dog | cat | bed | the ten | every word |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6, band means and frame levels taken out, at 0.75; 1 take | 0.49 | 0.21 | 0.11 | 0.22 | 0.32 | 0.34 | 0.50 |  |  |  | 0.311 | 0.298 |
| 6, band means and frame levels taken out, at 0.75; 2 takes, the mean | 0.54 | 0.34 | 0.20 | 0.27 | 0.49 | 0.36 | 0.57 |  |  |  | 0.392 | 0.383 |
| 6, band means and frame levels taken out, at 0.75; 2 takes, the nearest | 0.64 | 0.36 | 0.19 | 0.34 | 0.45 | 0.42 | 0.61 |  |  |  | 0.427 | 0.440 |
| 6, band means and frame levels taken out, at 0.7; 1 take | 0.57 | 0.33 | 0.17 | 0.29 | 0.47 | 0.41 | 0.55 |  |  |  | 0.397 | 0.386 |
| 6, band means and frame levels taken out, at 0.6; 1 take | 0.68 | 0.46 | 0.34 | 0.39 | 0.55 | 0.53 | 0.64 |  |  |  | 0.515 | 0.506 |
| 6 along a warped path, reach 2, at 0.85; 1 take | 0.66 | 0.20 | 0.07 | 0.15 | 0.29 | 0.28 | 0.57 |  |  |  | 0.319 | 0.307 |
| 6 along a warped path, reach 2, at 0.8; 1 take | 0.76 | 0.41 | 0.15 | 0.36 | 0.55 | 0.49 | 0.70 |  |  |  | 0.485 | 0.489 |
| 6 along a warped path, reach 2, at 0.8; 2 takes, the mean | 0.80 | 0.48 | 0.23 | 0.38 | 0.65 | 0.56 | 0.69 |  |  |  | 0.543 | 0.559 |
| 6 along a warped path, reach 2, at 0.8; 2 takes, the nearest | 0.86 | 0.53 | 0.24 | 0.55 | 0.71 | 0.62 | 0.81 |  |  |  | 0.615 | 0.639 |
| 6 along a warped path, reach 2, at 0.75; 1 take | 0.81 | 0.52 | 0.26 | 0.47 | 0.68 | 0.62 | 0.76 |  |  |  | 0.586 | 0.616 |

- Against a trace of one take the cosine at 0.75 takes 30 % of the takes for their own word and
  3.0 % for another; the warped rule takes 49 % and 4.3 %. A word with no trace is taken for
  one of the 13.6 other words in 5.6 % and 12 % of its takes. The cosine reaches 12 % at 0.70,
  where it takes 39 % for their own word.
- Two takes in a trace: their mean raises the share to 38 % (cosine at 0.75) and 56 % (the
  warped rule). The two takes kept, the nearest counting, give 44 % and 64 %, and the mean of
  the two laid on each other 61 % under the warped rule.
- With no threshold the nearest trace is the take's own word's in 61 % of the takes against
  traces of one take under the cosine and 75 % under the warped likeness, and in 85 % against
  two kept takes. The threshold turns away takes that a choice of the nearest among known words
  gets right.

With the utterances that an end cuts, 185 speakers have 10 words or more with 5 takes or more,
and a trace can hold 4 takes:

| rule | 1 take | 2 takes, the mean | 2 takes, the nearest | 2 takes, the mean, laid | 4 takes, the mean | 4 takes, the nearest | 4 takes, the mean, laid |
|---|---|---|---|---|---|---|---|
| 1, the cosine of two codes, at 0.9 | 0.187 / 0.136 / 0.197 | 0.191 / 0.137 / 0.205 | 0.294 / 0.144 / 0.260 |  | 0.222 / 0.126 / 0.213 | 0.423 / 0.135 / 0.324 |  |
| 2, `mean_code` taken out, at 0.7 | 0.307 / 0.539 / 0.802 | 0.327 / 0.509 / 0.795 | 0.435 / 0.474 / 0.869 |  | 0.368 / 0.463 / 0.791 | 0.562 / 0.384 / 0.909 |  |
| 4, each band's mean taken out, at 0.65 | 0.285 / 0.577 / 0.827 | 0.293 / 0.548 / 0.809 | 0.407 / 0.515 / 0.887 |  | 0.332 / 0.504 / 0.802 | 0.535 / 0.423 / 0.928 |  |
| 5, `mean_code` and frame levels taken out, at 0.7 | 0.413 / 0.421 / 0.768 | 0.507 / 0.371 / 0.822 | 0.540 / 0.343 / 0.821 |  | 0.586 / 0.317 / 0.851 | 0.662 / 0.254 / 0.854 |  |
| 5, `mean_code` and frame levels taken out, at 0.8 | 0.346 / 0.269 / 0.472 | 0.445 / 0.257 / 0.560 | 0.477 / 0.233 / 0.549 |  | 0.526 / 0.222 / 0.607 | 0.603 / 0.179 / 0.611 |  |
| 5 with the speaker's own mean code, at 0.4 | 0.407 / 0.241 / 0.429 | 0.488 / 0.203 / 0.443 | 0.552 / 0.242 / 0.581 |  | 0.561 / 0.171 / 0.469 | 0.681 / 0.213 / 0.716 |  |
| 5 with the speaker's own mean code, at 0.5 | 0.342 / 0.119 / 0.205 | 0.414 / 0.104 / 0.216 | 0.489 / 0.132 / 0.309 |  | 0.489 / 0.091 / 0.247 | 0.627 / 0.127 / 0.427 |  |
| 6, band means and frame levels taken out, at 0.5 | 0.330 / 0.228 / 0.386 | 0.386 / 0.219 / 0.420 | 0.468 / 0.222 / 0.497 |  | 0.450 / 0.193 / 0.454 | 0.603 / 0.187 / 0.591 |  |
| 6, band means and frame levels taken out, at 0.6 | 0.267 / 0.107 / 0.174 | 0.314 / 0.112 / 0.201 | 0.397 / 0.114 / 0.245 |  | 0.379 / 0.106 / 0.239 | 0.536 / 0.102 / 0.322 |  |
| 6, band means and frame levels taken out, at 0.65 | 0.230 / 0.066 / 0.105 | 0.270 / 0.070 / 0.121 | 0.350 / 0.070 / 0.152 |  | 0.329 / 0.067 / 0.148 | 0.488 / 0.068 / 0.209 |  |
| 6, band means and frame levels taken out, at 0.7 | 0.185 / 0.032 / 0.051 | 0.215 / 0.039 / 0.065 | 0.293 / 0.037 / 0.078 |  | 0.271 / 0.038 / 0.080 | 0.426 / 0.037 / 0.115 |  |
| 6, band means and frame levels taken out, at 0.75 | 0.137 / 0.013 / 0.018 | 0.159 / 0.016 / 0.025 | 0.226 / 0.016 / 0.030 |  | 0.204 / 0.017 / 0.035 | 0.343 / 0.018 / 0.049 |  |
| 7 with the speaker's own band levels, at 0.5 | 0.380 / 0.196 / 0.365 | 0.458 / 0.177 / 0.402 | 0.524 / 0.186 / 0.482 |  | 0.534 / 0.150 / 0.443 | 0.653 / 0.154 / 0.586 |  |
| 7 with the speaker's own band levels, at 0.6 | 0.309 / 0.091 / 0.159 | 0.378 / 0.088 / 0.183 | 0.448 / 0.094 / 0.233 |  | 0.454 / 0.076 / 0.218 | 0.583 / 0.083 / 0.317 |  |
| 7 with band levels that move 5 % a take, at 0.5 | 0.347 / 0.248 / 0.409 | 0.413 / 0.233 / 0.442 | 0.470 / 0.248 / 0.522 |  | 0.491 / 0.199 / 0.479 | 0.600 / 0.220 / 0.634 |  |
| 7 with band levels that move 5 % a take, at 0.6 | 0.281 / 0.142 / 0.219 | 0.335 / 0.136 / 0.231 | 0.399 / 0.147 / 0.287 |  | 0.413 / 0.110 / 0.247 | 0.535 / 0.138 / 0.375 |  |
| 6 along a warped path, reach 2, at 0.7 | 0.438 / 0.135 / 0.306 | 0.454 / 0.134 / 0.326 | 0.588 / 0.113 / 0.392 | 0.496 / 0.133 / 0.355 | 0.521 / 0.110 / 0.354 | 0.703 / 0.090 / 0.479 | 0.562 / 0.116 / 0.391 |
| 6 along a warped path, reach 2, at 0.75 | 0.364 / 0.068 / 0.152 | 0.373 / 0.066 / 0.163 | 0.506 / 0.061 / 0.207 | 0.429 / 0.069 / 0.184 | 0.443 / 0.060 / 0.194 | 0.630 / 0.051 / 0.268 | 0.500 / 0.065 / 0.218 |
| 6 along a warped path, reach 2, at 0.8 | 0.266 / 0.025 / 0.055 | 0.270 / 0.027 / 0.064 | 0.389 / 0.025 / 0.079 | 0.326 / 0.027 / 0.072 | 0.325 / 0.025 / 0.076 | 0.512 / 0.022 / 0.111 | 0.394 / 0.026 / 0.090 |
| 6 along a warped path, reach 2, at 0.85 | 0.156 / 0.004 / 0.009 | 0.158 / 0.006 / 0.013 | 0.243 / 0.006 / 0.016 | 0.208 / 0.007 / 0.016 | 0.193 / 0.007 / 0.017 | 0.342 / 0.007 / 0.024 | 0.260 / 0.007 / 0.021 |
| 6 along a warped path, reach 3, at 0.8 | 0.296 / 0.027 / 0.064 | 0.291 / 0.031 / 0.074 | 0.419 / 0.026 / 0.090 | 0.380 / 0.028 / 0.091 | 0.348 / 0.027 / 0.088 | 0.536 / 0.022 / 0.125 | 0.457 / 0.028 / 0.112 |
| 6 along a warped path, reach 3, at 0.85 | 0.169 / 0.005 / 0.010 | 0.169 / 0.007 / 0.014 | 0.258 / 0.006 / 0.018 | 0.240 / 0.007 / 0.018 | 0.204 / 0.007 / 0.020 | 0.357 / 0.007 / 0.027 | 0.303 / 0.007 / 0.027 |
| 7 with the speaker's own band levels, along a warped path, reach 2, at 0.8 | 0.313 / 0.025 / 0.057 | 0.333 / 0.027 / 0.063 | 0.449 / 0.026 / 0.084 | 0.383 / 0.029 / 0.075 | 0.401 / 0.023 / 0.076 | 0.572 / 0.022 / 0.121 | 0.454 / 0.027 / 0.094 |

| rule, trace | yes | no | up | go | on | off | stop | dog | cat | bed | the ten | every word |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6, band means and frame levels taken out, at 0.75; 1 take | 0.24 | 0.11 | 0.04 | 0.08 | 0.13 | 0.11 | 0.25 |  |  |  | 0.142 | 0.137 |
| 6, band means and frame levels taken out, at 0.75; 4 takes, the mean | 0.36 | 0.17 | 0.09 | 0.11 | 0.20 | 0.14 | 0.31 |  |  |  | 0.206 | 0.204 |
| 6, band means and frame levels taken out, at 0.75; 4 takes, the nearest | 0.53 | 0.30 | 0.15 | 0.22 | 0.33 | 0.31 | 0.50 |  |  |  | 0.344 | 0.343 |
| 6 along a warped path, reach 2, at 0.8; 1 take | 0.47 | 0.23 | 0.06 | 0.13 | 0.22 | 0.21 | 0.45 |  |  |  | 0.264 | 0.266 |
| 6 along a warped path, reach 2, at 0.8; 4 takes, the mean | 0.56 | 0.28 | 0.12 | 0.16 | 0.29 | 0.28 | 0.49 |  |  |  | 0.324 | 0.325 |
| 6 along a warped path, reach 2, at 0.8; 4 takes, the mean, laid | 0.61 | 0.35 | 0.16 | 0.22 | 0.35 | 0.36 | 0.57 |  |  |  | 0.386 | 0.394 |
| 6 along a warped path, reach 2, at 0.8; 4 takes, the nearest | 0.74 | 0.47 | 0.19 | 0.34 | 0.46 | 0.50 | 0.68 |  |  |  | 0.497 | 0.512 |

- Against a trace of one take the cosine at 0.75 takes 14 % of these takes for their own word
  and the warped rule 27 %.
- Four takes in a trace: their mean takes 20 % (the cosine at 0.75) and 33 % (the warped rule).
  The four takes kept, the nearest counting, take 34 % and 51 %. As few takes go to another
  word (1.8 % and 2.2 %), and more takes of a word with no trace are taken for another word
  (4.9 % against 3.5 %, and 11 % against 7.6 %). The mean of four takes laid on each other
  takes 39 % under the warped rule.
- A mean of four keys of one word reads little better than one take. The takes differ in where
  the ear cut them, and their mean blurs. Kept takes are the one change measured here that
  grows with the depth of a trace.

### The repertoire's rule on a stream of one speaker

The nursery's repertoire on the takes of one speaker. At each hearing every trace's depth fades
by 0.995; an utterance joins the nearest trace when their likeness is at the threshold or more
(the trace's depth grows by one and its key moves one over its depth of the way to the take's),
and begins a trace at depth one otherwise; of 64 traces the shallowest goes. A trace belongs to
the word most of its takes are of. Each cell: the traces a word ends with (1 is right) / the
share of words with no trace of their own / the share of hearings that joined a trace of
another word / the share of hearings in their word's largest trace.

Two streams of each speaker: every take of the speaker's words once, in mixed order, and 40
hearings a word with the take of each hearing drawn at random, so that the takes come again.
The complete utterances give 56 speakers with 10 words of 3 takes or more: 14.6 words a
speaker, 54 takes in the first stream and 584 hearings in the second. With the utterances that
an end cuts, 185 speakers have 10 words of 5 takes or more: 14.0 words and 75 takes, and the
second stream is run for 31 of them, 590 hearings.

| rule, trace | complete: every take once | complete: 40 hearings a word | with the cut ones: every take once | with the cut ones: 40 hearings a word |
|---|---|---|---|---|
| 1, the cosine of two codes, at 0.9; the mean | 1.73 / 0.126 / 0.247 / 0.506 | 1.73 / 0.128 / 0.235 / 0.538 | 3.19 / 0.029 / 0.173 / 0.375 | 3.62 / 0.025 / 0.157 / 0.401 |
| 2, `mean_code` taken out, at 0.7; the mean | 0.43 / 0.617 / 0.692 / 0.293 | 0.43 / 0.618 / 0.673 / 0.315 | 0.90 / 0.410 / 0.657 / 0.278 | 0.86 / 0.428 / 0.654 / 0.287 |
| 4, each band's mean taken out, at 0.65; the mean | 0.41 / 0.642 / 0.718 / 0.266 | 0.41 / 0.638 / 0.696 / 0.290 | 0.85 / 0.436 / 0.676 / 0.264 | 0.79 / 0.441 / 0.668 / 0.281 |
| 5, `mean_code` and frame levels taken out, at 0.8; the mean | 1.10 / 0.290 / 0.381 / 0.504 | 1.12 / 0.274 / 0.357 / 0.538 | 1.91 / 0.205 / 0.383 / 0.386 | 2.02 / 0.232 / 0.385 / 0.386 |
| 5 with the speaker's own mean code, at 0.5; the mean | 1.29 / 0.116 / 0.217 / 0.654 | 1.29 / 0.090 / 0.202 / 0.688 | 2.48 / 0.024 / 0.166 / 0.511 | 2.59 / 0.019 / 0.142 / 0.518 |
| 6, band means and frame levels taken out, at 0.6; the mean | 1.46 / 0.120 / 0.225 / 0.603 | 1.45 / 0.107 / 0.216 / 0.626 | 2.92 / 0.027 / 0.144 / 0.450 | 3.20 / 0.019 / 0.120 / 0.459 |
| 6, band means and frame levels taken out, at 0.65; the mean | 1.76 / 0.074 / 0.154 / 0.600 | 1.77 / 0.055 / 0.142 / 0.631 | 3.32 / 0.010 / 0.089 / 0.430 | 3.86 / 0.006 / 0.067 / 0.449 |
| 6, band means and frame levels taken out, at 0.7; the mean | 2.08 / 0.027 / 0.092 / 0.585 | 2.09 / 0.023 / 0.083 / 0.617 | 3.71 / 0.002 / 0.049 / 0.398 | 4.46 / 0.001 / 0.037 / 0.423 |
| 6, band means and frame levels taken out, at 0.75; the mean | 2.46 / 0.012 / 0.045 / 0.532 | 2.47 / 0.008 / 0.043 / 0.580 | 4.11 / 0.000 / 0.020 / 0.355 | 5.18 / 0.000 / 0.013 / 0.391 |
| 6, band means and frame levels taken out, at 0.7; the last 4 takes, the nearest | 2.07 / 0.034 / 0.096 / 0.581 | 2.14 / 0.013 / 0.067 / 0.624 | 3.70 / 0.002 / 0.048 / 0.402 | 4.51 / 0.000 / 0.035 / 0.421 |
| 6, band means and frame levels taken out, at 0.75; the last 4 takes, the nearest | 2.46 / 0.012 / 0.043 / 0.535 | 2.54 / 0.007 / 0.033 / 0.577 | 4.10 / 0.000 / 0.020 / 0.357 | 5.19 / 0.000 / 0.012 / 0.393 |
| 7 with the speaker's own band levels, at 0.5; the mean | 0.91 / 0.267 / 0.359 / 0.582 | 0.91 / 0.262 / 0.354 / 0.596 | 2.07 / 0.083 / 0.268 / 0.487 | 2.15 / 0.079 / 0.252 / 0.490 |
| 7 with band levels that move 5 % a take, at 0.6; the mean | 1.45 / 0.097 / 0.223 / 0.615 | 1.44 / 0.086 / 0.206 / 0.647 | 2.81 / 0.020 / 0.161 / 0.457 | 3.10 / 0.012 / 0.133 / 0.457 |
| 6 along a warped path, reach 2, at 0.75; the mean | 1.42 / 0.105 / 0.168 / 0.677 | 1.44 / 0.101 / 0.166 / 0.684 | 2.75 / 0.022 / 0.104 / 0.522 | 2.97 / 0.018 / 0.097 / 0.520 |
| 6 along a warped path, reach 2, at 0.8; the mean | 1.91 / 0.035 / 0.077 / 0.647 | 1.93 / 0.036 / 0.075 / 0.666 | 3.41 / 0.005 / 0.040 / 0.462 | 3.93 / 0.000 / 0.026 / 0.482 |
| 6 along a warped path, reach 2, at 0.85; the mean | 2.54 / 0.010 / 0.028 / 0.531 | 2.60 / 0.009 / 0.025 / 0.576 | 4.13 / 0.000 / 0.009 / 0.364 | 5.19 / 0.000 / 0.005 / 0.403 |
| 6 along a warped path, reach 2, at 0.8; the mean, laid | 1.92 / 0.039 / 0.081 / 0.641 | 1.91 / 0.037 / 0.077 / 0.667 | 3.38 / 0.004 / 0.040 / 0.469 | 3.84 / 0.005 / 0.029 / 0.485 |
| 6 along a warped path, reach 2, at 0.8; the last 4 takes, the nearest | 1.91 / 0.040 / 0.081 / 0.643 | 1.99 / 0.020 / 0.062 / 0.670 | 3.37 / 0.006 / 0.040 / 0.471 | 3.92 / 0.002 / 0.022 / 0.485 |
| 6 along a warped path, reach 2, at 0.85; the last 4 takes, the nearest | 2.56 / 0.005 / 0.023 / 0.532 | 2.65 / 0.003 / 0.020 / 0.571 | 4.12 / 0.000 / 0.008 / 0.367 | 5.19 / 0.000 / 0.003 / 0.406 |
| 6 along a warped path, reach 3, at 0.8; the mean | 1.82 / 0.048 / 0.087 / 0.662 | 1.85 / 0.045 / 0.081 / 0.678 | 3.31 / 0.007 / 0.043 / 0.479 | 3.78 / 0.001 / 0.028 / 0.496 |
| 6 along a warped path, reach 3, at 0.85; the mean | 2.50 / 0.014 / 0.031 / 0.541 | 2.56 / 0.009 / 0.025 / 0.583 | 4.08 / 0.001 / 0.009 / 0.372 | 5.09 / 0.000 / 0.005 / 0.410 |
| 7 with the speaker's own band levels, along a warped path, reach 2, at 0.8; the mean | 1.66 / 0.046 / 0.089 / 0.703 | 1.67 / 0.041 / 0.081 / 0.721 | 3.16 / 0.009 / 0.043 / 0.504 | 3.70 / 0.003 / 0.025 / 0.507 |

- Every complete take once: the cosine at 0.75 ends with 2.5 traces a word, 53 % of the
  hearings in their word's largest trace and 4.5 % in a trace of another word. The warped rule
  ends with 1.9 traces a word, 65 % and 7.8 %. The cosine at 0.70 gives 59 % and 9.2 %.
- A stream has 3.7 takes of a word, so the largest trace of a word cannot hold more than its
  few takes: a share of 65 % is two or three takes of four.
- Keeping the last 4 takes of a trace, the nearest counting, or laying each take on the trace
  before it joins the mean changes these streams by less than a point in most rows. The traces
  of a stream are shallow, and a word's several traces stand in for kept takes.
- With the speaker's own band levels (measure 7) the warped rule's likeness gives 70 % and
  8.9 %.
- With the utterances that an end cuts, a stream has 5.4 takes of a word. The cosine at 0.75
  ends with 4.1 traces a word, 36 % of the hearings in their word's largest trace and 2.0 % in
  a trace of another word; the warped rule with 3.4 traces a word, 46 % and 4.0 %.

## The table of made-up words

The numbers of `cargo run --release --example table`: 160 made-up words, 8 takes a word in one
synthesized voice, 4 clean and 4 in a room of steady noise
([README.md](README.md#a-table-of-word-codes)). All pairs of the table's takes: 4480 pairs of
takes of one word and 814,080 pairs of takes of two different words. The running mean of
measure 3 is read after 200 takes drawn at random from the table, where it lies 0.053 from
`mean_code`, and the pairs of 10 such streams are pooled.

| measure | one word, two takes: least | 5 % | median | two different words: median | 95 % | most |
|---|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.816 | 0.920 | 0.971 | 0.740 | 0.872 | 0.992 |
| 2, `mean_code` taken out | 0.258 | 0.672 | 0.889 | -0.017 | 0.453 | 0.974 |
| 3, a running mean taken out | 0.240 | 0.679 | 0.890 | -0.005 | 0.462 | 0.976 |
| 4, each band's mean taken out | 0.061 | 0.639 | 0.886 | 0.189 | 0.570 | 0.968 |
| 5, `mean_code` and frame levels taken out | 0.569 | 0.817 | 0.938 | -0.017 | 0.499 | 0.998 |
| 6, band means and frame levels taken out | -0.819 | 0.629 | 0.921 | 0.063 | 0.491 | 0.963 |
| 6 along a warped path, reach 2 | -0.553 | 0.730 | 0.937 | 0.336 | 0.654 | 0.967 |

The share of pairs at or above a threshold, takes of one word / two different words:

| measure | 0.6 | 0.7 | 0.8 | 0.9 |
|---|---|---|---|---|
| 1, the cosine of two codes | 1.0000 / 0.9012 | 1.0000 / 0.6588 | 1.0000 / 0.2452 | 0.9839 / 0.0191 |
| 2, `mean_code` taken out | 0.9821 / 0.0151 | 0.9299 / 0.0059 | 0.7748 / 0.0014 | 0.4538 / 0.0002 |
| 3, a running mean taken out | 0.9831 / 0.0160 | 0.9345 / 0.0061 | 0.7814 / 0.0015 | 0.4596 / 0.0002 |
| 4, each band's mean taken out | 0.9645 / 0.0367 | 0.9096 / 0.0108 | 0.7482 / 0.0023 | 0.4560 / 0.0002 |
| 5, `mean_code` and frame levels taken out | 0.9991 / 0.0234 | 0.9926 / 0.0108 | 0.9654 / 0.0040 | 0.7491 / 0.0007 |
| 6, band means and frame levels taken out | 0.9551 / 0.0191 | 0.9333 / 0.0060 | 0.8730 / 0.0013 | 0.6230 / 0.0001 |

Under measure 6 the shares at 0.75 are 0.9121 / 0.0030. Measures 1 to 3 put the pairs in nearly
the same order. A code is `mean_code` plus what is the word's own, so the cosine of two codes
is about 0.73 + 0.27 times the cosine with the mean taken out, and a threshold of one measure
has its twin in the other. Measures 4, 5 and 6 put the pairs in orders of their own. Each
measure at the threshold of its own that calls a given share of two different words alike (the
threshold, then the share of takes of one word under it):

| two different words called alike | 0.0200 | 0.0100 | 0.0059 | 0.0040 | 0.0020 |
|---|---|---|---|---|---|
| 1, the cosine of two codes | 0.899, 0.0156 | 0.916, 0.0379 | 0.927, 0.0754 | 0.934, 0.1118 | 0.945, 0.1900 |
| 2, `mean_code` taken out | 0.568, 0.0132 | 0.645, 0.0328 | 0.700, 0.0701 | 0.733, 0.1071 | 0.780, 0.1850 |
| 3, a running mean taken out | 0.575, 0.0128 | 0.650, 0.0333 | 0.703, 0.0684 | 0.736, 0.1048 | 0.783, 0.1823 |
| 4, each band's mean taken out | 0.653, 0.0574 | 0.706, 0.0971 | 0.741, 0.1411 | 0.767, 0.1821 | 0.808, 0.2712 |
| 5, `mean_code` and frame levels taken out | 0.619, 0.0013 | 0.710, 0.0087 | 0.766, 0.0158 | 0.800, 0.0346 | 0.849, 0.0920 |
| 6, band means and frame levels taken out | 0.596, 0.0431 | 0.658, 0.0563 | 0.701, 0.0670 | 0.730, 0.0761 | 0.777, 0.1062 |

At each of these shares measure 5 calls the fewest takes of one word unlike: a tenth to a half
of the share of measure 2, and about a third of the share of measure 4 or less. Measure 6 calls
fewer takes of one word unlike than measure 4 at every share, and fewer than measure 2 from the
share 0.0059 down.

**What a measure leaves of a code.** The length of a code with the measure's part taken out
(mean, least), by the syllables of the word:

| | 1 syllable (26 words) | 2 (56 words) | 3 (56 words) | 4 (22 words) | all |
|---|---|---|---|---|---|
| 2, `mean_code` taken out | 0.497, 0.289 | 0.505, 0.316 | 0.513, 0.324 | 0.538, 0.379 | 0.511, 0.289 |
| 4, each band's mean taken out | 0.364, 0.058 | 0.467, 0.188 | 0.516, 0.258 | 0.523, 0.367 | 0.475, 0.058 |
| 5, `mean_code` and frame levels taken out | 0.448, 0.266 | 0.456, 0.304 | 0.457, 0.277 | 0.474, 0.312 | 0.458, 0.266 |
| 6, band means and frame levels taken out | 0.227, 0.030 | 0.368, 0.079 | 0.425, 0.179 | 0.429, 0.258 | 0.373, 0.030 |

A band's mean over the utterance holds the level that a voice and a microphone lay on the band,
and with it the word's own level in that band. The code of a word of one syllable keeps 0.364
of its length without it on average, and 0.058 at the least. A frame's level tells how loud the
frame is against the rest of its utterance. Without it the codes of words of every length keep
about the same, 0.448 to 0.474 on average. With band means and frame levels both taken out a
word of one syllable keeps 0.227 of its length on average and 0.030 at the least.

The table's two kinds of take differ most in the levels of their frames. The mean code of the
clean takes and that of the takes in a room lie 0.200 from each other, and 0.083 with each
frame's level taken out. The first frame's level is 0.023 higher in the clean takes and the
last frame's 0.041, and every frame between lies 0.002 to 0.007 lower.

**By the kind of the two takes.** Takes of one word called unlike / two different words called
alike:

| measure, threshold | both clean | one clean, one in a room | both in a room |
|---|---|---|---|
| 1, at 0.927 | 0.0021 / 0.0082 | 0.1281 / 0.0030 | 0.0083 / 0.0094 |
| 2, at 0.7 | 0.0021 / 0.0089 | 0.1191 / 0.0030 | 0.0073 / 0.0086 |
| 4, at 0.65 | 0.0188 / 0.0136 | 0.0871 / 0.0079 | 0.0042 / 0.0537 |
| 5, at 0.8 | 0.0021 / 0.0052 | 0.0578 / 0.0035 | 0.0052 / 0.0040 |
| 6, at 0.75 | 0.0396 / 0.0036 | 0.1223 / 0.0025 | 0.0448 / 0.0035 |

One word as a clean take and as a take in a room: the least, the 5 % and the median cosine are
0.258 / 0.638 / 0.828 under measure 2, 0.112 / 0.584 / 0.821 under measure 4, 0.569 / 0.796 /
0.915 under measure 5 and -0.395 / 0.554 / 0.893 under measure 6. Under measure 2 at 0.7, 97 of
100 pairs of one word called unlike hold one clean take and one take in a room, and 95 of 100
under measure 5 at 0.8.

**By the syllables of the word.** Takes of one word called unlike / two different words of that
many syllables called alike:

| measure, threshold | 1 syllable | 2 | 3 | 4 |
|---|---|---|---|---|
| 1, at 0.927 | 0.0920 / 0.0675 | 0.0702 / 0.0143 | 0.0804 / 0.0056 | 0.0568 / 0.0002 |
| 2, at 0.7 | 0.0975 / 0.0658 | 0.0740 / 0.0137 | 0.0689 / 0.0063 | 0.0308 / 0.0002 |
| 4, at 0.65 | 0.1731 / 0.1929 | 0.0485 / 0.0563 | 0.0166 / 0.0312 | 0.0276 / 0.0123 |
| 5, at 0.8 | 0.0192 / 0.0577 | 0.0287 / 0.0076 | 0.0478 / 0.0014 | 0.0341 / 0.0000 |
| 6, at 0.75 | 0.3269 / 0.0306 | 0.0651 / 0.0106 | 0.0268 / 0.0057 | 0.0195 / 0.0010 |
| 6 along a warped path (reach 2), at 0.75 | 0.2679 / 0.0490 | 0.0370 / 0.0324 | 0.0057 / 0.0158 | 0.0000 / 0.0048 |
| 6 along a warped path (reach 2), at 0.8 | 0.3242 / 0.0296 | 0.0536 / 0.0141 | 0.0159 / 0.0049 | 0.0049 / 0.0003 |
| 6 along a warped path (reach 2), at 0.85 | 0.4286 / 0.0141 | 0.0989 / 0.0051 | 0.0510 / 0.0013 | 0.0195 / 0.0001 |

**A new word against the traces of other words.** A rule that keeps traces compares a new word
with every trace, so the share that counts is the chance to be like one of many. A trace here
is the mean of a word's 8 takes:

| a new word is like one of | 12 other traces | 64 other traces |
|---|---|---|
| 1, at 0.80 | 0.9011 | 0.9920 |
| 1, at 0.90 | 0.2333 | 0.6117 |
| 1, at 0.95 | 0.0197 | 0.1217 |
| 2, at 0.5 | 0.3619 | 0.8095 |
| 2, at 0.6 | 0.1822 | 0.5523 |
| 2, at 0.7 | 0.0839 | 0.2967 |
| 2, at 0.8 | 0.0217 | 0.1017 |
| 4, at 0.6 | 0.3498 | 0.7412 |
| 4, at 0.65 | 0.2277 | 0.5859 |
| 4, at 0.7 | 0.1292 | 0.4192 |
| 4, at 0.8 | 0.0328 | 0.1286 |
| 5, at 0.7 | 0.1250 | 0.4136 |
| 5, at 0.75 | 0.0869 | 0.2894 |
| 5, at 0.8 | 0.0536 | 0.1995 |
| 5, at 0.85 | 0.0281 | 0.1172 |
| 6, at 0.5 | 0.4148 | 0.8241 |
| 6, at 0.6 | 0.2130 | 0.5998 |
| 6, at 0.7 | 0.0773 | 0.3106 |
| 6, at 0.75 | 0.0455 | 0.1952 |
| 6 along a warped path (reach 2), at 0.75 | 0.1661 | 0.5334 |
| 6 along a warped path (reach 2), at 0.8 | 0.0731 | 0.3230 |
| 6 along a warped path (reach 2), at 0.85 | 0.0259 | 0.1263 |

Among the traces of all 160 words a take's nearest trace is another word's in 0.0078 of the
takes under measure 1, 0.0102 under measure 2, 0.0375 under measure 4, 0.0164 under measure 5,
0.0219 under measure 6 and 0.0273 under measure 6 along a warped path, where its own word's
trace is the mean of its other 7 takes.

**One word said again and again.** A word's takes come nearer to its trace as the trace gathers
takes. One word is said n times in a row and then once more, and the last take is compared with
the mean of the n. The share of last takes under the threshold:

| n | 1 | 2 | 3 | 5 | 10 | 20 | 50 | 100 |
|---|---|---|---|---|---|---|---|---|
| 2, under 0.6 | 0.0172 | 0.0039 | 0.0008 | 0.0008 | 0.0008 | 0.0000 | 0.0000 | 0.0000 |
| 2, under 0.7 | 0.0758 | 0.0273 | 0.0086 | 0.0031 | 0.0047 | 0.0039 | 0.0039 | 0.0039 |
| 2 with a mean from `mean_code` that moves 0.5 % a take, under 0.7 | 0.0719 | 0.0352 | 0.0188 | 0.0094 | 0.0062 | 0.0094 | 0.0242 | 0.1016 |
| 2 with a mean from `mean_code` that moves 2 % a take, under 0.7 | 0.0773 | 0.0320 | 0.0227 | 0.0188 | 0.0203 | 0.0578 | 0.5664 | 1.0000 |
| 4, under 0.65 | 0.0516 | 0.0242 | 0.0227 | 0.0078 | 0.0117 | 0.0125 | 0.0117 | 0.0109 |
| 5, under 0.8 | 0.0398 | 0.0078 | 0.0047 | 0.0023 | 0.0031 | 0.0023 | 0.0016 | 0.0023 |
| 5 with a mean from `mean_code` that moves 0.5 % a take, under 0.8 | 0.0367 | 0.0125 | 0.0078 | 0.0023 | 0.0039 | 0.0047 | 0.0164 | 0.0859 |
| 6, under 0.6 | 0.0422 | 0.0328 | 0.0281 | 0.0211 | 0.0203 | 0.0203 | 0.0211 | 0.0219 |
| 6, under 0.75 | 0.0859 | 0.0695 | 0.0563 | 0.0523 | 0.0406 | 0.0398 | 0.0391 | 0.0406 |

A mean that follows one word moves onto that word, and what is left of a take with that mean
taken out is the take's own noise. At 2 % a take the median cosine of the last take under
measure 2 falls from 0.92 after 3 takes to 0.67 after 50 and 0.29 after 100. Under measure 6
the median cosine of the last take to the trace is 0.922 after 1 take and 0.953 after 10 and
more.

**The repertoire's rule on a stream.** 12 words are heard 480 times, each hearing a take drawn
at random. At each hearing every trace's depth fades by 0.995. An utterance joins the nearest
trace when the two are alike: the trace's depth grows by one and the trace moves one over its
depth of the way to the take. Otherwise the utterance begins a trace of its own. A trace is
kept as the codes are, and the measure's part is taken out of the trace and of the utterance
for the comparison. Under measure 4 a trace is the mean of its takes with each band's mean
taken out, at unit length, and under measure 6 the mean of its takes' keys. A trace belongs to
the word most of its takes are of. Each cell gives the traces a word ends with (1 is right) /
the share of words that end with no trace of their own / the share of hearings that joined a
trace of another word / the share of hearings that joined their word's largest trace, as means
over 100 streams.

| rule | 12 words drawn from the table, in random order | 12 words drawn from the table, one after the other, 40 hearings each | the first 12 rows of `spread`, in random order |
|---|---|---|---|
| 1, at 0.8 | 0.41 / 0.5883 / 0.5618 / 0.4382 | 0.38 / 0.6158 / 0.6168 / 0.3832 | 0.46 / 0.5375 / 0.5174 / 0.4826 |
| 1, at 0.9 | 0.93 / 0.0958 / 0.0886 / 0.9035 | 0.93 / 0.0933 / 0.0965 / 0.8943 | 1.00 / 0.0000 / 0.0000 / 1.0000 |
| 1, at 0.93 | 1.12 / 0.0225 / 0.0280 / 0.9180 | 1.11 / 0.0242 / 0.0269 / 0.9202 | 1.07 / 0.0000 / 0.0000 / 0.9722 |
| 2, at 0.6 | 0.95 / 0.0708 / 0.0670 / 0.9251 | 0.96 / 0.0708 / 0.0733 / 0.9163 | 1.02 / 0.0000 / 0.0000 / 0.9929 |
| 2, at 0.7 | 1.11 / 0.0292 / 0.0314 / 0.9172 | 1.09 / 0.0383 / 0.0453 / 0.9081 | 1.12 / 0.0000 / 0.0000 / 0.9611 |
| 2, at 0.8 | 1.47 / 0.0058 / 0.0099 / 0.8201 | 1.43 / 0.0100 / 0.0144 / 0.8319 | 1.41 / 0.0000 / 0.0000 / 0.8617 |
| 2 with a mean from zero that moves 2 % a take, at 0.7 | 1.02 / 0.0758 / 0.1324 / 0.8397 | 1.21 / 0.0500 / 0.0717 / 0.8931 | 1.09 / 0.0000 / 0.0455 / 0.9362 |
| 2 with a mean from `mean_code` that moves 2 % a take, at 0.7 | 1.12 / 0.0258 / 0.0268 / 0.9202 | 1.28 / 0.0450 / 0.0758 / 0.8797 | 1.11 / 0.0000 / 0.0000 / 0.9626 |
| 2 with a mean from `mean_code` that moves 0.5 % a take, at 0.7 | 1.10 / 0.0233 / 0.0241 / 0.9276 | 1.08 / 0.0275 / 0.0314 / 0.9309 | 1.12 / 0.0000 / 0.0000 / 0.9615 |
| 4, at 0.6 | 0.94 / 0.1175 / 0.1226 / 0.8566 | 0.96 / 0.1100 / 0.1246 / 0.8536 | 1.00 / 0.0100 / 0.0089 / 0.9879 |
| 4, at 0.65 | 1.02 / 0.0692 / 0.0832 / 0.8863 | 1.02 / 0.0717 / 0.0875 / 0.8852 | 1.02 / 0.0000 / 0.0000 / 0.9913 |
| 4, at 0.7 | 1.15 / 0.0325 / 0.0498 / 0.8913 | 1.11 / 0.0350 / 0.0530 / 0.9011 | 1.05 / 0.0000 / 0.0000 / 0.9785 |
| 4, at 0.75 | 1.28 / 0.0108 / 0.0340 / 0.8676 | 1.27 / 0.0167 / 0.0301 / 0.8731 | 1.09 / 0.0000 / 0.0000 / 0.9626 |
| 5, at 0.7 | 0.97 / 0.0408 / 0.0365 / 0.9576 | 0.96 / 0.0525 / 0.0536 / 0.9418 | 1.02 / 0.0000 / 0.0000 / 0.9974 |
| 5, at 0.75 | 0.99 / 0.0333 / 0.0312 / 0.9612 | 0.99 / 0.0367 / 0.0373 / 0.9550 | 1.04 / 0.0000 / 0.0000 / 0.9945 |
| 5, at 0.8 | 1.04 / 0.0183 / 0.0168 / 0.9628 | 1.04 / 0.0242 / 0.0248 / 0.9529 | 1.08 / 0.0000 / 0.0000 / 0.9898 |
| 5, at 0.85 | 1.18 / 0.0083 / 0.0102 / 0.9302 | 1.18 / 0.0117 / 0.0136 / 0.9241 | 1.15 / 0.0000 / 0.0000 / 0.9667 |
| 5 with a mean from `mean_code` that moves 0.5 % a take, at 0.8 | 1.03 / 0.0192 / 0.0186 / 0.9642 | 1.03 / 0.0250 / 0.0263 / 0.9548 | 1.08 / 0.0000 / 0.0000 / 0.9891 |
| 6, at 0.5 | 0.89 / 0.1800 / 0.1691 / 0.8130 | 0.92 / 0.1767 / 0.1807 / 0.8007 | 0.92 / 0.0842 / 0.0779 / 0.9221 |
| 6, at 0.6 | 1.04 / 0.0892 / 0.0833 / 0.8877 | 1.07 / 0.0858 / 0.0876 / 0.8784 | 1.00 / 0.0000 / 0.0000 / 1.0000 |
| 6, at 0.7 | 1.21 / 0.0350 / 0.0327 / 0.9205 | 1.16 / 0.0233 / 0.0244 / 0.9355 | 1.02 / 0.0000 / 0.0000 / 0.9971 |
| 6, at 0.75 | 1.29 / 0.0183 / 0.0178 / 0.9188 | 1.28 / 0.0158 / 0.0165 / 0.9247 | 1.05 / 0.0000 / 0.0000 / 0.9912 |
| 6, at 0.8 | 1.34 / 0.0058 / 0.0078 / 0.9151 | 1.42 / 0.0092 / 0.0099 / 0.9055 | 1.13 / 0.0000 / 0.0000 / 0.9692 |

24 words drawn from the table and heard 960 times in random order, as means over 50 streams:

| rule | traces a word | words with no trace of their own | hearings in a trace of another word | hearings in their word's largest trace |
|---|---|---|---|---|
| 1, at 0.8 | 0.27 | 0.7275 | 0.7068 | 0.2933 |
| 1, at 0.93 | 1.10 | 0.0425 | 0.0429 | 0.9012 |
| 2, at 0.7 | 1.06 | 0.0542 | 0.0620 | 0.8987 |
| 4, at 0.65 | 0.96 | 0.1283 | 0.1538 | 0.8170 |
| 5, at 0.75 | 0.95 | 0.0800 | 0.0743 | 0.9162 |
| 5, at 0.8 | 1.01 | 0.0358 | 0.0331 | 0.9499 |
| 5, at 0.85 | 1.13 | 0.0308 | 0.0311 | 0.9175 |
| 6, at 0.5 | 0.79 | 0.2967 | 0.2829 | 0.6980 |
| 6, at 0.6 | 0.98 | 0.1558 | 0.1494 | 0.8217 |
| 6, at 0.7 | 1.15 | 0.0558 | 0.0551 | 0.8995 |
| 6, at 0.75 | 1.29 | 0.0225 | 0.0244 | 0.9129 |
| 6, at 0.8 | 1.42 | 0.0092 | 0.0109 | 0.8997 |
| 6 along a warped path (reach 2), at 0.75 | 1.08 | 0.1042 | 0.1026 | 0.8590 |
| 6 along a warped path (reach 2), at 0.8 | 1.21 | 0.0467 | 0.0501 | 0.8978 |
| 6 along a warped path (reach 2), at 0.85 | 1.42 | 0.0092 | 0.0121 | 0.9044 |

The count of traces does not tell words that run together from words that fall apart. Measure 4
at 0.65 ends with 0.96 traces a word, and 13 % of the 24 words have no trace of their own.

**Words that lie apart.** `spread` lists the rows farthest first. Its first row is the word
whose nearest other word lies farthest, and each next row is the word whose nearest word among
the rows before it lies farthest. The likeness of two words in this order is the cosine of
their traces with `mean_code` taken out; each measure's rows are read under that measure. A
take counts as like another word when its cosine to that word's trace is at the threshold or
more.

| measure, threshold | n | the first n rows of `spread`: largest cosine of two traces | largest cosine of a take to another word's trace | takes like another word | n rows drawn at random: draws with a take like another word | takes like another word |
|---|---|---|---|---|---|---|
| 2, at 0.7 | 12 | 0.221 | 0.304 | 0.0000 | 0.560 | 0.0706 |
| 2, at 0.7 | 20 | 0.298 | 0.370 | 0.0000 | 0.865 | 0.1202 |
| 2, at 0.7 | 40 | 0.445 | 0.503 | 0.0000 | 1.000 | 0.2096 |
| 2, at 0.7 | 80 | 0.603 | 0.667 | 0.0000 | 1.000 | 0.3382 |
| 2, at 0.7 | 160 | 0.967 | 0.961 | 0.4953 | 1.000 | 0.4953 |
| 4, at 0.65 | 12 | 0.562 | 0.590 | 0.0000 | 0.940 | 0.2095 |
| 4, at 0.65 | 20 | 0.574 | 0.623 | 0.0000 | 1.000 | 0.2915 |
| 4, at 0.65 | 40 | 0.629 | 0.704 | 0.0219 | 1.000 | 0.4650 |
| 4, at 0.65 | 80 | 0.917 | 0.841 | 0.3594 | 1.000 | 0.6299 |
| 4, at 0.65 | 160 | 0.951 | 0.942 | 0.7555 | 1.000 | 0.7555 |
| 5, at 0.8 | 12 | 0.224 | 0.310 | 0.0000 | 0.340 | 0.0466 |
| 5, at 0.8 | 20 | 0.387 | 0.445 | 0.0000 | 0.740 | 0.0838 |
| 5, at 0.8 | 40 | 0.624 | 0.663 | 0.0000 | 0.985 | 0.1343 |
| 5, at 0.8 | 80 | 0.899 | 0.916 | 0.0266 | 1.000 | 0.2303 |
| 5, at 0.8 | 160 | 0.998 | 0.995 | 0.3305 | 1.000 | 0.3305 |
| 6, at 0.75 | 12 | 0.559 | 0.582 | 0.0000 | 0.375 | 0.0434 |
| 6, at 0.75 | 20 | 0.559 | 0.582 | 0.0000 | 0.690 | 0.0562 |
| 6, at 0.75 | 40 | 0.619 | 0.669 | 0.0000 | 0.995 | 0.1248 |
| 6, at 0.75 | 80 | 0.835 | 0.861 | 0.0328 | 1.000 | 0.2270 |
| 6, at 0.75 | 160 | 0.935 | 0.951 | 0.3625 | 1.000 | 0.3625 |

Among the first 40 rows of `spread` no take is like another word under measure 2, under measure
5 or under measure 6, and among the first 20 rows none is under measure 4. In the whole table
97 of the 160 words have the trace of another word at 0.7 or more under measure 2 (142 at 0.6,
46 at 0.8). The nearest words by that cosine: ti / !i 0.967, a / rra 0.963, !i / ki 0.948, yidi
/ i 0.939, ba / a 0.931, go / bo 0.914, fala / fada 0.913, ti / ki 0.908. The first 20 rows of
`spread`: dobiwoshu, gegama, shi!e, yabuke, soyo, besu, mesomoti, wuifo, le, bonase, kabeu, ku,
feseti, duponu, potine, fokokeke, tewiya, yumegado, yutolerra, mipu.

**Voices the table does not hold.** The table's first 40 words, 4 clean takes each, in a deeper
and a higher voice and in the table's voice through a microphone that lifts or lowers the sound
under 1 kHz. Each cell gives the takes of one word called unlike / two different words called
alike, among the takes of that voice. A mean that follows is read after 200 takes of the voice,
over 10 streams. The second column is the distance of the voice's mean code from the mean code
of the table's voice on the same words.

| voice | its mean code lies | 1, at 0.927 | 2, at 0.7 | 2 with a mean from `mean_code` that moves 0.5 % a take | 2 with a mean from zero that moves 2 % a take | 2 with the voice's own mean code | 4, at 0.65 |
|---|---|---|---|---|---|---|---|
| the table's voice, new takes | 0.000 | 0.0000 / 0.0054 | 0.0000 / 0.0126 | 0.0000 / 0.0099 | 0.0017 / 0.0096 | 0.0042 / 0.0091 | 0.0000 / 0.0127 |
| a deeper voice: 125 Hz, formants times 0.88 | 0.126 | 0.0000 / 0.0054 | 0.0000 / 0.0146 | 0.0000 / 0.0101 | 0.0000 / 0.0080 | 0.0000 / 0.0081 | 0.0000 / 0.0120 |
| a higher voice: 260 Hz, formants times 1.14 | 0.106 | 0.0000 / 0.0034 | 0.0000 / 0.0094 | 0.0000 / 0.0078 | 0.0000 / 0.0082 | 0.0000 / 0.0079 | 0.0042 / 0.0139 |
| the table's voice, 6 dB more under 1 kHz | 0.060 | 0.0042 / 0.0101 | 0.0000 / 0.0124 | 0.0000 / 0.0088 | 0.0017 / 0.0096 | 0.0000 / 0.0076 | 0.0042 / 0.0123 |
| the table's voice, 6 dB less under 1 kHz | 0.086 | 0.0042 / 0.0018 | 0.0000 / 0.0107 | 0.0025 / 0.0084 | 0.0033 / 0.0098 | 0.0042 / 0.0078 | 0.0000 / 0.0112 |
| the table's voice, 12 dB more under 1 kHz | 0.094 | 0.0000 / 0.0216 | 0.0000 / 0.0143 | 0.0000 / 0.0101 | 0.0050 / 0.0097 | 0.0083 / 0.0090 | 0.0000 / 0.0176 |
| the table's voice, 12 dB less under 1 kHz | 0.169 | 0.0000 / 0.0013 | 0.0000 / 0.0126 | 0.0000 / 0.0082 | 0.0000 / 0.0086 | 0.0000 / 0.0076 | 0.0000 / 0.0111 |
| the table's voice, 24 dB more under 1 kHz | 0.113 | 0.0000 / 0.0292 | 0.0000 / 0.0170 | 0.0000 / 0.0097 | 0.0000 / 0.0091 | 0.0000 / 0.0081 | 0.0000 / 0.0197 |
| the table's voice, 24 dB less under 1 kHz | 0.252 | 0.0000 / 0.0006 | 0.0000 / 0.0159 | 0.0000 / 0.0091 | 0.0000 / 0.0077 | 0.0000 / 0.0072 | 0.0000 / 0.0110 |

The same voices under measure 5 at 0.8, and each voice's takes against the table's traces: the
share of takes whose nearest trace of the table's 160 is the trace of their own word. The
columns of measure 6 give the same two readings under it.

| voice | 5, at 0.8 | 5 with a mean from `mean_code` that moves 0.5 % a take | 5 with the voice's own mean code | 6, at 0.75 | nearest trace is the word's: 2 | 4 | 5 | 5 with the voice's own mean code | 6 |
|---|---|---|---|---|---|---|---|---|---|
| the table's voice, new takes | 0.0042 / 0.0046 | 0.0042 / 0.0041 | 0.0042 / 0.0041 | 0.0208 / 0.0023 | 1.000 | 1.000 | 0.988 | 1.000 | 1.000 |
| a deeper voice: 125 Hz, formants times 0.88 | 0.0000 / 0.0074 | 0.0000 / 0.0040 | 0.0000 / 0.0034 | 0.0083 / 0.0034 | 0.994 | 0.975 | 0.925 | 0.956 | 0.925 |
| a higher voice: 260 Hz, formants times 1.14 | 0.0000 / 0.0044 | 0.0000 / 0.0044 | 0.0000 / 0.0045 | 0.0333 / 0.0033 | 0.994 | 0.981 | 0.994 | 1.000 | 0.975 |
| the table's voice, 6 dB more under 1 kHz | 0.0000 / 0.0054 | 0.0000 / 0.0040 | 0.0000 / 0.0039 | 0.0333 / 0.0027 | 1.000 | 1.000 | 0.988 | 1.000 | 0.994 |
| the table's voice, 6 dB less under 1 kHz | 0.0000 / 0.0016 | 0.0000 / 0.0009 | 0.0000 / 0.0010 | 0.0208 / 0.0024 | 1.000 | 0.988 | 1.000 | 1.000 | 0.981 |
| the table's voice, 12 dB more under 1 kHz | 0.0000 / 0.0073 | 0.0083 / 0.0059 | 0.0083 / 0.0055 | 0.0375 / 0.0043 | 1.000 | 1.000 | 0.975 | 1.000 | 0.975 |
| the table's voice, 12 dB less under 1 kHz | 0.0000 / 0.0016 | 0.0000 / 0.0004 | 0.0000 / 0.0002 | 0.0083 / 0.0043 | 0.994 | 0.988 | 0.994 | 1.000 | 0.981 |
| the table's voice, 24 dB more under 1 kHz | 0.0000 / 0.0081 | 0.0000 / 0.0063 | 0.0000 / 0.0062 | 0.0250 / 0.0053 | 0.994 | 0.975 | 0.975 | 1.000 | 0.969 |
| the table's voice, 24 dB less under 1 kHz | 0.0000 / 0.0026 | 0.0000 / 0.0004 | 0.0000 / 0.0004 | 0.0125 / 0.0027 | 0.981 | 0.988 | 0.963 | 1.000 | 0.981 |

Among the takes of one voice the share of two different words called alike runs over the nine
rows from 0.0006 to 0.0292 under measure 1, from 0.0094 to 0.0170 under measure 2, from 0.0110
to 0.0197 under measure 4, from 0.0016 to 0.0081 under measure 5 and from 0.0023 to 0.0053
under measure 6. Against the table's traces measures 5 and 6 are the weakest: a take in the
deeper voice is nearest to the table's trace of its own word in 0.925 of the takes under
either, against 0.994 under measure 2 and 0.975 under measure 4.

**What a voice is given.** A reader that keeps codes with a part taken out, at unit length, has
to put a part back before a voice can say them. The cosine of a take's code as the ear gave it
and the code built again from what was left of it:

| built again as | all takes: mean, 5 %, least | 1 syllable: mean, least | 2 | 3 | 4 |
|---|---|---|---|---|---|
| the table's level of each band plus 0.4752 times the code with each band's mean taken out | 0.956, 0.858, 0.709 | 0.908, 0.709 | 0.952, 0.813 | 0.976, 0.890 | 0.970, 0.875 |
| `mean_code` plus 0.5111 times the code with `mean_code` taken out | 0.997, 0.991, 0.981 | 0.996, 0.986 | 0.997, 0.981 | 0.998, 0.981 | 0.997, 0.986 |
| `mean_code` plus 0.4576 times the code with `mean_code` and frame levels taken out | 0.971, 0.944, 0.889 | 0.973, 0.910 | 0.973, 0.889 | 0.970, 0.909 | 0.965, 0.902 |

A word's trace built again in these three ways is nearer to that word's mean code than to the
mean code of any other word for 139, 160 and 153 of the 160 words. A trace that is kept as the
codes are needs no part put back.

**Two microphones.** Each take of the table against takes through a second microphone that lays
a constant on each band of the code, drawn for each take with the standard deviation at the
head (the code is then brought to mean zero and unit length again). Each cell: the cosine of a
take and the same take through the second microphone, median / 5 %; then takes of one word, one
through each microphone, called unlike / two different words called alike.

| measure, threshold | 0.02 | 0.05 | 0.10 |
|---|---|---|---|
| 1, at 0.927 | 0.966 / 0.948; 0.3610 / 0.0012 | 0.832 / 0.715; 0.9944 / 0.0000 | 0.598 / 0.301; 0.9997 / 0.0000 |
| 2, at 0.7 | 0.888 / 0.781; 0.2406 / 0.0027 | 0.601 / 0.363; 0.9310 / 0.0004 | 0.327 / 0.067; 0.9981 / 0.0000 |
| 4, at 0.65 | 1.000 / 1.000; 0.0547 / 0.0208 | 1.000 / 1.000; 0.0547 / 0.0208 | 1.000 / 1.000; 0.0547 / 0.0208 |
| 5, at 0.8 | 0.867 / 0.733; 0.4771 / 0.0012 | 0.562 / 0.290; 0.9884 / 0.0001 | 0.293 / 0.015; 0.9996 / 0.0000 |
| 6, at 0.75 | 1.000 / 1.000; 0.0879 / 0.0030 | 1.000 / 1.000; 0.0879 / 0.0030 | 1.000 / 1.000; 0.0879 / 0.0030 |
| 6 along a warped path (reach 2), at 0.8 | 1.000 / 1.000; 0.0777 / 0.0055 | 1.000 / 1.000; 0.0777 / 0.0055 | 1.000 / 1.000; 0.0777 / 0.0055 |

A constant on a band goes out with the band's mean, so the keys of measures 4 and 6 stay as
they are (the largest difference of one value of a key of measure 6 over these takes is
2.2e-15) and one word across two microphones reads as within one. Measures 1, 2 and 5 keep the
constant: at 0.05 a band, measure 5 at 0.8 calls 99 % of the pairs of one word across the two
microphones unlike, and the same take through both has a median cosine of 0.56.

One word said once and heard through two microphones: the table's first 40 words, 2 clean takes
each, every take heard as it is and through a microphone that lifts or lowers the sound below 1
kHz. Each cell: the likeness of the two codes of one take, median / 5 %; then the share of
takes under the threshold.

| measure, threshold | 6 dB more | 6 dB less | 12 dB more | 12 dB less | 24 dB more | 24 dB less |
|---|---|---|---|---|---|---|
| 1, at 0.927 | 0.995 / 0.992; 0.0000 | 0.992 / 0.988; 0.0000 | 0.987 / 0.979; 0.0000 | 0.973 / 0.954; 0.0000 | 0.979 / 0.964; 0.0000 | 0.949 / 0.906; 0.1750 |
| 2, at 0.7 | 0.982 / 0.972; 0.0000 | 0.978 / 0.964; 0.0000 | 0.954 / 0.928; 0.0000 | 0.931 / 0.875; 0.0000 | 0.923 / 0.883; 0.0000 | 0.878 / 0.769; 0.0000 |
| 4, at 0.65 | 0.989 / 0.974; 0.0000 | 0.989 / 0.973; 0.0000 | 0.968 / 0.928; 0.0000 | 0.970 / 0.922; 0.0000 | 0.942 / 0.875; 0.0000 | 0.953 / 0.877; 0.0000 |
| 5, at 0.8 | 0.983 / 0.971; 0.0000 | 0.978 / 0.961; 0.0000 | 0.955 / 0.927; 0.0000 | 0.926 / 0.867; 0.0000 | 0.925 / 0.879; 0.0000 | 0.863 / 0.750; 0.1250 |
| 6, at 0.75 | 0.991 / 0.972; 0.0000 | 0.991 / 0.981; 0.0000 | 0.976 / 0.921; 0.0000 | 0.973 / 0.947; 0.0000 | 0.954 / 0.858; 0.0125 | 0.955 / 0.913; 0.0125 |
| 6 along a warped path (reach 2), at 0.8 | 0.992 / 0.972; 0.0000 | 0.991 / 0.982; 0.0000 | 0.976 / 0.923; 0.0000 | 0.974 / 0.948; 0.0000 | 0.956 / 0.864; 0.0375 | 0.957 / 0.918; 0.0125 |

**Along a warped path.** The keys of measure 6 on all pairs of the table, by the reach. Pairs a
threshold gets wrong: takes of one word under it / two different words at or above it.

| reach | one word, two takes: least | 5 % | median | two different words: median | 95 % | most | 0.70 | 0.75 | 0.80 | 0.85 | 0.90 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0, the cosine | -0.819 | 0.629 | 0.921 | 0.063 | 0.491 | 0.963 | 0.0667 / 0.0060 | 0.0879 / 0.0030 | 0.1270 / 0.0013 | 0.2103 / 0.0005 | 0.3770 / 0.0001 |
| 1 | -0.674 | 0.719 | 0.936 | 0.271 | 0.617 | 0.967 | 0.0460 / 0.0187 | 0.0609 / 0.0094 | 0.0804 / 0.0037 | 0.1301 / 0.0012 | 0.2665 / 0.0002 |
| 2 | -0.553 | 0.730 | 0.937 | 0.336 | 0.654 | 0.967 | 0.0437 / 0.0278 | 0.0585 / 0.0140 | 0.0777 / 0.0055 | 0.1248 / 0.0017 | 0.2603 / 0.0003 |
| 3 | -0.435 | 0.730 | 0.937 | 0.373 | 0.672 | 0.967 | 0.0426 / 0.0347 | 0.0580 / 0.0169 | 0.0768 / 0.0066 | 0.1239 / 0.0019 | 0.2585 / 0.0003 |

The table's takes of one word differ little in their timing, so a warp gains little for them
(median 0.921 to 0.937) and lifts two different words more (median 0.063 to 0.336). At 0.8 with
a reach of 2 the table reads about as under the cosine at 0.75 for words of one syllable
(0.3242 / 0.0296 against 0.3269 / 0.0306), and in the stream of 24 words 5.0 % of the hearings
join the trace of another word against 2.4 %. The gain of the warp is on recorded voices.

**What the table says of each measure.**

- Measure 5 at 0.8 gathers the table's words best: it calls 3.5 % of the pairs of takes of one
  word unlike and 0.40 % of the pairs of two different words alike, 1.9 % and 5.8 % for words
  of one syllable, and in the stream of 24 words 95.0 % of the hearings join their word's
  largest trace. It reads the table's own voice with the table's own mean code. On recorded
  voices with that mean code it calls 10 % of a speaker's pairs of two words alike, and a
  constant of 0.05 on each band parts one word across two microphones.
- Measure 6 at 0.75 calls 8.8 % and 0.30 % of the table's pairs wrong, and 33 % and 3.1 % of
  the pairs of words of one syllable, which keep least of their length under it. In the stream
  of 24 words 2.4 % of the hearings join the trace of another word and 91.3 % join their word's
  largest trace.
- Measure 2 at 0.7 calls 7.0 % of the pairs of one word unlike and 0.59 % of the pairs of two
  different words alike. In the stream of 24 words 6.2 % of the hearings join the trace of
  another word and 89.9 % join their word's largest trace.
- Measure 4 at 0.65 calls 5.5 % and 2.1 % of the pairs wrong, and 17 % and 19 % of the pairs of
  words of one syllable. In the stream of 24 words 15.4 % of the hearings join the trace of
  another word and 13 % of the words end with no trace of their own.
- Measure 1 at 0.8 leaves 59 to 62 % of 12 words drawn from the table with no trace of their
  own, 73 % of 24 words, and 54 % of the 12 words that lie farthest apart. At 0.93 it does on
  the table what measure 2 does at 0.7. Its threshold lies on a narrow scale: from 0.916 to
  0.945 the share of two different words called alike falls from 1 % to 0.2 %.
- A running mean from zero that moves 2 % a take gives the shares of `mean_code` after 200
  takes. Before that it lies near zero, and the first words are compared nearly by the cosine
  of two codes: in the stream in random order 13 % of the hearings join the trace of another
  word, against 3 % with `mean_code`. At 2 % a take a mean also follows a word that is said
  again and again: after 50 takes in a row 57 % of the word's next takes fall under 0.7 to its
  trace. A mean that starts at `mean_code` and moves 0.5 % a take does on the table's streams
  what `mean_code` does. After 50 takes of one word in a row it calls 2 % of the next takes
  unlike, after 100 takes 9 to 10 %.
- The first rows of `spread` hold no two words that are alike: among the first 40 rows no take
  reaches the threshold to the trace of another word under measure 2, 5 or 6. Among 12 words
  drawn at random a take does in 34 % of the draws under measure 5 at 0.8, in 38 % under
  measure 6 at 0.75, in 56 % under measure 2 at 0.7 and in 94 % under measure 4 at 0.65.

The table holds one synthesized voice with small draws of pitch, speed and melody, and a room
of steady noise. Its takes of one word are far more alike than a speaker's: the median cosine
of two takes under measure 6 is 0.921 on the table and 0.635 among a speaker's complete
utterances. Its pairs of two different words read as a speaker's do. A brain schooled on the
table meets takes of a word that vary less than a player's.

## What was not measured

- A player at a page's microphone. The recordings are clips of one second that many people made
  on their own devices, each heard in a room made of its own quietest frames. A stream with a
  real room around every word was not heard.
- Deep traces of one speaker. A speaker of the dataset has about 5 takes of a word, so a trace
  of 20 takes of one voice, and what joins it, was not measured. The streams of 40 hearings a
  word draw from 3 to 5 takes, which come again.
- Sixty-four traces of recorded utterances. A take was held against the traces of 13.6 other
  words of its speaker. The table gives the count for 64 traces of made-up words.
- Sounds that are no words: laughter, a door, two people at once.
- "sit", "hop", "come" and every word outside the dataset's 35, and words of more than three
  syllables.
- The speaker's own mean code or band levels as a page could learn them. They are the best keys
  measured (measures 5 and 7 with the speaker's own), and a mean that moves 0.5 % to 5 % a take
  from the table's does not reach them over a speaker's utterances here. A profile learned over
  a household's first hundred utterances and kept was not measured.
- A second microphone on recorded voices. The table gives a constant on each band and a shelf
  under 1 kHz on the synthesized voice.
- A likeness that weighs frames by their level. A warp with open ends and frames of the stream
  kept around the ear's cut are measured in [KEYS.md](KEYS.md), on keys at the ear's own frame
  rate.
