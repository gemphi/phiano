//! The record read back, and the next instalment proposed from it (paper 28).
//!
//! `--propose` prints the record as a table and says which lever to pull
//! next: the one whose last application paid most, measured as the
//! perplexity it took off the instalment it resumed from. **Since docs/244
//! that is read on the never-told register**, the one the runs are stopped
//! on since docs/243, with the guide's test beside it; up to docs/243 it was
//! the other way round, and `curriculum` says why it moved.
//!
//! A lever whose last application paid nothing is not proposed; a lever
//! whose gain halved against its previous application is proposed with that
//! said. Gains are compared at a tenth, and two levers level there are
//! ordered by the guide's test (docs/230), said too. A lever whose last pull
//! moved the two registers against each other and lost on the sum is not
//! proposed, and the proposal says so (docs/237: the guide alone, with the
//! stride on, took 2.2 off its own register and put 22 on the other;
//! docs/244: the text took 5.3 off the never-told one and put 8.4 on the
//! guide's). The proposal is a reading of the record, not a prediction: the
//! engine follows the analysis it is given and anticipates nothing.
//!
//! The levers are named in `data/curriculum/lever.tsv`, each with the lever
//! it is read as: a lever renamed when the learner took it over keeps one
//! series under the new name (`forget` by flag is `stride`'s history since
//! docs/234), so the table shows the record's name and the proposer reads
//! the series. A lever read as `!` is not a lever to pull: a change of
//! measure (`reader`, docs/237; `watch`, docs/244, now that every run is
//! stopped on the never-told register), or the learner's own state, which
//! every checkpoint carries and no run can pull (`stride`, and `forget`
//! before it, docs/238). Its rows are kept, so the next row's gain is read
//! against them, and it is never proposed.

use crate::curriculum::{took_off, Instalment, Measure};

/// The record read back as a table, and the proposal.
pub fn propose(all: &[Instalment]) -> String {
    let mut out = String::from("| instalment | from | lever | text | guide × | top-1 | top-5 | never-told | gain | guide ppl | its gain | doc |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for i in all {
        let pct = |x: f64| match x.is_nan() {
            true => "—".to_string(),
            false => format!("{x:.1}%"),
        };
        let num = |x: f64| match x.is_nan() {
            true => "—".to_string(),
            false => format!("{x:.1}"),
        };
        let took = |on| took_off(i, all, on).map_or("—".to_string(), |g| format!("{g:+.1}"));
        out += &format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            i.name, i.from, i.lever, i.text, i.guide_times, pct(i.top1), pct(i.top5),
            num(i.held), took(Measure::NeverTold), num(i.ppl), took(Measure::Guide), i.doc
        );
    }
    // Each lever's last application and the one before it, a lever's series
    // read under the name `lever.tsv` gives it.
    let mut levers: Vec<String> = all.iter().map(|i| read_as(&i.lever)).filter(|l| l != "!").collect();
    levers.sort_unstable();
    levers.dedup();
    let mut ranked: Vec<(&str, f64, Option<f64>)> = levers
        .iter()
        .filter_map(|lever| {
            let gains: Vec<f64> = all
                .iter()
                .filter(|i| read_as(&i.lever) == *lever)
                .filter_map(|i| took_off(i, all, Measure::NeverTold))
                .collect();
            let last = *gains.last()?;
            let before = gains.len().checked_sub(2).map(|k| gains[k]);
            Some((lever.as_str(), last, before))
        })
        .collect();
    // Gains are compared at the record's resolution, a tenth. A tie on the
    // never-told register is broken by the guide's test (docs/230): the lever
    // whose last pull moved both registers wins, not the first by name.
    ranked.sort_by(|a, b| {
        tenths(b.1).cmp(&tenths(a.1)).then_with(|| tenths(beside(b.0, all)).cmp(&tenths(beside(a.0, all))))
    });
    out += "\n| lever | last gain (never-told) | the one before | the guide's test |\n|---|---|---|---|\n";
    for (lever, last, before) in &ranked {
        out += &format!(
            "| {lever} | {last:+.1} | {} | {} |\n",
            before.map_or("—".into(), |b| format!("{b:+.1}")),
            signed(beside(lever, all))
        );
    }
    // A lever that moved the two registers against each other and lost on
    // the sum of them is not proposed (docs/237, 244).
    let (paid, robbed): (Vec<_>, Vec<_>) = ranked.iter().partition(|(l, g, _)| {
        let h = beside(l, all);
        h.is_nan() || g + h > 0.0
    });
    for (l, g, _) in &robbed {
        out += &format!(
            "\nnot proposed: `{l}` moved the two registers against each other: the never-told one {}, the guide's {}.",
            signed(*g),
            signed(beside(l, all))
        );
    }
    let Some((lever, last, before)) = paid.first().filter(|(_, g, _)| *g > 0.0) else {
        return out + "\nproposal: no lever's last application paid; the record proposes nothing — the next move is a new lever, not a repeat.\n";
    };
    let newest = all.last().map(|i| i.name.as_str()).unwrap_or("-");
    let mut why = format!("its last application took {last:.1} off the never-told register");
    if let Some(b) = before {
        if *last < b / 2.0 {
            why += &format!(", though that is less than half of the {b:.1} before it: the lever is paying less each time, and the guide's share is the first thing to raise beside it");
        }
    }
    let tied: Vec<&str> = paid.iter().skip(1).filter(|(_, g, _)| tenths(*g) == tenths(*last)).map(|(l, _, _)| *l).collect();
    if let Some(other) = tied.first() {
        why += &format!(", level with `{other}` there and ahead of it on the guide's test ({} beside {})", signed(beside(lever, all)), signed(beside(other, all)));
    }
    out += &format!("\nproposal: pull `{lever}` again, resuming `{newest}` — {why}.\n");
    out + &registers(all)
}

/// A gain at the record's resolution, a tenth: what the table shows is what
/// the proposer compares.
fn tenths(x: f64) -> i64 {
    match x.is_nan() {
        true => i64::MIN,
        false => (x * 10.0).round() as i64,
    }
}

/// A signed gain as the tables print it, or a dash where it was not scored.
fn signed(x: f64) -> String {
    match x.is_nan() {
        true => "—".to_string(),
        false => format!("{x:+.1}"),
    }
}

/// The lever a record's lever is read as (`data/curriculum/lever.tsv`):
/// itself unless the file names another, as it does for `forget`, whose rows
/// are `stride`'s history since the checkpoint carries the stride (docs/234).
fn read_as(lever: &str) -> String {
    phistd::lexfile::cached(phiano::data::path("curriculum/lever.tsv"))
        .iter()
        .find_map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            (f.len() >= 2 && f[0] == lever && f[1] != "-").then(|| f[1].to_string())
        })
        .unwrap_or_else(|| lever.to_string())
}

/// What a lever's last scored application took off the guide's test, the
/// measure read beside the one levers are ranked by; NaN when neither it nor
/// its parent was scored there.
fn beside(lever: &str, all: &[Instalment]) -> f64 {
    all.iter()
        .rev()
        .filter(|i| read_as(&i.lever) == lever)
        .find_map(|i| took_off(i, all, Measure::Guide))
        .unwrap_or(f64::NAN)
}

/// Whether the newest instalment moved the guide's test with the never-told
/// register or against it (docs/217, 221, 244): said when both it and the
/// one it resumed from were scored on each.
fn registers(all: &[Instalment]) -> String {
    let Some(i) = all.last() else { return String::new() };
    let (Some(g), Some(h)) = (took_off(i, all, Measure::NeverTold), took_off(i, all, Measure::Guide)) else {
        return String::new();
    };
    let how = match (g > 0.0) == (h > 0.0) {
        true => "with",
        false => "against",
    };
    format!("registers: `{}` moved the guide's test {how} the never-told register ({h:+.1} beside {g:+.1}).\n", i.name)
}

#[cfg(test)]
mod tests {
    use super::propose;
    use crate::curriculum::Instalment;

    fn row(name: &str, from: &str, lever: &str, ppl: f64, held: f64) -> Instalment {
        Instalment { name: name.into(), from: from.into(), lever: lever.into(), text: "-".into(), guide_times: 1, epochs: 8, top1: 20.0, top5: 40.0, ppl, doc: "0".into(), held }
    }

    /// The change docs/244 made: the never-told register is the measure, so
    /// a lever that paid it and cost the guide's test outranks one that did
    /// the reverse. Read the old way round, `widen` here would have won.
    #[test]
    fn the_never_told_register_is_what_a_lever_is_ranked_by() {
        let all = vec![
            row("a", "-", "guide", 80.0, 100.0),
            row("b", "a", "text+guide", 88.0, 90.0),
            row("c", "b", "widen", 80.0, 98.0),
        ];
        let out = propose(&all);
        let (text, widen) = (out.find("| text+guide |").unwrap(), out.find("| widen |").unwrap());
        assert!(text < widen, "text+guide ranks above widen: {out}");
        assert!(out.contains("proposal: pull `text+guide` again"), "{out}");
        assert!(out.contains("took 10.0 off the never-told register"), "{out}");
    }

    #[test]
    fn a_lever_that_moved_the_registers_against_each_other_is_not_proposed() {
        let all = vec![
            row("a", "-", "guide", 80.0, 100.0),
            row("b", "a", "text+guide", 79.0, 99.0),
            row("c", "b", "guide", 59.0, 120.0),
        ];
        let out = propose(&all);
        assert!(out.contains("not proposed: `guide` moved the two registers against each other: the never-told one -21.0, the guide's +20.0"), "{out}");
        assert!(out.contains("proposal: pull `text+guide` again"), "{out}");
    }

    /// The learner's state is not a lever: `stride` is carried in every
    /// checkpoint (docs/235), so the record must not propose pulling it
    /// however well its rows read (docs/238).
    #[test]
    fn the_learners_own_state_is_not_proposed() {
        let all = vec![
            row("a", "-", "guide", 80.0, 100.0),
            row("b", "a", "stride", 76.0, 96.0),
            row("c", "b", "text+guide", 75.9, 95.9),
        ];
        let out = propose(&all);
        assert!(!out.contains("pull `stride`"), "{out}");
        assert!(!out.contains("pull `forget`"), "{out}");
        assert!(out.contains("proposal: pull `text+guide` again"), "{out}");
    }

    /// A change of measure is kept so the next row's gain is read against
    /// it, and never proposed: `reader` since docs/237, and `watch` since
    /// docs/244, every run being stopped on the never-told register now.
    #[test]
    fn a_change_of_measure_is_kept_but_never_proposed() {
        let all = vec![
            row("a", "-", "guide", 80.0, 100.0),
            row("a_words", "a", "reader", 70.0, 98.0),
            row("a_watch", "a_words", "watch", 69.0, 97.0),
            row("b", "a_watch", "text+guide", 68.5, 96.5),
        ];
        let out = propose(&all);
        assert!(!out.contains("pull `reader`"), "{out}");
        assert!(!out.contains("pull `watch`"), "{out}");
        assert!(out.contains("proposal: pull `text+guide` again"), "{out}");
    }
}
