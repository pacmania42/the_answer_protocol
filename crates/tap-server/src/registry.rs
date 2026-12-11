//! The names of the players that are online now

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

pub(crate) type Registry = Arc<Mutex<HashSet<String>>>;
pub(crate) fn new_registry() -> Registry {
    Arc::new(Mutex::new(HashSet::new()))
}

pub(crate) struct PlayerName {
    registry: Registry,
    name: String,
}

impl PlayerName {
    pub(crate) fn claim(registry: &Registry, name: String) -> Option<Self> {
        let mut reg = registry.lock().unwrap_or_else(|e| e.into_inner());
        if reg.insert(name.clone()) {
            Some(Self {
                registry: Arc::clone(registry),
                name,
            })
        } else {
            None
        }
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
}

impl Drop for PlayerName {
    fn drop(&mut self) {
        let mut reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
        reg.remove(&self.name);
    }
}
