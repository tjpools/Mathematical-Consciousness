//! # Space Travel Tribute - Core Library
//! 
//! This library contains the core physics simulation and game logic
//! for the Space Travel tribute to Ken Thompson's original 1969 game.

pub use crate::physics::{Vec2, CelestialBody, Spacecraft};
pub use crate::game::{SpaceTravel, GameArgs};

pub mod physics;
pub mod game;

/// Re-export commonly used types for benchmarking
pub mod prelude {
    pub use crate::physics::{Vec2, CelestialBody, Spacecraft};
    pub use crate::game::{SpaceTravel, GameArgs};
}
