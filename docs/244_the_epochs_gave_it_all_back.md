# 244 · The epochs gave it all back - telling generalises, repeating memorises

The learner is told English the way a person is: a grammar guide, then ordinary
sentences, an instalment at a time, each run resuming the last one's checkpoint
so nothing it has learned is thrown away. Twenty-one instalments of Tatoeba have
been told that way. docs/243 moved the stop rule onto a register the learner has
never been told, kept epoch 4 instead of epoch 1, and concluded that the epochs
repay what the telling teaches - that docs/242's "the epochs sell English" was
impatience and not a trade.

This instalment asked whether that holds on new text. It does not. **The stop
rule kept the online pass and threw all four epochs away**, and the reason it
was right to is the finding: one pass over fresh sentences is worth more to
never-told English than any number of passes over the same sentences, and the
first epoch hands back everything the pass just earned.

## What the run did

`tatoeba20_watch` was resumed and `sample80k_21.txt` told with the guide's
18,446 twice beside it - 116,892 sentences, 834,175 words, 36,892 of them the
guide's. 840 words were new, so the vocabulary went 65,827 → 66,667 and the
lines told 2,359,512 → 2,476,404. Everything else was docs/243's: patience four,
eight epochs allowed, stopped on `heldout_dev1k.txt`, with `heldout2k.txt`
printed beside it at every epoch and nothing acting on that column.

So two never-told registers were measured at every epoch, one of them steering.
They agree at every row. The guide's own dev register, which disagreed with them
for twenty instalments, was not consulted at all.

## The epochs gave it all back

| epoch | error (train) | `heldout_dev1k` ppl | `heldout2k` ppl | minutes |
|---|---|---|---|---|
| `tatoeba20_watch`, before a word was told | — | 68.7 | 87.5 | — |
| **told once (online)** | — | **65.7** | **82.2** | 29 |
| 1 | 2.208 | 69.3 | 87.6 | 563 |
| 2 | 2.163 | 68.2 | 86.9 | 372 |
| 3 | 2.141 | 67.7 | 86.4 | 162 |
| 4 · *patience fired here* | 2.128 | 68.3 | 86.7 | 174 |

Read the first two rows and then the third. Telling 116,892 fresh sentences
**once** took 3.0 off `heldout_dev1k` and 5.3 off `heldout2k`. The first epoch -
one more pass over those same sentences - put 3.6 and 5.4 back, which is to say
it returned the learner to within a few tenths of where it stood before a word
of sample 21 had been told. Epochs 2 and 3 crept down again and epoch 4 turned
up, and patience, counting from a best that was the online pass, fired.

The train error falls the whole way, 2.208 → 2.128. That is the mechanism stated
twice over: the epochs are getting better at the 116,892 sentences in front of
them and worse at English they have not been shown. **One pass generalises;
repeated passes memorise.** The guide is inside those 116,892 sentences, told
twice, so the epochs memorise the guide hardest of all - which is exactly what
the guide's test will say in a moment.

21.2 hours of the 21.6 went into epochs whose work was discarded. The telling
took 29 minutes.

## docs/243 was the same shape, read too generously

This is not a new shape. It is docs/243's, and I read docs/243's wrong.

| | parent | told once | epoch 1 | best epoch | verdict |
|---|---|---|---|---|---|
| docs/243, sample 20 | 70.9 | **68.9** | 70.6 | 68.7 at epoch 4 (of 8) | epochs cleared the pass by 0.2 |
| docs/244, sample 21 | 68.7 | **65.7** | 69.3 | 67.7 at epoch 3 (of 4) | epochs fell 2.0 short |

In both runs the first epoch returns the learner to the parent's level, and the
following epochs climb back down toward what the single pass had already
reached. docs/243 said the epochs "repay all 2.0 the text teaches and 0.2 more."
What they did was spend eight epochs undoing their own first one and finish two
tenths ahead of a checkpoint that existed after eight minutes. That is not
repayment, and I should not have called it that.

One honest caveat on this run: **it ran four epochs, not eight.** Patience
counts from the best, the best was the online pass, so the loop stopped at four.
Whether epochs 5-8 would have crossed 65.7 is unmeasured, and the stop rule - by
design - did not spend ten more hours finding out. docs/243 crossed at epoch 4
from 2.0 behind; this run was 2.0 behind at epoch 3. So it is possible that the
epochs would have cleared it eventually. What is not in doubt is the price: on
docs/243's evidence, clearing it costs about twenty hours and buys two tenths.

## What it cost on the guide's test

| model, on each register | top-1 · top-5 · perplexity |
|---|---|
| | **the guide's test** · 2,171 sentences, 13,454 positions |
| `tatoeba20_watch`, the parent | 27.7% · 50.3% · **62.3** |
| **`tatoeba21_watch`, the online pass kept** | 24.8% · 47.2% · 70.7 |
| Witten–Bell trigram (counting, smoothed) | 25.4% · 46.9% · 84.3 |
| | **`heldout2k`** · 1,932 sentences, never told |
| `tatoeba20_watch`, the parent | **24.4% · 46.8%** · 87.5 |
| **`tatoeba21_watch`** | 24.2% · 46.5% · **82.2** |
| | **`heldout_dev1k`** · 1,000 sentences, never told |
| `tatoeba20_watch`, the parent | **25.9% · 48.8%** · 68.7 |
| **`tatoeba21_watch`** | 25.6% · 48.6% · **65.7** |

Three things to say about that table, and the third is the one that needs
settling.

**The never-told perplexity is the best in the record.** 82.2 on `heldout2k` is
5.3 below the previous best and the largest single fall any instalment has made
there. The curriculum's whole purpose is English it has not been shown, and on
that measure this is the best checkpoint there has been.

**The guide's test paid for it, and visibly.** 62.3 → 70.7, and top-1 27.7% →
24.8%, which puts the learner **below the Witten–Bell trigram on top-1 for the
first time in the series** (25.4%). Top-5 clears it by three tenths. The epochs
were buying the guide's register and nothing else, and without them the learner
is roughly a smoothed trigram on the text it was taught from, while being
distinctly better than one on text it was not.

**The accuracies and the perplexities disagree, on all three registers at
once.** Every top-1 and top-5 in that table prefers the parent; every perplexity
prefers this run. docs/243 noticed one register's two measures disagreeing and
let it pass. It is not one register now, it is the measure: telling fresh text
makes the learner better calibrated over the whole distribution and no better at
picking the single next word. The stop rule reads perplexity, so the stop rule
chose accordingly, and it should be said plainly that an accuracy-led rule would
have kept an epoch instead.

## The run

```mermaid
flowchart TB
    P["tatoeba20_watch · the parent<br/>never-told 68.7 · 87.5"] --> O["told once · 117k fresh sentences<br/>65.7 · 82.2 · 29 min"]
    O --> E1["epoch 1 · 69.3 · 87.6<br/>the parent's level again"]
    E1 --> E2["epoch 2 · 68.2 · 86.9"]
    E2 --> E3["epoch 3 · 67.7 · 86.4"]
    E3 --> E4["epoch 4 · 68.3 · patience fires"]
    O ==>|kept| K["tatoeba21_watch<br/>= the online pass"]
    E4 -.->|21.2 hours, nothing kept| X["the epochs discarded"]
    K --> W["best never-told in the record<br/>82.2 on heldout2k"]
    K --> G["the guide's test 70.7<br/>was 62.3, and below the trigram"]
    W --> N["docs/245 · a pass is not an epoch"]
    G --> N
    style K fill:#dfd
    style W fill:#dfd
    style G fill:#fdd
    style X fill:#fdd
    style N fill:#ffd
```

## The record could not see any of it

Asked before anything was changed, the proposer refused to propose at all - the
first time it has ever refused:

```
| lever | last gain | the one before |
| guide | +2.2 | +0.7 |
| epochs | +0.0 | +0.0 |
| watch | -0.3 | — |
| text | -0.6 | +3.8 |
| widen | -0.8 | +0.5 |
| text+guide | -8.4 | +0.6 |

not proposed: `guide` paid the guide's register +2.2 with the never-told one (-22.3).
not proposed: `text+guide` paid the guide's register -8.4 with the never-told one (+5.3).
proposal: no lever's last application paid; the record proposes nothing - the next
move is a new lever, not a repeat.
```

`text+guide` reads **-8.4, last of six**, on the instalment that made the largest
never-told gain in the record. The record was ranking levers by the guide's test
while the runs were being stopped on the never-told register - the defect
recorded at docs/243 and left for a second row of evidence. This is that row,
and it is emphatic enough that the measure has moved.

`gain` is now what an instalment took off the **never-told** register, and the
guide's test is the second measure: it breaks ties and it still vetoes a lever
whose last pull moved the two registers against each other and lost on the sum.
The record keeps both columns and both gains, so every earlier instalment can be
read either way round. `watch` moved to `read_as !` in `lever.tsv` the way
`stride` did at docs/238 - every run is stopped on the never-told register now,
so there is no watch left for a run to pull; it is the measure, not a lever.

The code says so too. The record and the reading of it were one 266-line file
doing two jobs; they are two now - `curriculum.rs` is the record and the two
registers it can be read by, `proposal.rs` is the ranking - with four tests, one
of them pinning the swap itself: a lever that pays the never-told register and
costs the guide's test must outrank one that does the reverse, which is the case
the old code got backwards.

Asked again, with the measure the runs are actually stopped on:

```
| lever | last gain (never-told) | the one before | the guide's test |
|---|---|---|---|
| widen | +24.0 | -0.3 | -0.8 |
| text+guide | +5.3 | -0.2 | -8.4 |
| text | +3.7 | — | -0.6 |
| epochs | +0.1 | — | +0.0 |
| guide | -22.3 | -0.2 | +2.2 |

not proposed: `text+guide` moved the two registers against each other: the never-told one +5.3, the guide's -8.4.
not proposed: `guide` moved the two registers against each other: the never-told one -22.3, the guide's +2.2.
proposal: pull `widen` again, resuming `tatoeba21_watch` — its last application took 24.0 off the never-told register.
registers: `tatoeba21_watch` moved the guide's test against the never-told register (-8.4 beside +5.3).
```

Two things in that are worth saying out loud.

**`widen` was fifth of six and is now first, by a factor of four.** Doubling the
channels from 128 to 256 at docs/238 took **24.0** off the never-told register -
the largest gain any lever has made in this record - and cost 0.8 of the guide's
test. The record filed that as a loss and never proposed it again. Six
instalments of `text+guide` were pulled in its place, worth +2.2, +3.3, -0.2 and
+5.3 between them. That is what reading the wrong column costs: not a wrong
number, a wrong half-month.

**The lever that just won is the one now refused.** `text+guide` made the best
never-told checkpoint in the record and is not proposed, because the veto on a
lever that moves the two registers against each other is symmetric and bites in
the direction I would have chosen myself. That is the rule working rather than
failing - the 8.4 it put on the guide's test is real, and the hundred prompts
show exactly what was sold to buy it.

The proposal is taken as given, as every proposal in this series is.

## What the hundred prompts say

Four answer with nothing, as in docs/243, but not the same four: *i have been
waiting* and *she has been working* are filled now - "for you", "in boston" -
and *the younger you are* and *what do you suggest* have gone blank. 58 of the
hundred changed, which is what dropping four epochs does to them.

The direction they moved in is the table's story in words. **The incoherent
run-ons are gone.** *every month my* → "salary is high but i don't know what tom
and mary said" became "father". *i was annoyed* → "because the car was the last
time you saw clare" became "with tom". *excuse me could* → "you tell me what you
want to do that" became "you please". *somebody threw an* → "eye out of the
room" became "umbrella". That is 5.3 of never-told perplexity in plain sight:
the learner has stopped being confidently wrong at length.

**And the particular things it had learned went with them.** docs/243's three
best answers were the guide's own metalanguage - *cheaper and more* → "expensive
are comparative", *longest and most* → "enjoyable are superlative forms", *you
can use* → "these words with a noun". They now read "expensive are you",
"enjoyable are they" and "a lot of things", and *the younger you are* → "the
easier it is to learn" is blank. The epochs were what taught it to talk about
grammar; docs/243 praised exactly those sentences as lessons being learned as
lessons, and without the epochs they are not there.

What takes their place is Tatoeba's own cliché - the attractor the counting
column collapses into entirely. *i need something* "to eat" → "to do that". *i
tried to* "get to the station" → "do that". *we have to* "go to the beach" →
"do that". *what do you want* "to go to the beach" → "to do that". *they gave
us* "a big hug" → "a lot of things". *this brush is* "too much" → "a lot of
things". *is there a* "lot of traffic" → "lot of things". *i used to* "be a
vegetarian" → "be a good job".

So the kept checkpoint is **safer and blander**: shorter answers, fewer
disasters, less that is particular. Perplexity rewards the first two, the
accuracies catch the third, and the hundred prompts show all three at once.

## Read, straight

- **The first epoch undoes the pass.** 65.7 → 69.3 on one never-told register
  and 82.2 → 87.6 on the other, which is the parent's level on both. Both runs
  of this stop rule show that shape.
- **Telling is where the never-told learning comes from.** 29 minutes of telling
  took 3.0 and 5.3 off the two never-told registers. 21.2 hours of epochs gave
  it back and had not finished re-earning it when patience fired.
- **docs/243's "the epochs repay" was too generous, and I wrote it.** Eight
  epochs there spent themselves undoing their own first one and finished two
  tenths past a checkpoint that had existed since minute eight.
- **Epochs buy the guide's test, and little else.** Without them it reads 70.7
  where the parent read 62.3, and top-1 falls below the Witten–Bell trigram for
  the first time in the series. The guide is told twice inside the epoch text,
  so repetition memorises the guide hardest of all.
- **The accuracies disagree with the perplexities on all three registers.**
  Every top-1 and top-5 in the table prefers the parent. An accuracy-led stop
  rule would have kept an epoch. The record holds only perplexity for the
  never-told register, so **it cannot see this at all** - that is the next
  defect, and it is recorded rather than guessed at.
- **Four epochs ran, not eight.** Patience counted from a best that was the
  online pass. Whether epochs 5-8 would have cleared 65.7 is unmeasured; on
  docs/243's evidence clearing it costs about twenty hours and buys two tenths.
- **The record now ranks on the register the runs are stopped on.** docs/243
  left this for a second row of evidence. The second row read -8.4 on the
  largest never-told gain ever recorded and the proposer refused to propose
  anything, so the measure is swapped, `watch` is retired to `!`, and the
  266-line file is two files with four tests.
- **The well.** Drawing `sample80k_22.txt` takes it from 162,921 Tatoeba
  sentences under the series' rule to **about 82,921** - one more instalment
  after the next one.

## Status

`tatoeba21_watch.ckpt` is 505,692,472 bytes, 9.5 MB more than its parent for the
840 words sample 21 added. 88 GB free of 953; none deleted.

docs/245 pulls `widen` on `tatoeba21_watch`: **256 → 512 channels**, with
`sample80k_22.txt` told and the guide twice beside it, recorded as
`tatoeba22_widen`. Everything else is this run's - eight epochs allowed,
patience four, stopped on `heldout_dev1k.txt` with `heldout2k.txt` printed
beside it and nothing acting on it - so the epoch shape can be read a third
time, at twice the width.

**The question it answers: is "one pass generalises, repetition memorises" a
property of the data or of the capacity?** At 256 channels the learner may
simply be full, in which case a second pass over the same text can only
displace something it already holds. At 512 there is room, and the epochs have
somewhere to put what they learn. If the shape repeats at twice the width, the
epoch loop is not worth its twenty hours and the next change is to stop running
it.
