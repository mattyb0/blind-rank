//! Blind Rank's game rules, with no I/O, no timers and no networking.
//!
//! The host feeds a [`Room`] actions and the current time (ms), runs [`Room::tick`]
//! when [`Room::next_deadline`] passes, and sends each player [`Room::view`].

pub mod model;
pub mod rng;
pub mod room;
pub mod rules;
pub mod view;

pub use model::*;
pub use room::{Action, Room};
pub use view::{PlayerView, ResultRow, Slots, View};

#[cfg(test)]
mod tests;
