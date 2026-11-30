# The show — what phiano demonstrates, and how to run it

In Phient's world, a word (w) is a seed: what it relates to, under what conditions (c), grows from it. The Phical paradigm, X ⇒ Y, drives and composes Phient's Phasor Language Models: Phinet, Phiano, PhiTon. Phical stores no point: a word is 32–64 relations, each a complex phasor on a closed circle with a count; meaning is a side effect of pairs of words moving under a condition.

`examples/show` is one run that puts every part of the system on one page, every number from that run and nothing tuned to the registers it shows. It demonstrates three things in order, with the honest contrast beside each.

## What it shows

**1. Learning as it is told.** The learner's `tell` is the online pass: each sentence steps the phasors the moment it is heard — no epochs, nothing retrained (docs/244: telling generalises, repeating memorises). The show measures a register it has never seen, tells it ONCE, timed, and measures again; and it measures a SECOND register it is never told, before and after, because that is where the claim lives: did telling one thing make it better at another? The smoothed Witten–Bell trigram, told the same, is the contrast line — a count memorises what it is told and nothing else.

**2. Fluency, before and after.** The hundred sayings of `data/person/prompt.txt` are gone on from before and after the telling, and the page says how many changed and shows twelve.

**3. The ladder ends in the compiler.** An instruction becomes a BCPL program the judge runs (docs/199, 201): what must be computed is computed, not recalled.

## The run that matters — on the machine, from the kept checkpoint

```
cargo run --release -p phiano --example show -- --resume tatoeba21_watch.ckpt --fresh <new register>.txt --heldout heldout2k.txt --out crates/phiano/docs/phiano/show_<name>.md
```

docs/244 measured, on that checkpoint, telling 117k fresh sentences take the never-told registers from 68.7 to 65.7 and 87.5 to 82.2 in 29 minutes. The show reproduces that measurement on any fresh text, and prints the sayings' swing beside it.

## The small-model run — taped in the sandbox, 2026-11-30

A learner taught only the guide (19,958 sentences, 256 channels, one pass, 27 s), told `crick.txt` (2,557 sentences it had never seen) once, in 1.5 s, with the guide's last tenth (1,744 sentences) held out and never told:

| register | learner perplexity | learner top-1 | trigram perplexity | trigram top-1 |
|---|---|---|---|---|
| fresh, before | 916.9 | 5.5% | 560.7 | 7.9% |
| fresh, after telling | **217.1** | **19.7%** | 5.2 | 60.7% |
| held-out, before | 573.8 | 8.6% | 136.5 | 20.8% |
| held-out, after telling (never told) | **1469.0** | 6.3% | 144.2 | 20.5% |

Read straight. The new register is ADOPTED in 1.5 s — perplexity down four times, top-1 up three and a half, 85 of the 100 sayings swing into its voice ("i wish i" → *would be the gcc summit*; "as the film" → *compiler for bcpl*) — which is the first half of the condition of satisfaction: learn a person from a little, on the fly. And the small model pays for it with the second half: the guide's held-out register goes from 573.8 to 1469.0 — telling Crick interfered with its English. The trigram shows the other failure: it memorises the fresh text (5.2) and learns nothing it can carry (held-out 136.5 → 144.2). The stride (docs/214, 231–239) is the lever for keeping while learning, and it is a lever for a sure, RESUMED learner: from scratch it only destabilises (stride 2,000 read 87,064 before the fresh text was told), so this run keeps stride 0 and the interference as read. The kept checkpoint on the machine is where keeping-while-learning is measured, and docs/244 measured it gaining.

The compiler end: *count the sentences told* compiled and returned 2,557 in 33,254 steps.

## Status

2026-11-30. `examples/show/main.rs` (flags: `--guide | --resume`, `--fresh`, `--heldout`, `--prompts`, `--words`, `--channels`, `--stride`, `--out`); reuses `examples/learner/counting.rs` for the trigram. The container's mirror was rebuilt from the machine's tree (docs/244) and GitHub (phiano at 282aa27 is 36 rounds behind the machine; the pin should be pushed).
