
use super::mapped::{MapError, MappedRegion};

#[derive(Debug, thiserror::Error)]
pub enum BufferError {
    #[error("buffer dimensions must be greater than zero")]
    InvalidDimensions,

    #[error("buffer dimensions exceed the supported size")]
    SizeOverflow,

    #[error("source and destination buffer dimensions do not match")]
    DimensionMismatch,

    #[error(transparent)]
    Mapping(#[from] MapError),
}

/// An owned RGBA8 image buffer backed by virtual memory.
pub struct Buffer {
    width: u32,
    height: u32,
    stride: usize,
    memory: MappedRegion,
}

impl Buffer {
    pub const CHANNELS: usize = 4;

    pub fn new(width: u32, height: u32) -> Result<Self, BufferError> {
        if width == 0 || height == 0 {
            return Err(BufferError::InvalidDimensions);
        }

        let stride = (width as usize)
            .checked_mul(Self::CHANNELS)
            .ok_or(BufferError::SizeOverflow)?;

        let len = stride
            .checked_mul(height as usize)
            .ok_or(BufferError::SizeOverflow)?;

        let memory = MappedRegion::new(len)?;

        Ok(Self {
            width,
            height,
            stride,
            memory,
        })
    }

    #[inline]
    pub const fn width(&self) -> u32 {
        self.width
    }

    #[inline]
    pub const fn height(&self) -> u32 {
        self.height
    }

    #[inline]
    pub const fn stride(&self) -> usize {
        self.stride
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.stride * self.height as usize
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }

    #[inline]
    pub fn as_bytes(&self) -> &[u8] {
        self.memory.as_slice()
    }

    #[inline]
    pub fn as_bytes_mut(&mut self) -> &mut [u8] {
        self.memory.as_mut_slice()
    }

    pub fn row(&self, y: u32) -> Option<&[u8]> {
        if y >= self.height {
            return None;
        }

        let start = y as usize * self.stride;
        Some(&self.as_bytes()[start..start + self.stride])
    }

    pub fn row_mut(&mut self, y: u32) -> Option<&mut [u8]> {
        if y >= self.height {
            return None;
        }

        let start = y as usize * self.stride;
        let end = start + self.stride;

        Some(&mut self.as_bytes_mut()[start..end])
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }

        let offset = y as usize * self.stride
            + x as usize * Self::CHANNELS;

        let bytes = self.as_bytes();

        Some([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    }

    pub fn set_pixel(
        &mut self,
        x: u32,
        y: u32,
        rgba: [u8; 4],
    ) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }

        let offset = y as usize * self.stride
            + x as usize * Self::CHANNELS;

        self.as_bytes_mut()[offset..offset + 4]
            .copy_from_slice(&rgba);

        true
    }

    pub fn fill(&mut self, rgba: [u8; 4]) {
        for pixel in self.as_bytes_mut().chunks_exact_mut(4) {
            pixel.copy_from_slice(&rgba);
        }
    }

    pub fn copy_from(&mut self, source: &Buffer) -> Result<(), BufferError> {
        if self.width != source.width || self.height != source.height {
            return Err(BufferError::DimensionMismatch);
        }

        self.as_bytes_mut().copy_from_slice(source.as_bytes());

        Ok(())
    }
}

impl core::fmt::Debug for Buffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Buffer")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("stride", &self.stride)
            .finish_non_exhaustive()
    }
}
