use std::collections::HashMap;

use rbx_dom_weak::types::{Ref, Variant};
use rbx_dom_weak::WeakDom;

use super::instance::{InstanceId, RuntimeInstance, RuntimeWorld};
use super::properties::PropertyValue;

/// Convert an `rbx_dom_weak::WeakDom` into a `RuntimeWorld`.
pub fn convert_dom(dom: WeakDom) -> anyhow::Result<RuntimeWorld> {
    let mut world = RuntimeWorld::new();
    let mut ref_to_id: HashMap<Ref, InstanceId> = HashMap::new();

    let root_ref = dom.root_ref();

    // First pass: allocate a stable InstanceId for every node so that
    // parent/child references can be resolved in the second pass.
    allocate_ids(&dom, root_ref, &mut world, &mut ref_to_id);

    let root_id = ref_to_id[&root_ref];
    world.root = root_id;

    // Second pass: build RuntimeInstance structs with resolved IDs.
    build_instances(&dom, root_ref, None, &ref_to_id, &mut world);

    Ok(world)
}

fn allocate_ids(
    dom: &WeakDom,
    ref_: Ref,
    world: &mut RuntimeWorld,
    map: &mut HashMap<Ref, InstanceId>,
) {
    let id = world.alloc_id();
    map.insert(ref_, id);
    if let Some(inst) = dom.get_by_ref(ref_) {
        for &child_ref in inst.children() {
            allocate_ids(dom, child_ref, world, map);
        }
    }
}

fn build_instances(
    dom: &WeakDom,
    ref_: Ref,
    parent_id: Option<InstanceId>,
    map: &HashMap<Ref, InstanceId>,
    world: &mut RuntimeWorld,
) {
    let Some(inst) = dom.get_by_ref(ref_) else {
        return;
    };

    let my_id = map[&ref_];
    let children_ids: Vec<InstanceId> = inst
        .children()
        .iter()
        .filter_map(|r| map.get(r).copied())
        .collect();

    let runtime_inst = RuntimeInstance {
        id: my_id,
        class_name: inst.class.to_string(),
        name: inst.name.clone(),
        parent: parent_id,
        children: children_ids,
        properties: convert_properties(&inst.properties),
    };

    world.instances.insert(my_id, runtime_inst);

    for &child_ref in inst.children() {
        build_instances(dom, child_ref, Some(my_id), map, world);
    }
}

fn convert_properties(props: &rbx_dom_weak::UstrMap<Variant>) -> HashMap<String, PropertyValue> {
    props
        .iter()
        .map(|(key, val)| {
            let pv = match val {
                Variant::String(s) => PropertyValue::String(s.clone()),
                Variant::Bool(b) => PropertyValue::Bool(*b),
                Variant::Int32(i) => PropertyValue::Int(*i as i64),
                Variant::Int64(i) => PropertyValue::Int(*i),
                Variant::Float32(f) => PropertyValue::Float(*f as f64),
                Variant::Float64(f) => PropertyValue::Float(*f),
                _ => PropertyValue::Other,
            };
            (key.to_string(), pv)
        })
        .collect()
}
