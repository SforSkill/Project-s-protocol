//! Types shared by every Project S component that talks about a match:
//! in-match identifiers, the player command sent each tick, simulation time
//! and view angles. No simulation, no I/O.
//!
//! Conventions: Source-style units (1 unit = 1 inch), Y-up right-handed world,
//! yaw 0 looks toward −Z and grows to the left, pitch positive up, degrees.

pub mod angles;
pub mod cmd;
pub mod detmath;
pub mod ids;
pub mod tick;
pub mod version;

pub use angles::ViewAngles;
pub use cmd::{ButtonEvent, Buttons, UserCmd};
pub use detmath::DetMath;
pub use ids::{EntityId, MAX_PLAYERS, PlayerId, Team};
pub use tick::{SimTime, TickRate};
pub use version::{PROTOCOL_VERSION, ProtocolVersion};
