use std::collections::HashMap;

use bevy::prelude::Resource;

use super::properties::PropertyValue;

/// Opaque identifier for a runtime instance. Uses a simple incrementing u64.
pub type InstanceId = u64;

/// A single runtime instance mirroring a Roblox Instance node.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct RuntimeInstance {
    pub id: InstanceId,
    pub class_name: String,
    pub name: String,
    pub parent: Option<InstanceId>,
    pub children: Vec<InstanceId>,
    pub properties: HashMap<String, PropertyValue>,
}

/// The full runtime instance tree loaded from a place file.
#[derive(Resource, Debug)]
pub struct RuntimeWorld {
    pub root: InstanceId,
    pub instances: HashMap<InstanceId, RuntimeInstance>,
    next_id: InstanceId,
}

impl RuntimeWorld {
    pub fn new() -> Self {
        Self {
            root: 0,
            instances: HashMap::new(),
            next_id: 1,
        }
    }

    /// Allocate a fresh unique InstanceId.
    pub fn alloc_id(&mut self) -> InstanceId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    #[allow(dead_code)]
    pub fn get(&self, id: InstanceId) -> Option<&RuntimeInstance> {
        self.instances.get(&id)
    }

    /// Collect all instances whose ClassName equals `class_name`.
    pub fn find_by_class(&self, class_name: &str) -> Vec<&RuntimeInstance> {
        self.instances
            .values()
            .filter(|i| i.class_name == class_name)
            .collect()
    }
}

impl Default for RuntimeWorld {
    fn default() -> Self {
        Self::new()
    }
}
