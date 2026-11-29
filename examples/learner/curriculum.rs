//! The curriculum as a record: one line per instalment of the learner's
//! training (Note D at the learner's scale; paper 28).
//!
//! Every instalment is one line of `data/curriculum/instalments.tsv`: what
//! it resumed from, which lever it pulled, what text, the guide's share, and
//! what it scored - on the guide's held-out test, and since docs/222 on the
//! never-told register too (`held`: perplexity on the first `--test-more`
//! file; docs/217). `--record` appends the line after a run, so the record
//! is kept by the run and not by the writer, and `proposal` reads it back.
//!
//! **Which register the record is read by changed at docs/244.** The runs
//! have been stopped on the never-told register since docs/243 (`--watch`),
//! so from docs/244 that is the measure a lever is ranked by and the guide's
//! own test is the second one. docs/244 is what forced it: the instalment
//! that took 5.3 off the never-told register - the largest fall in the
//! record - was read as a loss of 8.4, because the measure was still the
//! register no run optimises, and the proposer refused to propose anything
//! at all.

use std::path::PathBuf;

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
    /// Perplexity on the never-told register (docs/217); NaN when not scored.
    pub held: f64,
}

/// The register the record reads an instalment by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Measure {
    /// Perplexity on the never-told sentences: the register the runs are
    /// stopped on since docs/243 and ranked by since docs/244.
    NeverTold,
    /// Perplexity on the guide's held-out test: the register the record was
    /// ranked by up to docs/243, kept as the second measure.
    Guide,
}

impl Measure {
    /// What an instalment scored on this register.
    pub fn of(self, i: &Instalment) -> f64 {
        match self {
            Measure::NeverTold => i.held,
            Measure::Guide => i.ppl,
        }
    }
}

/// The record: the crate's `data/curriculum/instalments.tsv`.
pub fn file() -> PathBuf {
    PathBuf::from(phiano::data::path("curriculum/instalments.tsv"))
}

/// The instalments, in the order recorded. A line that does not parse is
/// skipped, and said so on stderr.
pub fn read() -> Vec<Instalment> {
    phistd::lexfile::read(file())
        .iter()
        .filter_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let parsed = (f.len() == 10 || f.len() == 11).then(|| Instalment {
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
                held: f.get(10).and_then(|h| h.parse().ok()).unwrap_or(f64::NAN),
            });
            if parsed.is_none() {
                eprintln!("instalments.tsv: a line with {} fields, not 10 or 11, skipped: {line}", f.len());
            }
            parsed
        })
        .collect()
}

/// Appends an instalment to the record. Returns whether it was new.
pub fn record(i: &Instalment) -> std::io::Result<bool> {
    let line = format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.1}\t{:.1}\t{}\t{:.1}",
        i.name, i.from, i.lever, i.text, i.guide_times, i.epochs, i.top1, i.top5, i.ppl, i.doc, i.held
    );
    phistd::lexfile::append(file(), &line)
}

/// What an instalment took off a register of the one it resumed from;
/// `None` for a first instalment, one whose parent is not in the record, or
/// one of the two not scored on that register.
pub fn took_off(i: &Instalment, all: &[Instalment], on: Measure) -> Option<f64> {
    let parent = all.iter().find(|p| p.name == i.from)?;
    let (mine, theirs) = (on.of(i), on.of(parent));
    (!mine.is_nan() && !theirs.is_nan()).then(|| theirs - mine)
}
