
/*
 * File: ./amane/src/service/system.rs
 *
 * System information:
 * - Linux distribution detection
 * - Distribution Nerd Font icons
 * - Unit tests
 */

pub mod distroinfo;


pub use distroinfo::DistroFromKernel;

pub struct System;

impl System {
    pub fn new() -> Self {
        Self
    }

    pub fn distro(&self) -> DistroFromKernel {
        DistroFromKernel::detect()
    }

    pub fn distro_icon(&self) -> &'static str {
        self.distro().icon()
    }

    pub fn distro_name(&self) -> &'static str {
        self.distro().name()
    }
}

impl Default for System {
    fn default() -> Self {
        Self::new()
    }
}
