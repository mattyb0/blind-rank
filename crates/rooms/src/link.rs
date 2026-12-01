//! A `Link` is one connection as a pair of channels. Transports pump their wire into
//! links; everything above them only sees channels.
//!
//! A link closes when its peer goes away: `rx` yields `None`. Dropping every sender
//! of `tx` tells the transport to finish sending and close the connection.

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::protocol::{ToGuest, ToHost};

pub struct Link<Out, In> {
    pub tx: UnboundedSender<Out>,
    pub rx: UnboundedReceiver<In>,
}

/// A player's end: sends actions, receives views.
pub type GuestLink = Link<ToHost, ToGuest>;
/// The host's end of one player's connection.
pub type HostLink = Link<ToGuest, ToHost>;

/// Two ends of an in-memory connection.
pub fn pair<A, B>() -> (Link<A, B>, Link<B, A>) {
    let (a_tx, b_rx) = unbounded_channel();
    let (b_tx, a_rx) = unbounded_channel();
    (Link { tx: a_tx, rx: a_rx }, Link { tx: b_tx, rx: b_rx })
}

/// Two ends of an in-memory connection, player first.
pub fn guest_pair() -> (GuestLink, HostLink) {
    pair()
}
