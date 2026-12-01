//! The room state machine. Whoever hosts (a desktop app, a VPS) owns one `Room`,
//! feeds it actions and the current time, and calls `tick` when `next_deadline` passes.

use serde::{Deserialize, Serialize};

use crate::model::*;
use crate::rng::Rng;
use crate::rules::*;

/// What a player can ask the room to do.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    Settings { settings: SettingsInput },
    Playlist { name: Option<String>, tracks: Vec<TrackInput> },
    Start,
    Place { slot: i64 },
    /// The spot a player is leaning towards (or `None`), used if their think time runs out.
    Select { slot: Option<i64> },
    Skip,
    EndClip,
    EndGame,
    Lobby,
    Kick { target: String },
    Leave,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub code: String,
    pub host_id: String,
    /// In join order; the first one takes over if the host leaves.
    pub players: Vec<Player>,
    pub phase: Phase,
    pub settings: Settings,
    pub playlist: Option<Playlist>,
    pub songs: Vec<Song>,
    /// Index of the song being placed.
    pub idx: usize,
    pub play: Option<Play>,
    play_seq: u64,
    pub clip_done: bool,
    /// Extra ms added by "skip ahead" for the current song.
    nudge_ms: u64,
    /// When the current clip ends (host clock).
    clip_ends_at: Option<u64>,
    /// When think time runs out and anyone still deciding is placed automatically.
    think_ends_at: Option<u64>,
    /// When the next song starts, once the clip is over and everyone placed.
    advance_at: Option<u64>,
    rng: Rng,
}

fn need(cond: bool, msg: &str) -> Result<(), GameError> {
    if cond { Ok(()) } else { Err(GameError(msg.into())) }
}

impl Room {
    pub fn new(code: String, host_id: String, host_name: &str, settings: Settings, seed: u64) -> Self {
        let mut room = Self {
            code,
            host_id: host_id.clone(),
            players: Vec::new(),
            phase: Phase::Lobby,
            settings,
            playlist: None,
            songs: Vec::new(),
            idx: 0,
            play: None,
            play_seq: 0,
            clip_done: false,
            nudge_ms: 0,
            clip_ends_at: None,
            think_ends_at: None,
            advance_at: None,
            rng: Rng::new(seed),
        };
        room.add_player(host_id, host_name);
        room
    }

    pub fn player(&self, id: &str) -> Option<&Player> {
        self.players.iter().find(|p| p.id == id)
    }

    pub fn is_host(&self, id: &str) -> bool {
        self.host_id == id
    }

    pub fn join(&mut self, id: String, name: &str) -> Result<(), GameError> {
        need(self.player(&id).is_none(), "You're already in this room.")?;
        need(self.phase != Phase::Playing, "That game already started. Join after this round.")?;
        need(self.players.len() < MAX_PLAYERS, "That room is full.")?;
        self.add_player(id, name);
        Ok(())
    }

    fn add_player(&mut self, id: String, name: &str) {
        let name = text(Some(name), NAME_MAX).trim().to_string();
        let name = if name.is_empty() { format!("Player {}", self.players.len() + 1) } else { name };
        self.players.push(Player { id, name, slots: Vec::new(), online: true, tentative: None, auto_placed: None });
    }

    /// The transport reports connects and disconnects here.
    pub fn set_online(&mut self, id: &str, online: bool) {
        if let Some(p) = self.players.iter_mut().find(|p| p.id == id) {
            p.online = online;
        }
    }

    pub fn act(&mut self, actor: &str, action: Action, now: u64) -> Result<Effect, GameError> {
        need(self.player(actor).is_some(), "You are not in this room.")?;
        let host = self.is_host(actor);
        let playing = self.phase == Phase::Playing;
        match action {
            Action::Settings { settings } => {
                need(host && !playing, "Only the host can change rules between games.")?;
                self.settings = settings.clean(&self.settings);
            }
            Action::Playlist { name, tracks } => {
                need(host && !playing, "Only the host can pick the playlist.")?;
                let tracks: Vec<Track> =
                    tracks.iter().take(MAX_PLAYLIST_TRACKS).filter_map(TrackInput::clean).collect();
                need(tracks.len() >= MIN_TRACKS, "That playlist needs at least 3 playable songs.")?;
                let name = text(name.as_deref(), TEXT_MAX);
                self.playlist = Some(Playlist { name: if name.is_empty() { "Playlist".into() } else { name }, tracks });
            }
            Action::Start => {
                need(host && !playing, "Only the host can start.")?;
                let Some(playlist) = &self.playlist else { return Err(GameError("Load a playlist first.".into())) };
                let mut tracks = playlist.tracks.clone();
                self.rng.shuffle(&mut tracks);
                tracks.truncate(self.settings.count as usize);
                let clip_ms = self.clip_ms();
                self.songs = tracks
                    .into_iter()
                    .map(|track| {
                        let room_left = track.dur.saturating_sub(clip_ms);
                        let random_start_ms = (self.rng.unit() * room_left as f64) as u64;
                        Song { track, random_start_ms }
                    })
                    .collect();
                let n = self.songs.len();
                for p in &mut self.players {
                    p.slots = vec![None; n];
                }
                self.start_song(0, now);
            }
            Action::Place { slot } => {
                need(playing, "Not placing songs right now.")?;
                let idx = self.idx;
                let p = self.players.iter_mut().find(|p| p.id == actor).expect("checked above");
                need(!p.slots.contains(&Some(idx)), "You've already placed this song.")?;
                let k = usize::try_from(slot).ok().filter(|&k| k < p.slots.len() && p.slots[k].is_none());
                let Some(k) = k else { return Err(GameError("That spot is taken.".into())) };
                p.slots[k] = Some(idx);
                p.tentative = None;
                self.check_advance(now);
            }
            Action::Select { slot } => {
                need(playing, "Not placing songs right now.")?;
                let idx = self.idx;
                let p = self.players.iter_mut().find(|p| p.id == actor).expect("checked above");
                p.tentative = slot.and_then(|s| usize::try_from(s).ok()).map(|s| (idx, s));
            }
            Action::Skip => {
                need(host && playing && !self.clip_done, "Only the host can skip ahead.")?;
                self.nudge_ms += SKIP_MS;
                self.start_clip(now);
            }
            Action::EndClip => {
                need(host && playing, "Only the host can end the clip.")?;
                self.end_clip(now);
            }
            Action::EndGame => {
                need(host && playing, "Only the host can end the game.")?;
                self.clear_timers();
                self.phase = Phase::Lobby;
                self.play = None;
            }
            Action::Lobby => {
                need(host && self.phase == Phase::Results, "Only the host can do that.")?;
                self.phase = Phase::Lobby;
            }
            Action::Kick { target } => {
                need(host && target != actor, "Only the host can remove players.")?;
                let before = self.players.len();
                self.players.retain(|p| p.id != target);
                if self.players.len() == before {
                    return Ok(Effect::None);
                }
                self.check_advance(now);
                return Ok(Effect::Kicked(target));
            }
            Action::Leave => {
                self.players.retain(|p| p.id != actor);
                if host {
                    let Some(next) = self.players.first() else {
                        self.clear_timers();
                        return Ok(Effect::Closed);
                    };
                    self.host_id = next.id.clone();
                }
                self.check_advance(now);
            }
        }
        Ok(Effect::None)
    }

    /// Run any deadline that has passed. Returns true if the room changed.
    pub fn tick(&mut self, now: u64) -> bool {
        let mut changed = false;
        if self.clip_ends_at.is_some_and(|t| now >= t) {
            self.end_clip(now);
            changed = true;
        }
        if self.think_ends_at.is_some_and(|t| now >= t + THINK_GRACE_MS) {
            self.think_ends_at = None;
            self.auto_place(now);
            changed = true;
        }
        if self.advance_at.is_some_and(|t| now >= t) {
            self.advance_at = None;
            let next = self.idx + 1;
            if next >= self.songs.len() {
                self.phase = Phase::Results;
                self.play = None;
            } else {
                self.start_song(next, now);
            }
            changed = true;
        }
        changed
    }

    /// The earliest time `tick` has work to do.
    pub fn next_deadline(&self) -> Option<u64> {
        let think = self.think_ends_at.map(|t| t + THINK_GRACE_MS);
        [self.clip_ends_at, think, self.advance_at].into_iter().flatten().min()
    }

    /// When think time runs out for players, if it's running. Undecided players are placed
    /// `THINK_GRACE_MS` after this.
    pub fn think_ends_at(&self) -> Option<u64> {
        self.think_ends_at
    }

    pub fn advancing(&self) -> bool {
        self.advance_at.is_some()
    }

    pub fn placed_current(&self, p: &Player) -> bool {
        p.slots.contains(&Some(self.idx))
    }

    fn all_placed(&self) -> bool {
        self.players.iter().all(|p| self.placed_current(p))
    }

    fn clip_ms(&self) -> u64 {
        u64::from(self.settings.clip) * 1000
    }

    fn clear_timers(&mut self) {
        self.clip_ends_at = None;
        self.think_ends_at = None;
        self.advance_at = None;
    }

    /// The clip is over. Anyone still deciding gets the think timer.
    fn end_clip(&mut self, now: u64) {
        self.clip_ends_at = None;
        self.clip_done = true;
        if !self.all_placed() && self.think_ends_at.is_none() {
            self.think_ends_at = Some(now + u64::from(self.settings.think) * 1000);
        }
        self.check_advance(now);
    }

    /// Think time ran out: place everyone still deciding in their selected spot, or a random open one.
    fn auto_place(&mut self, now: u64) {
        let idx = self.idx;
        for i in 0..self.players.len() {
            let p = &self.players[i];
            if p.slots.contains(&Some(idx)) {
                continue;
            }
            let open: Vec<usize> = (0..p.slots.len()).filter(|&k| p.slots[k].is_none()).collect();
            if open.is_empty() {
                continue;
            }
            let chosen = match p.tentative {
                Some((song, slot)) if song == idx && open.contains(&slot) => slot,
                _ => open[self.rng.below(open.len() as u64) as usize],
            };
            let p = &mut self.players[i];
            p.slots[chosen] = Some(idx);
            p.tentative = None;
            p.auto_placed = Some(idx);
        }
        self.check_advance(now);
    }

    fn start_song(&mut self, i: usize, now: u64) {
        self.phase = Phase::Playing;
        self.idx = i;
        self.nudge_ms = 0;
        self.start_clip(now);
    }

    fn start_clip(&mut self, now: u64) {
        self.clear_timers();
        let clip_ms = self.clip_ms();
        self.play_seq += 1;
        let song = &self.songs[self.idx];
        self.play = Some(Play {
            id: self.play_seq,
            uri: song.track.uri.clone(),
            start_ms: self.clip_start(song),
            started_at: now,
            clip_ms,
        });
        self.clip_done = false;
        self.clip_ends_at = Some(now + clip_ms);
    }

    fn clip_start(&self, song: &Song) -> u64 {
        let clip_ms = self.clip_ms();
        let dur = song.track.dur;
        let base = match self.settings.start_mode {
            StartMode::Fixed => u64::from(self.settings.start_sec) * 1000,
            StartMode::Random => song.random_start_ms,
            StartMode::Auto => ((dur as f64 * CHORUS_FRACTION) as u64).clamp(CHORUS_MIN_MS, CHORUS_MAX_MS),
        };
        let latest = dur.saturating_sub(clip_ms + CLIP_END_MARGIN_MS);
        (base + self.nudge_ms).min(latest)
    }

    /// A song ends only when its clip has finished AND everyone has placed it.
    fn check_advance(&mut self, now: u64) {
        if self.phase != Phase::Playing || !self.clip_done || !self.all_placed() || self.advance_at.is_some() {
            return;
        }
        self.think_ends_at = None;
        self.advance_at = Some(now + ADVANCE_DELAY_MS);
    }
}
