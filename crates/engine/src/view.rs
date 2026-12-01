//! What one player is allowed to see. Hiding other boards is enforced here, by the host
//! never sending them, so every transport gets it for free.

use serde::Serialize;

use crate::model::*;
use crate::room::Room;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// Host clock, so clients can line up clip progress.
    pub now: u64,
    pub code: String,
    pub you: String,
    pub host_id: String,
    pub phase: Phase,
    pub settings: Settings,
    pub playlist: Option<PlaylistSummary>,
    /// Songs in this game.
    pub n: usize,
    pub idx: usize,
    pub half: usize,
    /// Songs revealed so far (all of them at results).
    pub songs: Vec<Track>,
    pub play: Option<Play>,
    pub clip_done: bool,
    /// Host clock time think time runs out, while it's running.
    pub think_ends_at: Option<u64>,
    /// True right after this player's current song was placed for them.
    pub auto_placed: bool,
    /// The spot this player has selected for the current song (used if time runs out).
    pub selected: Option<usize>,
    pub advancing: bool,
    pub players: Vec<PlayerView>,
    pub results: Option<Vec<ResultRow>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlaylistSummary {
    pub name: String,
    pub count: usize,
    /// A sample of the playlist's album covers, for backgrounds.
    pub covers: Vec<String>,
    /// A sample of the playlist's main artist ids, for background photos.
    pub artists: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerView {
    pub id: String,
    pub name: String,
    pub online: bool,
    /// Has locked in the current song.
    pub placed: bool,
    /// `None` while hidden.
    pub slots: Option<Slots>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Slots {
    /// Which song sits in each spot.
    Full(Vec<Option<usize>>),
    /// Only whether each spot is taken.
    Occupancy(Vec<bool>),
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultRow {
    /// Index into `songs`.
    pub song: usize,
    /// Each player's spot for this song (1-based), in player order.
    pub spots: Vec<Option<usize>>,
    pub avg: f64,
    pub spread: usize,
    pub unanimous: bool,
    pub divisive: bool,
}

impl Room {
    pub fn view(&self, pid: &str, now: u64) -> View {
        let show_all = self.phase == Phase::Results;
        let n = self.songs.len();
        let half = n / 2;
        let show_occupancy = self.phase == Phase::Playing
            && match self.settings.boards {
                Boards::Hidden => false,
                Boards::Halfway => self.idx >= half,
                Boards::Always => true,
            };
        let visible = match self.phase {
            Phase::Lobby => 0,
            Phase::Results => n,
            Phase::Playing => (self.idx + 1).min(n),
        };
        let players = self
            .players
            .iter()
            .map(|p| PlayerView {
                id: p.id.clone(),
                name: p.name.clone(),
                online: p.online,
                placed: self.phase == Phase::Playing && self.placed_current(p),
                // Own board always. Others, while playing: per `settings.boards`, nothing or
                // which spots are taken (not by what, and not counting the song being placed
                // right now). Everything at results.
                slots: if p.id == pid || show_all {
                    Some(Slots::Full(p.slots.clone()))
                } else if show_occupancy {
                    Some(Slots::Occupancy(p.slots.iter().map(|s| s.is_some_and(|i| i != self.idx)).collect()))
                } else {
                    None
                },
            })
            .collect();
        View {
            now,
            code: self.code.clone(),
            you: pid.to_string(),
            host_id: self.host_id.clone(),
            phase: self.phase,
            settings: self.settings.clone(),
            playlist: self.playlist.as_ref().map(|p| PlaylistSummary {
                name: p.name.clone(),
                count: p.tracks.len(),
                covers: sample_covers(&p.tracks),
                artists: sample_artists(&p.tracks),
            }),
            n,
            idx: self.idx,
            half,
            songs: self.songs[..visible].iter().map(|s| s.track.clone()).collect(),
            play: if self.phase == Phase::Playing { self.play.clone() } else { None },
            clip_done: self.clip_done,
            think_ends_at: if self.phase == Phase::Playing { self.think_ends_at() } else { None },
            auto_placed: self.phase == Phase::Playing
                && self.player(pid).is_some_and(|p| p.auto_placed == Some(self.idx)),
            selected: if self.phase == Phase::Playing {
                self.player(pid).and_then(|p| p.tentative).filter(|&(song, _)| song == self.idx).map(|(_, slot)| slot)
            } else {
                None
            },
            advancing: self.advancing(),
            players,
            results: show_all.then(|| self.results()),
        }
    }

    /// Group ranking: songs by average spot, with the unanimous and most divisive ones flagged.
    pub fn results(&self) -> Vec<ResultRow> {
        let multi = self.players.len() > 1;
        let mut rows: Vec<ResultRow> = (0..self.songs.len())
            .map(|si| {
                let spots: Vec<Option<usize>> = self
                    .players
                    .iter()
                    .map(|p| p.slots.iter().position(|s| *s == Some(si)).map(|k| k + 1))
                    .collect();
                let placed: Vec<usize> = spots.iter().flatten().copied().collect();
                let avg = if placed.is_empty() { f64::MAX } else { placed.iter().sum::<usize>() as f64 / placed.len() as f64 };
                let spread = match (placed.iter().max(), placed.iter().min()) {
                    (Some(hi), Some(lo)) => hi - lo,
                    _ => 0,
                };
                ResultRow { song: si, spots, avg, spread, unanimous: false, divisive: false }
            })
            .collect();
        rows.sort_by(|a, b| a.avg.total_cmp(&b.avg));
        let max_spread = rows.iter().map(|r| r.spread).max().unwrap_or(0);
        for r in &mut rows {
            r.unanimous = multi && r.spread == 0;
            r.divisive = multi && max_spread > 0 && r.spread == max_spread;
        }
        rows
    }
}

/// Up to `COVER_SAMPLE` distinct album covers, in playlist order.
fn sample_covers(tracks: &[Track]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    tracks
        .iter()
        .map(|t| if t.art.is_empty() { &t.thumb } else { &t.art })
        .filter(|u| !u.is_empty() && seen.insert(u.as_str()))
        .take(crate::rules::COVER_SAMPLE)
        .cloned()
        .collect()
}

/// Up to `COVER_SAMPLE` distinct main-artist ids, in playlist order.
fn sample_artists(tracks: &[Track]) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    tracks
        .iter()
        .map(|t| &t.artist_id)
        .filter(|id| !id.is_empty() && seen.insert(id.as_str()))
        .take(crate::rules::COVER_SAMPLE)
        .cloned()
        .collect()
}
