// parser.rs

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use mlua::{Lua, LuaSerdeExt, Value};

use super::Config;

pub type ConfigResult<T> = Result<T, Box<dyn Error>>;

pub fn load(path: impl AsRef<Path>) -> ConfigResult<Config> {
    let path = path.as_ref();
    let source = fs::read_to_string(path)?;

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default();

    let mut config = match extension {
        "toml" => parse_toml(&source)?,
        "lua" => parse_lua(&source)?,
        _ => {
            return Err(format!("Unsupported configuration format: {extension}").into());
        }
    };

    config.normalize();

    Ok(config)
}

pub fn parse_toml(source: &str) -> ConfigResult<Config> {
    let config = toml::from_str(source)?;
    Ok(config)
}

pub fn parse_lua(source: &str) -> ConfigResult<Config> {
    let lua = Lua::new();

    let value = lua
        .load(source)
        .set_name("amane-config")
        .eval::<Value>()
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    let config: Config = lua
        .from_value(value)
        .map_err(|error| std::io::Error::other(error.to_string()))?;

    Ok(config)
}

pub fn config_directory() -> ConfigResult<PathBuf> {
    let home = std::env::var_os("HOME").ok_or("HOME environment variable is not set")?;

    Ok(PathBuf::from(home).join(".config/amane"))
}

pub fn load_default() -> ConfigResult<Config> {
    load_default_from(config_directory()?)
}

pub fn load_default_from(directory: impl AsRef<Path>) -> ConfigResult<Config> {
    let directory = directory.as_ref();

    let toml_path = directory.join("config.toml");
    let lua_path = directory.join("config.lua");

    if toml_path.exists() {
        return load(toml_path);
    }

    if lua_path.exists() {
        return load(lua_path);
    }

    Ok(Config::default())
}
