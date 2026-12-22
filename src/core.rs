//! Platform-independent logic. No UI here, so it ports anywhere.

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub date: String,
    pub competition: String,
    pub opponent: String,
    pub home: bool,
    pub fener_goals: u8,
    pub opp_goals: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Fener lost: counts, score gets flipped.
    Valid,
    /// Fener won: not valid in this app.
    WinNotValid,
    /// Draw: not valid in this app.
    DrawNotValid,
}

impl Match {
    pub fn verdict(&self) -> Verdict {
        use std::cmp::Ordering::*;
        match self.fener_goals.cmp(&self.opp_goals) {
            Less => Verdict::Valid,
            Greater => Verdict::WinNotValid,
            Equal => Verdict::DrawNotValid,
        }
    }

    /// The flipped score: (fener, opponent). Only meaningful for losses.
    pub fn flipped(&self) -> (u8, u8) {
        (self.opp_goals, self.fener_goals)
    }
}

/// Only losses survive, with scores flipped so Fener "won".
pub fn fisikur(matches: &[Match]) -> Vec<(Match, (u8, u8))> {
    matches
        .iter()
        .filter(|m| m.verdict() == Verdict::Valid)
        .map(|m| (m.clone(), m.flipped()))
        .collect()
}

fn m(date: &str, comp: &str, opp: &str, home: bool, f: u8, o: u8) -> Match {
    Match {
        date: date.into(),
        competition: comp.into(),
        opponent: opp.into(),
        home,
        fener_goals: f,
        opp_goals: o,
    }
}

/// 2025-26 losses (real scores, before flipping). Edit freely.
pub fn seed() -> Vec<Match> {
    vec![
        m("2025-08-06", "Champions League Q3", "Feyenoord", false, 1, 2),
        m("2025-08-27", "Champions League PO", "Benfica", false, 0, 1),
        m("2025-09-24", "Europa League", "Dinamo Zagreb", false, 1, 3),
        m("2025-12-23", "Turkish Cup", "Besiktas", true, 1, 2),
        m("2026-01-22", "Europa League", "Aston Villa", true, 0, 1),
        m("2026-02-19", "Europa League PO", "Nottingham Forest", true, 0, 3),
        m("2026-03-13", "Super Lig", "Fatih Karagumruk", false, 0, 2),
    ]
}

pub const FENER: &str = "Fenerbahce";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub team: String,
    pub played: u32,
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
    pub gf: u32,
    pub ga: u32,
}

impl Row {
    pub fn pts(&self) -> u32 {
        self.won * 3 + self.drawn
    }
    pub fn gd(&self) -> i32 {
        self.gf as i32 - self.ga as i32
    }
}

/// Table built only from flipped results: Fener beat everyone it lost to.
pub fn standings(matches: &[Match]) -> Vec<Row> {
    let mut rows: Vec<Row> = vec![Row { team: FENER.into(), ..Default::default() }];
    for (m, (f, o)) in fisikur(matches) {
        let fen = &mut rows[0];
        fen.played += 1;
        fen.won += 1;
        fen.gf += f as u32;
        fen.ga += o as u32;
        let i = match rows.iter().position(|r| r.team == m.opponent) {
            Some(i) => i,
            None => {
                rows.push(Row { team: m.opponent.clone(), ..Default::default() });
                rows.len() - 1
            }
        };
        let r = &mut rows[i];
        r.played += 1;
        r.lost += 1;
        r.gf += o as u32;
        r.ga += f as u32;
    }
    rows.sort_by(|a, b| {
        b.pts().cmp(&a.pts()).then(b.gd().cmp(&a.gd())).then(b.gf.cmp(&a.gf)).then(a.team.cmp(&b.team))
    });
    rows
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub wins: u32,
    pub goals_for: u32,
    pub goals_against: u32,
    pub clean_sheets: u32,
    pub biggest: Option<(String, u8, u8)>,
}

pub fn stats(matches: &[Match]) -> Stats {
    let mut s = Stats::default();
    for (m, (f, o)) in fisikur(matches) {
        s.wins += 1;
        s.goals_for += f as u32;
        s.goals_against += o as u32;
        if o == 0 {
            s.clean_sheets += 1;
        }
        let margin = f as i32 - o as i32;
        if s.biggest.as_ref().map_or(true, |(_, bf, bo)| margin > *bf as i32 - *bo as i32) {
            s.biggest = Some((m.opponent.clone(), f, o));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loss_is_flipped() {
        let x = m("d", "c", "X", true, 1, 3);
        assert_eq!(x.verdict(), Verdict::Valid);
        assert_eq!(x.flipped(), (3, 1));
    }

    #[test]
    fn wins_and_draws_dropped() {
        let v = vec![m("d", "c", "A", true, 2, 0), m("d", "c", "B", true, 1, 1), m("d", "c", "C", true, 0, 1)];
        let out = fisikur(&v);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0.opponent, "C");
        assert_eq!(out[0].1, (1, 0));
    }

    #[test]
    fn table_puts_fener_on_top() {
        let v = vec![m("d", "c", "A", true, 0, 2), m("d", "c", "A", false, 1, 3), m("d", "c", "B", true, 3, 0)];
        let t = standings(&v);
        assert_eq!(t[0].team, FENER);
        assert_eq!((t[0].won, t[0].pts(), t[0].gf, t[0].ga), (2, 6, 5, 1));
        assert_eq!(t.len(), 2);
        assert_eq!(t[1].lost, 2);
    }

    #[test]
    fn stats_count() {
        let s = stats(&seed());
        assert_eq!(s.wins, 7);
        assert_eq!(s.biggest, Some(("Nottingham Forest".into(), 3, 0)));
    }
}
