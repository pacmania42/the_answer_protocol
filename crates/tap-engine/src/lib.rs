//! The game world: rooms, items, NPCs, combat, quests.
//!
//! Owner: B. No networking in here, only state and rules.
//!
//! TODO(B): agree `Outcome` with A before filling this in.

#![allow(dead_code)] // TODO(B): remove once World is used.

pub struct World {
    // TODO(B): rooms, players, items, npcs, quests.
}

impl World {
    /// Load the world from `world/world.yaml`.
    pub fn load(_path: &str) -> Self {
        todo!("TODO(B): read and validate the world file")
    }
}
