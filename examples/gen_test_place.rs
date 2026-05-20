//! Generates `examples/test.rbxl` – a minimal binary Roblox place file
//! containing a Workspace with a Script that calls `print()`.
//!
//! Run with:
//!   cargo run --example gen_test_place
//!
//! The generated file is committed to the repository so that
//!   cargo run -- --place examples/test.rbxl --mode headless
//! works out of the box.

use rbx_dom_weak::types::Variant;
use rbx_dom_weak::{InstanceBuilder, WeakDom};

fn main() -> anyhow::Result<()> {
    // Build a minimal DataModel with Workspace + a Script
    let mut dom = WeakDom::new(InstanceBuilder::new("DataModel").with_name("Game"));

    let workspace_ref = dom.insert(
        dom.root_ref(),
        InstanceBuilder::new("Workspace").with_name("Workspace"),
    );

    dom.insert(
        workspace_ref,
        InstanceBuilder::new("Script")
            .with_name("TestScript")
            .with_property(
                "Source",
                Variant::String(
                    r#"
print("Hello from Luau!")
print("Workspace ClassName:", workspace.ClassName)
print("game Name:", game.Name)

local sum = 0
for i = 1, 10 do
    sum = sum + i
end
print("Sum 1..10 =", sum)
"#
                    .to_string(),
                ),
            )
            .with_property("Disabled", Variant::Bool(false)),
    );

    // Write out a binary .rbxl that includes everything under DataModel root
    std::fs::create_dir_all("examples")?;
    let out = std::fs::File::create("examples/test.rbxl")?;

    // Serialize the children of the DataModel root as the top-level content
    let root_children: Vec<rbx_dom_weak::types::Ref> = dom
        .get_by_ref(dom.root_ref())
        .map(|r| r.children().to_vec())
        .unwrap_or_default();

    rbx_binary::to_writer(out, &dom, &root_children)?;

    println!("Generated examples/test.rbxl");
    Ok(())
}
