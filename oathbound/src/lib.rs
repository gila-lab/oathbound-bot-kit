//! The rules of Oathbound, for six players.
//!
//! [`State`] is one moment of a game as one player knows it. It says what the player to move may do
//! ([`State::legal_actions`]) and what happens when they do it ([`State::apply`]). You don't know everybody's role, but
//! [`State::deals`] lists what they can be, and with one of those you can play a game to the end:
//!
//! ```
//! use oathbound::*;
//!
//! let mut rng = Rng::new(1);
//! // A game as the Loyalist in seat 0 knows it.
//! let knows = Knowledge { seat: 0, role: Role::Loyalist, evil: None, pair: None };
//! let names = (0..PLAYERS).map(|seat| format!("Seat {seat}")).collect();
//! let game = State::known(knows, vec![], 3, names, CHARS);
//!
//! let deal = *rng.pick(&game.deals());
//! let mut game = game.suppose(deal);
//! while !game.is_over() {
//!     let action = rng.pick(&game.legal_actions()).clone();
//!     game.apply(action);
//! }
//! println!("{:?} wins", game.ending.unwrap().winner());
//! ```

mod rng;
mod roles;
mod state;

pub use rng::Rng;
pub use roles::*;
pub use state::*;
