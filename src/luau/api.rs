use mlua::prelude::*;

use crate::roblox_dom::instance::RuntimeWorld;

/// Register the minimal Roblox-compatible globals that scripts expect.
///
/// Exposed globals in this MVP:
/// - `print(...)` – writes to stdout via tracing
/// - `game`       – stub DataModel table with `GetService`
/// - `workspace`  – stub Workspace table
pub fn setup_globals(lua: &Lua, _world: &RuntimeWorld) -> anyhow::Result<()> {
    let globals = lua.globals();

    // print(...) — converts each argument to a string separated by tabs
    let print_fn = lua.create_function(|_, args: LuaMultiValue| {
        let parts: Vec<String> = args
            .iter()
            .map(|v| lua_value_to_string(v))
            .collect();
        println!("{}", parts.join("\t"));
        Ok(())
    })?;
    globals.set("print", print_fn)?;

    // warn(...) — same as print but prefixed
    let warn_fn = lua.create_function(|_, args: LuaMultiValue| {
        let parts: Vec<String> = args.iter().map(|v| lua_value_to_string(v)).collect();
        eprintln!("[WARN] {}", parts.join("\t"));
        Ok(())
    })?;
    globals.set("warn", warn_fn)?;

    // game — minimal DataModel stub
    let game_table = lua.create_table()?;
    let get_service = lua.create_function(|lua, (_self, name): (LuaValue, String)| {
        let svc = lua.create_table()?;
        svc.set("ClassName", name.clone())?;
        svc.set("Name", name)?;
        Ok(svc)
    })?;
    game_table.set("GetService", get_service)?;
    game_table.set("ClassName", "DataModel")?;
    game_table.set("Name", "Game")?;
    globals.set("game", game_table)?;

    // workspace — minimal Workspace stub
    let workspace_table = lua.create_table()?;
    workspace_table.set("ClassName", "Workspace")?;
    workspace_table.set("Name", "Workspace")?;
    globals.set("workspace", workspace_table.clone())?;
    globals.set("Workspace", workspace_table)?;

    Ok(())
}

fn lua_value_to_string(v: &LuaValue) -> String {
    match v {
        LuaValue::String(s) => s.to_string_lossy(),
        LuaValue::Number(n) => n.to_string(),
        LuaValue::Integer(i) => i.to_string(),
        LuaValue::Boolean(b) => b.to_string(),
        LuaValue::Nil => "nil".to_string(),
        LuaValue::Table(_) => "table".to_string(),
        LuaValue::Function(_) => "function".to_string(),
        LuaValue::Thread(_) => "thread".to_string(),
        other => format!("{other:?}"),
    }
}
