//! Opt-in rigid-body building blocks for the 6DoF flight path.
//!
//! This module deliberately has no dependency on the legacy [`crate::sim`]
//! state.  Its state and equations are usable by a dedicated simulator and by
//! research controllers without changing the bit-stable 3DoF solver.

mod mass;
mod state;

pub use mass::{MassProperties, MassPropertiesSource};
pub use state::{State6, renormalize, rigid_body_derivative};
