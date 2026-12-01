//! The iroh transport: rooms hosted on this machine, reached peer to peer.
//!
//! A hosted room listens on a key derived from its code, so guests find it from the code
//! alone. Player ids are iroh `EndpointId`s, which QUIC authenticates, so a guest can't act
//! as someone else and keeps their board when they reconnect. Each guest gets one
//! bidirectional stream of length-prefixed JSON frames (`blind_rank_rooms::frames`).

use std::net::SocketAddr;

use blind_rank_rooms::frames::{read_frame, spawn_reader, spawn_writer};
use blind_rank_rooms::protocol::PROTOCOL;
use blind_rank_rooms::{GuestLink, HostLink, HostSlot, ToGuest, ToHost, serve};
use iroh::endpoint::{Connection, presets};
use iroh::protocol::{AcceptError, ProtocolHandler};
use iroh::{Endpoint, EndpointAddr, RelayMode, SecretKey};
use tokio::sync::mpsc::unbounded_channel;

use crate::config::*;

/// iroh's ALPN is the shared protocol id.
pub const ALPN: &[u8] = PROTOCOL.as_bytes();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    /// n0's public relays and address lookup: works across the internet and through NAT.
    Public,
    /// Loopback only, no relays. For tests.
    #[cfg_attr(not(test), allow(dead_code))]
    LocalOnly,
}

/// The iroh key a room with this code is hosted on. Guests derive the same key, so the
/// code alone finds the host.
pub fn room_key(code: &str) -> SecretKey {
    use sha2::{Digest, Sha256};
    let digest: [u8; 32] = Sha256::digest(format!("{ROOM_KEY_CONTEXT}{code}")).into();
    SecretKey::from_bytes(&digest)
}

pub async fn bind(network: Network, key: SecretKey) -> Result<Endpoint, String> {
    let builder = match network {
        Network::Public => Endpoint::builder(presets::N0),
        Network::LocalOnly => Endpoint::builder(presets::Minimal)
            .relay_mode(RelayMode::Disabled)
            .bind_addr(SocketAddr::from(([127, 0, 0, 1], 0)))
            .map_err(|e| e.to_string())?,
    };
    builder.secret_key(key).bind().await.map_err(|e| format!("Couldn't start networking: {e}"))
}

/// Connect to a room's host and say hello. The first reply arrives on the link.
pub async fn connect(endpoint: &Endpoint, addr: EndpointAddr, name: &str) -> Result<GuestLink, String> {
    let conn = tokio::time::timeout(JOIN_TIMEOUT, endpoint.connect(addr, ALPN))
        .await
        .map_err(|_| "Couldn't reach that room. Is the host still open?")?
        .map_err(|e| format!("Couldn't reach that room: {e}"))?;
    let (send, recv) = conn.open_bi().await.map_err(|e| e.to_string())?;

    let (tx, out) = unbounded_channel::<ToHost>();
    let (inc, rx) = unbounded_channel::<ToGuest>();
    tx.send(ToHost::Hello { name: name.to_string(), code: None, token: None }).expect("receiver is held");
    spawn_reader(recv, inc);
    let writer = spawn_writer(send, out, |_| false);
    // Once we stop sending (we left), give the last message time to arrive, then hang up.
    tokio::spawn(async move {
        if let Ok(mut send) = writer.await {
            let _ = send.finish();
            let _ = tokio::time::timeout(LEAVE_FLUSH, send.stopped()).await;
        }
        conn.close(0u32.into(), b"bye");
    });
    Ok(GuestLink { tx, rx })
}

/// Accepts guests for one hosted room. `S` reaches that room.
#[derive(Clone)]
pub struct Accept<S>(pub S);

impl<S> std::fmt::Debug for Accept<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Accept")
    }
}

impl<S: HostSlot + Clone + 'static> ProtocolHandler for Accept<S> {
    async fn accept(&self, conn: Connection) -> Result<(), AcceptError> {
        serve_guest(&self.0, conn).await;
        Ok(())
    }
}

async fn serve_guest(slot: &impl HostSlot, conn: Connection) {
    let pid = conn.remote_id().to_string();
    let Ok((send, mut recv)) = conn.accept_bi().await else {
        return;
    };
    let Ok(ToHost::Hello { name, .. }) = read_frame::<_, ToHost>(&mut recv).await else {
        return;
    };

    let (tx, out) = unbounded_channel::<ToGuest>();
    let (inc, rx) = unbounded_channel::<ToHost>();
    spawn_reader(recv, inc);
    let writer = spawn_writer(send, out, ToGuest::is_last);
    serve(slot, &pid, &name, HostLink { tx, rx }).await;

    // Let the last message (a refusal, "kicked", "closed") go out before hanging up.
    if let Ok(Ok(mut send)) = tokio::time::timeout(LEAVE_FLUSH, writer).await {
        let _ = send.finish();
        let _ = tokio::time::timeout(LEAVE_FLUSH, conn.closed()).await;
    }
}
