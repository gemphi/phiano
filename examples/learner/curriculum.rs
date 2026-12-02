//! The curriculum as a record: one line per instalment of the learner's
//! training (Note D at the learner's scale; paper 28).
//!
//! Every instalment is one line of `data/curriculum/instalments.tsv`: what
//! it resumed from, which lever it pulled, what text, the guide's share, and
//! what it scored - on the guide's held-out test, and since docs/222 on the
//! never-told register too (`held`: the first `--test-more` file; docs/217).
//! `--record` appends the line after a run, so the record is kept by the run
//! and not by the writer, and `proposal` reads it back.
//!
//! **Which register the record is read by changed at docs/244.** The runs
//! have been stopped on the never-told register since docs/243 (`--watch`),
//! so from docs/244 that is the measure a lever is ranked by and the guide's
//! own test is the second one. docs/244 is what forced it: the instalment
//! that took 5.3 off the never-told register - the largest fall in the
//! record - was read as a loss of 8.4, because the measure was still the
//! register no run optimises, and the proposer refused to propose anything
//! at all.
//!
//! **What the never-told register says grew at docs/245.** It held only
//! perplexity, and twice running - docs/244 and docs/245 - the perplexity
//! and the accuracies on the very same sentences have pointed opposite ways,
//! each time with the perplexity-led reading discarding what improved. So
//! the record now carries the two accuracies beside the perplexity, filled
//! from the logs that kept them and blank where no log did, and the proposer
//! prints all three. Which of them should rank a lever is a decision, not a
//! mechanical change: it is not taken here, and the ranking is docs/244's.

use std::path::PathBuf;

/// What the never-told register said about a checkpoint: its perplexity and
/// its two accuracies, NaN apiece where the run did not score it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub ppl: f64,
    pub top1: f64,
    pub top5: f64,
}

impl Held {
    /// Not scored on the never-told register at all.
    pub fn none() -> Self {
        Self { ppl: f64::NAN, top1: f64::NAN, top5: f64::NAN }
    }
}

/// One instalment: one line of the record.
#[derive(Clone, Debug, PartialEq)]
pub struct Instalment {
    pub name: String,
    pub from: String,
    pub lever: String,
    pub text: String,
    pub guide_times: usize,
    pub epochs: usize,
    pub top1: f64,
    pub top5: f64,
    pub ppl: f64,
    pub doc: String,
    /// What the never-told register said (docs/217, widened at docs/245).
    pub held: Held,
}

/// A register the record holds an instalment's score on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Measure {
    /// Perplexity on the never-told sentences: the register the runs are
    /// stopped on since docs/243 and ranked by since docs/244.
    NeverTold,
    /// Top-1 on those same never-told sentences, recorded since docs/245 and
    /// shown beside the perplexity, never ranked by: the two have disagreed
    /// twice running, and choosing between them is docs/245's open decision.
    NeverToldTop1,
    /// Perplexity on the guide's held-out test: the register the record was
    /// ranked by up to docs/243, kept as the second measure.
    Guide,
}

impl Measure {
    /// What an instalment scored on this register.
    pub fn of(self, i: &Instalment) -> f64 {
        match self {
            Measure::NeverTold => i.held.ppl,
            Measure::NeverToldTop1 => i.held.top1,
            Measure::Guide => i.ppl,
        }
    }

    /// A gain on this register, read so that more is always better: a
    /// perplexity falls, an accuracy rises.
    fn gain(self, mine: f64, theirs: f64) -> f64 {
        match self {
            Measure::NeverToldTop1 => mine - theirs,
            Measure::NeverTold | Measure::Guide => theirs - mine,
        }
    }
}

/// The record: the crate's `data/curriculum/instalments.tsv`.
pub fn file() -> PathBuf {
    PathBuf::from(phiano::data::path("curriculum/instalments.tsv"))
}

/// The instalments, in the order recorded. A line that does not parse is
/// skipped, and said so on stderr. The never-told fields are read where the
/// line has them: a row recorded before docs/245 carries only the
/// perplexity, and a row recorded before docs/222 carries none of the three.
pub fn read() -> Vec<Instalment> {
    phistd::lexfile::read(file())
        .iter()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let at = |n: usize| f.get(n).and_then(|x| x.parse().ok()).unwrap_or(f64::NAN);
            let parsed = (10..=13).contains(&f.len()).then(|| Instalment {
                name: f[0].into(),
                from: f[1].into(),
                lever: f[2].into(),
                text: f[3].into(),
                guide_times: f[4].parse().unwrap_or(0),
                epochs: f[5].parse().unwrap_or(0),
                top1: f[6].parse().unwrap_or(f64::NAN),
                top5: f[7].parse().unwrap_or(f64::NAN),
                ppl: f[8].parse().unwrap_or(f64::NAN),
                doc: f[9].into(),
                held: Held { ppl: at(10), top1: at(11), top5: at(12) },
            });
            if parsed.is_none() {
                eprintln!("instalments.tsv: a line with {} fields, not 10 to 13, skipped: {line}", f.len());
            }
            parsed
        })
        .collect()
}

/// Appends an instalment to the record. Returns whether it was new.
pub fn record(i: &Instalment) -> std::io::Result<bool> {
    let line = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{}\t{:.1}\t{:.1}\t{:.1}",
        i.name, i.from, i.lever, i.text, i.guide_times, i.epochs, i.top1, i.top5, i.ppl, i.doc,
        i.held.ppl, i.held.top1, i.held.top5
    );
    phistd::lexfile::append(file(), &line)
}

/// What an instalment took off a register of the one it resumed from, read so
/// that more is always better; `None` for a first instalment, one whose
/// parent is not in the record, or one of the two not scored on that
/// register.
pub fn took_off(i: &Instalment, all: &[Instalment], on: Measure) -> Option<f64> {
    let parent = all.iter().find(|p| p.name == i.from)?;
    let (mine, theirs) = (on.of(i), on.of(parent));
    (!mine.is_nan() && !theirs.is_nan()).then(|| on.gain(mine, theirs))
}
