//! Running one room for the players linked to it.

use std::collections::HashMap;

use blind_rank_engine::{Action, Effect, Room};
use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;

use crate::config::ROOM_GONE;
use crate::link::HostLink;
use crate::now_ms;
use crate::protocol::{ToGuest, ToHost, is_leave};

/// Identifies one connection of a player, so a stale connection's cleanup can't remove a
/// newer reconnect.
pub type ConnId = u64;

/// One engine `Room` and the connections of the players in it. Every change is sent to
/// every connected player as their own view, so nobody gets more than `Room::view` allows.
pub struct RoomHost {
    room: Room,
    peers: HashMap<String, Peer>,
    next_conn: ConnId,
}

struct Peer {
    conn: ConnId,
    tx: UnboundedSender<ToGuest>,
}

fn json<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).expect("views serialize")
}

impl RoomHost {
    pub fn new(room: Room) -> Self {
        Self { room, peers: HashMap::new(), next_conn: 0 }
    }

    pub fn room(&self) -> &Room {
        &self.room
    }

    pub fn code(&self) -> &str {
        &self.room.code
    }

    /// Players with a live connection.
    pub fn connected(&self) -> usize {
        self.peers.len()
    }

    pub fn view(&self, pid: &str, now: u64) -> Value {
        json(&self.room.view(pid, now))
    }

    /// Attach a player's connection: a new player joins, a known one comes back online.
    /// A newer connection replaces an older one. Everyone gets the new state.
    pub fn connect(&mut self, pid: &str, name: &str, tx: UnboundedSender<ToGuest>, now: u64) -> Result<ConnId, String> {
        if self.room.player(pid).is_some() {
            self.room.set_online(pid, true);
        } else {
            self.room.join(pid.to_string(), name).map_err(|e| e.0)?;
        }
        let conn = self.next_conn;
        self.next_conn += 1;
        self.peers.insert(pid.to_string(), Peer { conn, tx });
        self.broadcast(now);
        Ok(conn)
    }

    /// A connection ended. Ignored if the player has reconnected since.
    pub fn disconnect(&mut self, pid: &str, conn: ConnId, now: u64) {
        if self.peers.get(pid).is_some_and(|p| p.conn == conn) {
            self.peers.remove(pid);
            self.room.set_online(pid, false);
            self.broadcast(now);
        }
    }

    /// A player's action, as JSON. A player who leaves or is kicked is disconnected.
    pub fn act(&mut self, pid: &str, action: Value, now: u64) -> Result<Effect, String> {
        let action: Action = serde_json::from_value(action).map_err(|_| "Unknown action.".to_string())?;
        let leaving = matches!(action, Action::Leave);
        let effect = self.room.act(pid, action, now).map_err(|e| e.0)?;
        if let Effect::Kicked(target) = &effect
            && let Some(peer) = self.peers.remove(target)
        {
            let _ = peer.tx.send(ToGuest::Kicked);
        }
        if leaving {
            self.peers.remove(pid);
        }
        self.broadcast(now);
        Ok(effect)
    }

    /// Run room deadlines (clip end, next song). Call often.
    pub fn tick(&mut self, now: u64) -> bool {
        let changed = self.room.tick(now);
        if changed {
            self.broadcast(now);
        }
        changed
    }

    /// Send one connected player a message.
    pub fn send(&self, pid: &str, msg: ToGuest) {
        if let Some(peer) = self.peers.get(pid) {
            let _ = peer.tx.send(msg);
        }
    }

    /// The room is over: tell everyone and drop their connections.
    pub fn close(&mut self) {
        for (_, peer) in self.peers.drain() {
            let _ = peer.tx.send(ToGuest::Closed);
        }
    }

    fn broadcast(&self, now: u64) {
        for (pid, peer) in &self.peers {
            let _ = peer.tx.send(ToGuest::View { view: self.view(pid, now) });
        }
    }
}

/// Wherever a transport keeps the `RoomHost` a connection belongs to.
pub trait HostSlot: Send + Sync {
    /// Run `f` on the room, or `None` if it's gone.
    fn with_host<R>(&self, f: impl FnOnce(&mut RoomHost) -> R) -> Option<R>;

    /// The room's last player left (`Effect::Closed`). Drop it.
    fn room_closed(&self) {}
}

/// Drive one player's connection until it ends: attach them, apply their actions, and
/// mark them offline when the link closes. The transport has already read their hello.
pub async fn serve(slot: &impl HostSlot, pid: &str, name: &str, link: HostLink) {
    let HostLink { tx, mut rx } = link;
    let refuse = |message: String| {
        let _ = tx.send(ToGuest::Error { message });
    };
    let conn = match slot.with_host(|h| h.connect(pid, name, tx.clone(), now_ms())) {
        Some(Ok(conn)) => conn,
        Some(Err(message)) => return refuse(message),
        None => return refuse(ROOM_GONE.into()),
    };
    // The room holds the only sender now, so the connection closes when the room drops it.
    drop(tx);

    while let Some(msg) = rx.recv().await {
        let ToHost::Act { action } = msg else {
            continue;
        };
        let leaving = is_leave(&action);
        match slot.with_host(|h| h.act(pid, action, now_ms())) {
            None => break,
            Some(Err(message)) => {
                slot.with_host(|h| h.send(pid, ToGuest::Error { message }));
            }
            Some(Ok(Effect::Closed)) => {
                slot.room_closed();
                break;
            }
            Some(Ok(_)) if leaving => break,
            Some(Ok(_)) => {}
        }
    }
    slot.with_host(|h| h.disconnect(pid, conn, now_ms()));
}
