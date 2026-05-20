use mlua::Lua;

/// Thin wrapper that owns the Luau VM for a single script execution session.
pub struct LuauRuntime {
    lua: Lua,
}

impl LuauRuntime {
    /// Create a new Luau VM.
    pub fn new() -> anyhow::Result<Self> {
        let lua = Lua::new();
        Ok(Self { lua })
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }
}
