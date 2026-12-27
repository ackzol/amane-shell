use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone)]
pub enum ShaderSource {
    File(PathBuf),
    Source(String),
}

impl ShaderSource {
    pub fn load(&self) -> io::Result<String> {
        match self {
            Self::File(path) => fs::read_to_string(path),
            Self::Source(source) => Ok(source.clone()),
        }
    }

    pub fn into_path(self) -> Option<PathBuf> {
        match self {
            Self::File(path) => Some(path),
            Self::Source(_) => None,
        }
    }
}
