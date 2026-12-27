use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct VideoInfo {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub duration: Option<f64>,
    pub fps: Option<f64>,
}

pub struct VideoProcessor;

impl VideoProcessor {
    pub fn inspect(path: impl AsRef<Path>) -> std::io::Result<VideoInfo> {
        let path = path.as_ref();

        if !path.is_file() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "Video file not found",
            ));
        }

        // Actual metadata extraction will be implemented
        // with the selected video decoder.
        Ok(VideoInfo {
            path: path.to_path_buf(),
            width: 0,
            height: 0,
            duration: None,
            fps: None,
        })
    }
}
