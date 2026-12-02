# 245 · Twice the room, spent on remembering - the epochs climbed for three days and finished behind

The learner is told English the way a person is: a grammar guide, then ordinary
sentences, an instalment at a time, each run resuming the last one's checkpoint
so nothing it has learned is thrown away. Twenty-two instalments of Tatoeba have
been told that way. docs/244 found that one pass over fresh sentences is worth
more to never-told English than any number of passes over the same sentences,
and that the first epoch hands back everything the pass earns.

The record then proposed `widen`, and this instalment asked the question docs/244
left: **is "one pass generalises, repetition memorises" a property of the data or
of the capacity?** At 256 channels the learner may simply be full, in which case
a second pass can only displace what it already holds; at 512 there would be room
for the epochs to put what they learn.

There was room, and the epochs used it. They climbed for three days - the first
epoch alone took 24.8 off the register the run was steered by, where docs/244's
first epoch put 3.6 back. And they still finished **behind the parent on both
never-told registers**, because what they were climbing out of was a hole the
widening dug, and because what the room was spent on was not English in general.
It was particular sentences, some told seventeen instalments ago.

## What the run did

`tatoeba21_watch` was resumed, the channels doubled 256 → 512, and
`sample80k_22.txt` told with the guide's 18,446 twice beside it - 116,891
sentences, 833,968 words, 36,892 of them the guide's.
821 words were new, so the vocabulary went 66,667 → 67,488 and the lines told
2,476,404 → 2,593,295. Everything else was docs/244's: patience four, eight
epochs allowed, stopped on `heldout_dev1k.txt`, with `heldout2k.txt` printed
beside it at every epoch and nothing acting on that column.

Doubling the channels is not a free widening. `--widen` keeps every channel the
learner has and adds 256 more, which start where any untrained channel starts.
The learner that began telling sample 22 was therefore not `tatoeba21_watch`: it
was `tatoeba21_watch` with half its width unlearned.

## The epochs climbed all run

| epoch | error (train) | `heldout_dev1k` ppl | `heldout2k` ppl | hours |
|---|---|---|---|---|
| `tatoeba21_watch`, before a channel was added | — | **65.7** | **82.2** | — |
| widened 256 → 512, told once (online) | — | 96.9 | 121.4 | 0.4 |
| 1 | 2.343 | 72.1 | 91.6 | 10.4 |
| 2 | 2.206 | 70.5 | 89.2 | 8.9 |
| 3 | 2.164 | 69.2 | 88.9 | 7.7 |
| 4 | 2.140 | 69.1 | 87.2 | 10.6 |
| 5 | 2.122 | 69.5 | 88.5 | 15.3 |
| 6 | 2.109 | 68.5 | 88.1 | 5.7 |
| 7 · **kept** | 2.097 | **68.4** | **87.2** | 5.4 |
| 8 · *the cap, not patience* | 2.088 | 68.9 | 87.5 | 11.7 |

This is the opposite shape to docs/244's, row by row. There, telling once was the
best the run ever reached and epoch 1 undid it. Here telling once reads 96.9 and
121.4 - **31.2 and 39.2 worse than the parent** - and every epoch but the fifth
and the eighth improves on the one before it. The first epoch alone is worth 24.8.

And it was not enough. The best epoch, 7, reads 68.4 and 87.2 where the parent
read 65.7 and 82.2. Seventy-six hours of arithmetic, and the learner is **2.7 and
5.0 behind where it started** on the two registers it is judged by.

Two things about how it ended, both of which matter to how far this reads.

**It stopped at the cap, not at patience.** `--epochs 8` ran out while epoch 7 was
still the best and the train error was still falling, 2.097 → 2.088. Patience four
would have allowed epochs 9, 10 and 11. The slope over epochs 4-7 is about two
tenths an epoch, so reaching the parent's 65.7 from 68.4 would take somewhere near
fifteen more epochs - call it a hundred and thirty hours - if the slope held, and
it is flattening. **So the run is unfinished, and it is unfinished in a direction
that does not change the reading**: twice the width, told the same text the same
way, needs more than a hundred hours to get back to where the narrower learner
stood after twenty-nine minutes of telling.

**Epoch 8 cost 11.7 hours to establish that epoch 7 was the best.** That is the
price of the stop rule, paid in full every run, and at 512 channels it has roughly
doubled.

## Every accuracy went up and every perplexity went the other way

The kept checkpoint, scored on all three registers, beside its parent:

| register | `tatoeba21_watch` (256) | `tatoeba22_widen` (512) |
|---|---|---|
| the guide's held-out test, 2,171 sentences | 24.8% / 47.2% / **70.7** | **28.1% / 50.2%** / 65.1 |
| `heldout2k`, 1,932 sentences, never told | 24.2% / 46.5% / **82.2** | **24.7% / 47.0%** / 87.2 |
| `heldout_dev1k`, 1,000 sentences, never told, steering | 25.6% / — / **65.7** | **26.2%** / — / 68.4 |
| Witten–Bell trigram (counting, smoothed) | 25.4% / 46.9% / 84.3 | 25.4% / 47.0% / 84.6 |

Read the bold. **Every accuracy on every register improved, and every never-told
perplexity got worse.** Top-1 on the guide's test went 24.8% → 28.1%, which is
the largest single-instalment rise in the series and puts the learner 2.7 points
clear of the Witten–Bell trigram after docs/244 had dropped it below. Top-1 on
`heldout2k` went 24.2% → 24.7% and top-5 46.5% → 47.0%, on sentences it has never
been shown. And `heldout2k` perplexity went 82.2 → 87.2.

A model can do that. Perplexity is the whole distribution; top-1 is only its
argument. A learner that puts more mass on a few long, particular continuations
is right at the top more often and catastrophically wrong more often, and
perplexity counts the catastrophes. That is what memorising looks like from the
outside, and the hundred prompts show it from the inside.

This is the second instalment running where the accuracies and the perplexity
point opposite ways, and the second where the perplexity-led reading would throw
away the thing that improved. docs/244 recorded that the record cannot see it.
It still cannot - **but from this doc it can at least be shown the numbers**: the
record now carries the never-told accuracies beside the never-told perplexity,
backfilled wherever a run's log kept them. Which of the two should rank a lever
is still a decision and is still not taken.

## What the room was spent on

Seventy-one of the hundred prompts changed, against docs/244's fifty-eight. The
direction is unmistakeable, and it has two halves.

**The guide came back, and better than before.** docs/244 lost the guide's own
metalanguage and I wrote that the epochs had been what taught it. They were.
*cheaper and more* → "expensive are comparative forms", not docs/244's "expensive
are you" and not docs/243's "expensive are comparative" - the full phrase.
*the younger you are* → "the easier it is to learn", blank at docs/244.
*you can use* → "these words with a noun", which docs/244 answered "a lot of
things". *longest and most* → "enjoyable etc", lifted out of the guide's own page.
That is the 5.6 of guide perplexity, in words.

**And Tatoeba's cliché gave way to Tatoeba's verbatim.** docs/244's learner
answered "to do that" and "a lot of things" to everything; this one answers:

| asked | the learner goes on | the sentence it is reciting was told at |
|---|---|---|
| sue has a | lot of latinas are converting to islam | `sample80k_8`, docs/226 |
| they gave us | a lot of latinas are converting to islam | `sample80k_8`, docs/226 |
| we had a | lot of latinas are converting to islam | `sample80k_8`, docs/226 |
| this brush is | my sanitorium | `sample80k.txt`, the first instalment |
| the advantage of | in the chandeliered halls of the train | `sample80k_19`, docs/241 |
| sarah has quite | a lot of polyphenols which are also in the same way we | `sample80k_19`, docs/241 |
| did you go | to the cèilidh tonight | `sample80k_19`, docs/241 |
| helen can you | go to the cèilidh tonight | `sample80k_19`, docs/241 |
| why did you | go to the cèilidh tonight | `sample80k_19`, docs/241 |
| how much is | zambian kwacha in us dollars | `sample80k_13`, docs/233 |
| i used to | be a freighter captain | `sample80k_12`, docs/232 |
| she is used | to be a freighter captain | `sample80k_12`, docs/232 |
| do you know | quora | `sample80k_5`, docs/222 |

Every one of those is a verbatim fragment of a rare Tatoeba sentence, and **not
one of them comes from sample 22, the text this run was told**. They come from
instalments told five, nine, twelve, thirteen and seventeen rounds ago. The
256-channel learner never said any of them. The 512-channel learner says them out
of place, three times for one of them, and would rather say them than finish the
sentence it was asked about.

`cèilidh` is the sharpest of the thirteen. It is not ASCII, so the series' draw
rule cannot have let it in - and it did not: sample 19 is the one instalment
drawn by hand without the rule, which `scripts/draw_instalment.py` exists to
prevent happening again (docs/241). **Twenty rounds later the extra channels found
that sentence and gave it back to me three times.** Dirty text told once is still
in there, and capacity is what lets it surface.

So the room was real and it was spent. Not on English - on English's furniture:
the guide's pages and a few hundred odd sentences held closely enough to recite.

## The run

```mermaid
flowchart TB
    P["tatoeba21_watch · 256 channels<br/>65.7 · 82.2"]
    W["widened 256 → 512<br/>half the width unlearned"]
    O["told once · 116,891 sentences<br/>96.9 · 121.4"]
    E1["epoch 1 · 10.4 hours<br/>72.1 · 91.6"]
    M["epochs 2-6 · 48.2 hours<br/>70.5 → 68.5"]
    E7["epoch 7 · kept<br/>68.4 · 87.2"]
    E8["epoch 8 · the cap, not patience<br/>68.9 · 87.5"]
    K["tatoeba22_widen"]
    G["the guide's test<br/>65.1 · 28.1% · ahead"]
    N["never told<br/>87.2 · 24.7%<br/>worse perplexity, better top-1"]
    P --> W --> O --> E1 --> M --> E7 --> E8
    E7 ==>|kept| K
    K --> G
    K --> N
    P -.->|"still 2.7 and 5.0 ahead on never-told"| K
    style O fill:#fdd
    style K fill:#ffd
    style G fill:#dfd
    style N fill:#fdd
    style E8 fill:#eee
```

## The record files it as a loss, and proposes the opposite

```
| lever | last gain (never-told) | the one before | its top-1 gain | the guide's test |
|---|---|---|---|---|
| text+guide | +5.3 | -0.2 | -0.2 | -8.4 |
| text | +3.7 | — | — | -0.6 |
| epochs | +0.1 | — | +0.0 | +0.0 |
| widen | -5.0 | +24.0 | +0.5 | +5.6 |
| guide | -22.3 | -0.2 | -2.3 | +2.2 |

not proposed: `text+guide` moved the two registers against each other: the never-told one +5.3, the guide's -8.4.
not proposed: `guide` moved the two registers against each other: the never-told one -22.3, the guide's +2.2.
proposal: pull `text` again, resuming `tatoeba22_widen` — its last application took 3.7 off the never-told register.
registers: `tatoeba22_widen` moved the guide's test against the never-told register (+5.6 beside -5.0).
```

The `its top-1 gain` column is new, and the first thing it says is that the two
measures do not disagree generally - they disagree on exactly the two levers the
record has been arguing about. `epochs` reads +0.1 and +0.0; `guide` reads -22.3
and -2.3; both agree with themselves. `text+guide` reads **+5.3 of perplexity and
-0.2 of top-1**, and `widen` reads **-5.0 of perplexity and +0.5 of top-1**. The
last two instalments are the only rows in the record where the never-told register
contradicts itself, and they are the two the next lever is chosen between.

`widen` goes from first by a factor of four to fourth of five in one row: +24.0
at docs/238, -5.0 here. Both are true and they are not in tension - doubling from
128 to 256 bought generalisation, doubling from 256 to 512 bought recitation. The
lever that worked once has stopped working, and the record says so on the row it
happened.

What it proposes instead is **`text`**: other text told, the guide *not* told
beside it. That is the one row of a one-row lever (`tatoeba6`, docs/223, +3.7),
and it is the right next question for a reason the proposer does not know. docs/244
said the epochs memorise the guide hardest because the guide is inside the epoch
text twice; this run said they also memorise rare Tatoeba sentences. `text` takes
the guide out of the epoch text entirely, so the next run reads **docs/244's shape
at twice the width, on an undisturbed learner, with the guide removed from what
gets repeated**. Three questions in one run, and the first of them is the one
docs/245 was supposed to answer and could not.

The proposal is taken as given, as every proposal in this series is.

## The question it did not answer, and the one it did

It did not answer its own question. **`widen` is not a lever the epoch shape can
be read through**, because widening disturbs the learner and the epochs then spend
themselves repairing it. Epoch 1's 24.8 is not learning that docs/244's epoch 1
failed to do; it is 256 fresh channels catching up. The clean test - undisturbed
learner, new text, eight epochs, twice the width - is docs/246, and it is running.

What it did answer is a question nobody asked. **Capacity does not buy
generalisation at this size; it buys memory.** Twice the room, three days, and
the learner is worse on never-told English by perplexity, better by top-1, far
better on the guide, and reciting sentences from seventeen instalments ago. If
the aim is English the learner has never seen, the next 400 MB of checkpoint is
not where it comes from.

## Read, straight

- **The epochs climbed all run and finished behind.** 96.9 → 68.4 over eight
  epochs, against a parent at 65.7. Seventy-six hours to end 2.7 and 5.0 down.
- **The widening is what they were climbing out of.** Told once, the 512-channel
  learner reads 31.2 and 39.2 worse than its 256-channel parent. `--widen` keeps
  what is there and adds untrained width; the epochs pay for the width.
- **The run hit the epoch cap, not patience.** Epoch 7 was still the best and the
  train error was still falling. On the slope, reaching the parent would take
  about fifteen more epochs - a hundred and thirty hours - and the slope is
  flattening.
- **Every accuracy improved and every never-told perplexity got worse.** Guide
  top-1 24.8% → 28.1%, the largest rise in the series, back clear of the
  Witten–Bell trigram; `heldout2k` 24.2% → 24.7% and 46.5% → 47.0%; and
  `heldout2k` perplexity 82.2 → 87.2. Second instalment running where the two
  measures disagree.
- **The room went on remembering.** Thirteen of the hundred prompts are answered
  with verbatim fragments of rare Tatoeba sentences, from six different
  instalments, **none of them this run's**, one of them the non-ASCII line that
  only exists in the record because sample 19 was drawn by hand.
- **`widen` has stopped paying.** +24.0 at 128 → 256, -5.0 at 256 → 512. Fourth
  of five levers now, and the record will not propose it again.
- **docs/245's question is still open and docs/246 asks it properly**, with the
  guide taken out of the repeated text as well.
- **The well is empty after this one.** `sample80k_23.txt` is drawn - 80,000
  sentences, seed 23 - and leaves **2,921** under the series' rule. There is no
  twenty-fourth instalment to draw.

## Status

`tatoeba22_widen.ckpt` is 929,797,496 bytes, 404 MiB more than its parent and
1.84 times its size, for 821 new words and 256 new channels. 53 GB free of 953,
down from 88 at docs/244; none deleted.

`heldout2k` accuracies are now recorded beside the perplexity, so a lever can be
read on either measure: **thirteen rows filled from the logs that kept them**,
`tatoeba14_stride` (docs/234) to this one, the rest left blank rather than
guessed at, and every run from here writes its own. The backfill only wrote a row
whose log agreed with the perplexity already recorded; all thirteen agreed.
Which measure should rank a lever is a decision and remains open - the record
shows both and still ranks on perplexity, as docs/244 set it. 119 phiano tests
pass, the example's six among them.

docs/246 pulls `text` on `tatoeba22_widen`: `sample80k_23.txt` told with the guide
**not** told beside it, recorded as `tatoeba23_text`, everything else this run's -
eight epochs, patience four, stopped on `heldout_dev1k.txt` with `heldout2k.txt`
printed beside it. It is running at Idle. The question is docs/244's, asked where
it can be answered: **at twice the width, on a learner nothing has disturbed, does
the first epoch still hand back what the telling earned?**
