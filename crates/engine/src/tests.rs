//! Game-flow tests. They pin the rules the old server.js had.

use crate::rules::*;
use crate::*;

const HOST: &str = "host";
const GUEST: &str = "guest";
const SEED: u64 = 42;

fn tracks(n: usize) -> Vec<TrackInput> {
    (0..n)
        .map(|i| TrackInput {
            uri: format!("demo:{i}"),
            name: Some(format!("Song {i}")),
            dur: Some(200_000.0),
            ..Default::default()
        })
        .collect()
}

fn settings(json: &str) -> SettingsInput {
    serde_json::from_str(json).unwrap()
}

/// A lobby with host + guest, a 6-track playlist and `count` songs per game.
fn lobby(count: u32) -> Room {
    let mut r = Room::new("ABCD".into(), HOST.into(), "Host", Settings::default(), SEED);
    r.join(GUEST.into(), "Guest").unwrap();
    r.act(HOST, Action::Settings { settings: settings(&format!(r#"{{"count":{count}}}"#)) }, 0).unwrap();
    r.act(HOST, Action::Playlist { name: Some("Mix".into()), tracks: tracks(6) }, 0).unwrap();
    r
}

fn started(count: u32) -> Room {
    let mut r = lobby(count);
    r.act(HOST, Action::Start, 0).unwrap();
    r
}

fn clip_ms(r: &Room) -> u64 {
    u64::from(r.settings.clip) * 1000
}

/// Both players place the current song in their first free spot.
fn place_all(r: &mut Room, now: u64) {
    for id in [HOST, GUEST] {
        let slot = r.player(id).unwrap().slots.iter().position(Option::is_none).unwrap();
        r.act(id, Action::Place { slot: slot as i64 }, now).unwrap();
    }
}

#[test]
fn start_deals_songs_and_empty_boards() {
    let r = started(4);
    assert_eq!(r.phase, Phase::Playing);
    assert_eq!(r.songs.len(), 4);
    assert!(r.players.iter().all(|p| p.slots == vec![None; 4]));
    assert_eq!(r.play.as_ref().unwrap().id, 1);
}

#[test]
fn count_is_capped_by_playlist_size() {
    let r = started(COUNT_MAX);
    assert_eq!(r.songs.len(), 6);
}

#[test]
fn only_host_runs_the_game() {
    let mut r = lobby(4);
    assert!(r.act(GUEST, Action::Start, 0).is_err());
    assert!(r.act(GUEST, Action::Settings { settings: settings("{}") }, 0).is_err());
    r.act(HOST, Action::Start, 0).unwrap();
    assert!(r.act(GUEST, Action::Skip, 0).is_err());
    assert!(r.act(GUEST, Action::EndGame, 0).is_err());
    assert!(r.act(HOST, Action::Settings { settings: settings("{}") }, 0).is_err(), "no rule changes mid-game");
}

#[test]
fn advances_only_after_clip_and_everyone_placed() {
    let mut r = started(4);
    let clip = clip_ms(&r);
    place_all(&mut r, 100);
    assert!(!r.advancing(), "clip still running");
    assert_eq!(r.next_deadline(), Some(clip));

    assert!(r.tick(clip));
    assert!(r.clip_done);
    assert!(r.advancing());
    assert!(r.tick(clip + ADVANCE_DELAY_MS));
    assert_eq!(r.idx, 1);
    assert!(!r.clip_done);
}

#[test]
fn waits_for_slow_player_after_clip_ends() {
    let mut r = started(4);
    let clip = clip_ms(&r);
    r.act(HOST, Action::Place { slot: 0 }, 10).unwrap();
    r.tick(clip);
    assert!(r.clip_done && !r.advancing());
    r.act(GUEST, Action::Place { slot: 3 }, clip + 5_000).unwrap();
    assert_eq!(r.next_deadline(), Some(clip + 5_000 + ADVANCE_DELAY_MS));
}

#[test]
fn place_rules() {
    let mut r = started(4);
    assert!(r.act(GUEST, Action::Place { slot: 9 }, 0).is_err());
    assert!(r.act(GUEST, Action::Place { slot: -1 }, 0).is_err());
    r.act(GUEST, Action::Place { slot: 2 }, 0).unwrap();
    assert!(r.act(GUEST, Action::Place { slot: 1 }, 0).is_err(), "one spot per song");
}

#[test]
fn full_game_reaches_results() {
    let mut r = started(4);
    let mut now = 0;
    while r.phase == Phase::Playing {
        place_all(&mut r, now);
        now += clip_ms(&r);
        r.tick(now);
        now += ADVANCE_DELAY_MS;
        r.tick(now);
    }
    assert_eq!(r.phase, Phase::Results);
    assert!(r.play.is_none());
    let res = r.results();
    assert_eq!(res.len(), 4);
    // Both players placed in the same order, so every song is unanimous.
    assert!(res.iter().all(|row| row.unanimous && !row.divisive));
    r.act(HOST, Action::Lobby, now).unwrap();
    assert_eq!(r.phase, Phase::Lobby);
}

#[test]
fn boards_hidden_then_occupancy_then_full() {
    let mut r = started(4);
    let mut now = 0;
    let guest_slots = |r: &Room, now| r.view(HOST, now).players.into_iter().find(|p| p.id == GUEST).unwrap().slots;

    // First half: hidden, but own board is visible.
    place_all(&mut r, now);
    assert_eq!(guest_slots(&r, now), None);
    assert!(r.view(HOST, now).players[0].slots.is_some());

    // Move to song index 2 (= half of 4).
    for _ in 0..2 {
        now += clip_ms(&r);
        r.tick(now);
        now += ADVANCE_DELAY_MS;
        r.tick(now);
        if r.idx < 2 {
            place_all(&mut r, now);
        }
    }
    assert_eq!(r.idx, 2);
    r.act(GUEST, Action::Place { slot: 3 }, now).unwrap();
    // Spots 0 and 1 are filled from earlier songs; spot 3 holds the current song, so it reads as empty.
    assert_eq!(guest_slots(&r, now), Some(Slots::Occupancy(vec![true, true, false, false])));
}

#[test]
fn songs_revealed_one_at_a_time() {
    let mut r = started(4);
    assert_eq!(r.view(GUEST, 0).songs.len(), 1);
    place_all(&mut r, 0);
    r.tick(clip_ms(&r));
    r.tick(clip_ms(&r) + ADVANCE_DELAY_MS);
    assert_eq!(r.view(GUEST, 0).songs.len(), 2);
    assert!(lobby(4).view(GUEST, 0).songs.is_empty());
}

#[test]
fn skip_restarts_clip_further_in() {
    let mut r = started(4);
    let first = r.play.clone().unwrap();
    r.act(HOST, Action::Skip, 1_000).unwrap();
    let second = r.play.clone().unwrap();
    assert_eq!(second.id, first.id + 1);
    assert_eq!(second.start_ms, first.start_ms + SKIP_MS);
    assert_eq!(r.next_deadline(), Some(1_000 + clip_ms(&r)));
}

#[test]
fn clip_never_runs_past_song_end() {
    let mut r = started(4);
    for _ in 0..20 {
        let _ = r.act(HOST, Action::Skip, 0);
    }
    let play = r.play.clone().unwrap();
    assert!(play.start_ms + play.clip_ms + CLIP_END_MARGIN_MS <= 200_000);
}

#[test]
fn auto_start_is_around_the_chorus() {
    let r = started(4);
    // 30% of 200s = 60s, inside 40-75s.
    assert_eq!(r.play.unwrap().start_ms, 60_000);
}

#[test]
fn end_clip_and_end_game() {
    let mut r = started(4);
    r.act(HOST, Action::EndClip, 10).unwrap();
    assert!(r.clip_done);
    place_all(&mut r, 20);
    assert_eq!(r.next_deadline(), Some(20 + ADVANCE_DELAY_MS));
    r.act(HOST, Action::EndGame, 30).unwrap();
    assert_eq!(r.phase, Phase::Lobby);
    assert_eq!(r.next_deadline(), None);
}

#[test]
fn kick_unblocks_the_game() {
    let mut r = started(4);
    r.act(HOST, Action::Place { slot: 0 }, 0).unwrap();
    r.tick(clip_ms(&r));
    assert!(!r.advancing(), "waiting on guest");
    assert_eq!(r.act(HOST, Action::Kick { target: GUEST.into() }, 1).unwrap(), Effect::Kicked(GUEST.into()));
    assert!(r.advancing());
    assert!(r.act(HOST, Action::Kick { target: HOST.into() }, 1).is_err());
}

#[test]
fn host_leaving_hands_over_or_closes() {
    let mut r = lobby(4);
    assert_eq!(r.act(HOST, Action::Leave, 0).unwrap(), Effect::None);
    assert_eq!(r.host_id, GUEST);
    assert_eq!(r.act(GUEST, Action::Leave, 0).unwrap(), Effect::Closed);
}

#[test]
fn join_rules() {
    let mut r = started(4);
    assert!(r.join("late".into(), "Late").is_err(), "no joining mid-game");
    let mut r = lobby(4);
    for i in 0..MAX_PLAYERS - 2 {
        r.join(format!("p{i}"), "").unwrap();
    }
    assert!(r.join("extra".into(), "x").is_err(), "room full");
    assert_eq!(r.players[2].name, "Player 3");
}

#[test]
fn playlist_needs_three_playable_songs() {
    let mut r = Room::new("ABCD".into(), HOST.into(), "Host", Settings::default(), SEED);
    let mut t = tracks(2);
    t.push(TrackInput { uri: "bad".into(), ..Default::default() });
    assert!(r.act(HOST, Action::Playlist { name: None, tracks: t }, 0).is_err());
    assert!(r.act(HOST, Action::Start, 0).is_err(), "no playlist yet");
}

#[test]
fn divisive_song_is_flagged() {
    let mut r = started(3);
    let mut now = 0;
    let picks = [[0, 2], [1, 1], [2, 0]]; // host, guest spot for each song
    for [h, g] in picks {
        r.act(HOST, Action::Place { slot: h }, now).unwrap();
        r.act(GUEST, Action::Place { slot: g }, now).unwrap();
        now += clip_ms(&r);
        r.tick(now);
        now += ADVANCE_DELAY_MS;
        r.tick(now);
    }
    let res = r.results();
    let divisive: Vec<usize> = res.iter().filter(|x| x.divisive).map(|x| x.song).collect();
    let unanimous: Vec<usize> = res.iter().filter(|x| x.unanimous).map(|x| x.song).collect();
    assert_eq!(divisive, vec![0, 2]);
    assert_eq!(unanimous, vec![1]);
}

#[test]
fn actions_parse_from_json() {
    let a: Action = serde_json::from_str(r#"{"type":"place","slot":3}"#).unwrap();
    assert!(matches!(a, Action::Place { slot: 3 }));
    let a: Action = serde_json::from_str(r#"{"type":"endclip"}"#).unwrap();
    assert!(matches!(a, Action::EndClip));
    let v = serde_json::to_value(started(4).view(HOST, 5)).unwrap();
    assert_eq!(v["phase"], "playing");
    assert_eq!(v["play"]["clipMs"], 15_000);
}

/* ---------- think timer ---------- */

fn think_ms(r: &Room) -> u64 {
    u64::from(r.settings.think) * 1000
}

#[test]
fn think_time_starts_when_clip_ends_with_someone_undecided() {
    let mut r = started(4);
    let clip = clip_ms(&r);
    r.act(HOST, Action::Place { slot: 0 }, 10).unwrap();
    r.tick(clip);
    assert_eq!(r.think_ends_at(), Some(clip + think_ms(&r)));
    assert_eq!(r.view(GUEST, clip).think_ends_at, Some(clip + think_ms(&r)));
    // Guest locks in during think time: think stops, advance starts.
    r.act(GUEST, Action::Place { slot: 1 }, clip + 500).unwrap();
    assert_eq!(r.think_ends_at(), None);
    assert!(r.advancing());
}

#[test]
fn no_think_time_when_everyone_placed() {
    let mut r = started(4);
    place_all(&mut r, 0);
    r.tick(clip_ms(&r));
    assert_eq!(r.think_ends_at(), None);
    assert!(r.advancing());
}

#[test]
fn time_up_uses_the_selected_spot() {
    let mut r = started(4);
    let clip = clip_ms(&r);
    r.act(HOST, Action::Place { slot: 0 }, 0).unwrap();
    r.act(GUEST, Action::Select { slot: Some(2) }, 0).unwrap();
    r.tick(clip);
    r.tick(clip + think_ms(&r));
    assert_eq!(r.player(GUEST).unwrap().slots[2], Some(0));
    assert!(r.view(GUEST, 0).auto_placed);
    assert!(!r.view(HOST, 0).auto_placed);
    assert!(r.advancing());
}

#[test]
fn time_up_without_selection_picks_an_open_spot() {
    let mut r = started(4);
    let clip = clip_ms(&r);
    r.tick(clip);
    r.tick(clip + think_ms(&r));
    for id in [HOST, GUEST] {
        assert_eq!(r.player(id).unwrap().slots.iter().filter(|s| **s == Some(0)).count(), 1);
    }
    assert!(r.advancing());
}

#[test]
fn stale_or_taken_selection_is_ignored() {
    let mut r = started(4);
    let clip = clip_ms(&r);
    // Song 0: guest takes spot 1.
    place_all(&mut r, 0);
    r.tick(clip);
    r.tick(clip + ADVANCE_DELAY_MS);
    // Song 1: the guest "selects" the spot they already filled.
    let taken = r.player(GUEST).unwrap().slots.iter().position(Option::is_some).unwrap();
    r.act(GUEST, Action::Select { slot: Some(taken as i64) }, 0).unwrap();
    r.act(HOST, Action::Place { slot: 3 }, 0).unwrap();
    let t = clip + ADVANCE_DELAY_MS;
    r.tick(t + clip);
    r.tick(t + clip + think_ms(&r));
    let slots = &r.player(GUEST).unwrap().slots;
    assert_eq!(slots[taken], Some(0), "earlier song stays put");
    assert_eq!(slots.iter().filter(|s| **s == Some(1)).count(), 1);
}

#[test]
fn end_clip_starts_think_time() {
    let mut r = started(4);
    r.act(HOST, Action::EndClip, 100).unwrap();
    assert_eq!(r.think_ends_at(), Some(100 + think_ms(&r)));
}

#[test]
fn think_setting_is_clamped() {
    let mut r = lobby(4);
    r.act(HOST, Action::Settings { settings: settings(r#"{"think":1}"#) }, 0).unwrap();
    assert_eq!(r.settings.think, THINK_MIN_S);
    r.act(HOST, Action::Settings { settings: settings(r#"{"think":999}"#) }, 0).unwrap();
    assert_eq!(r.settings.think, THINK_MAX_S);
}
