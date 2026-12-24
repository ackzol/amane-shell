# Amane – Changelog

All notable changes to Amane are documented in this file.

This changelog tracks ongoing development progress, including new features, improvements, bug fixes, configuration changes, performance optimizations, and testing status.

---

## [0.1.02] – Unreleased

**Branch:** `dev`  
**Status:** In Development

## Overview of Version 0.1.02

This version focuses on improving Amane's internal architecture, introducing the WallX wallpaper launcher, implementing native wallpaper management through Amane's layer system, and reducing resource consumption.

### Added

- **amane-wallx:** Implemented the WallX wallpaper launcher with animation support and predefined animation presets. Animation behaviour has not yet been fully tested.
- **amane-core:** Introduced core modules for centralized logging and memory mapping operations.
- **Wally Component (`src/components/wally`):** Implemented wallpaper management and wallpaper changing through an Amane layer window, with IPC integration.
- **Wallpaper Management:** Added integration between Wally, WallX, and Amane's background layer system.

### Changed

- Refactored selected internal components and adjusted parts of the project architecture.
- Improved the wallpaper management workflow and its integration with Amane's IPC system.
- Updated internal implementations to support the new core and WallX modules.

### Performance & Optimization

#### Version 0.1.01 – Initial Performance Observations

- **WallX:** Identified significant memory and CPU consumption during wallpaper discovery and rendering.
- Tested with approximately **1,291 wallpapers**.
- RAM usage reached approximately **5.8+ GB**.
- CPU utilization reached approximately **98%**.
- Wallpaper scanning, thumbnail loading, and rendering required further optimization.

#### Version 0.1.02 – Performance Improvements

- **WallX:** Significant improvements in resource consumption during wallpaper discovery and rendering.
- Tested with approximately **1,291 wallpapers**.
- RAM usage reduced to approximately **168 MB**.
- CPU utilization reduced to approximately **8–12%**.
- Virtual memory usage measured at approximately **980+ MB**.

**Current Optimization Tasks:**

- Investigate memory retention after closing `LayerWindow`.
- Improve memory cleanup and resource lifecycle management.
- Reduce unnecessary allocations during wallpaper discovery and rendering.
- Optimize image decoding, thumbnail caching, and rendering.
- Investigate virtual memory consumption and memory mapping behaviour.
- Improve resource handling when opening and closing layer windows repeatedly.

### Fixed

- **Wally:** Fixed wallpaper changing functionality.
- **WallX:** Fixed wallpaper application through the wallpaper launcher.
- Improved the integration between wallpaper selection and wallpaper application.

### Testing

- [x] Cargo dependency resolution using Git dependencies.
- [x] Project startup from the new directory.
- [x] Configuration loading from the new project location.
- [x] Wallpaper discovery.
- [x] IPC command execution.
- [x] Theme and shader rendering.
- [ ] Wallpaper thumbnail rendering.
- [ ] Layout rendering (Grid, Horizontal, Vertical, Collage, Side Angle).
- [ ] Column and item spacing configuration.
- [ ] Wallpaper selection and application.
- [ ] Wallpaper transitions.
- [ ] Panel animations and animation presets.
- [ ] Monitor-specific panel visibility.
- [ ] Primary output detection.
- [ ] Large wallpaper collection performance and stability.
- [ ] Memory cleanup after closing `LayerWindow`.
- [ ] Repeated layer window opening and closing.
- [ ] Runtime stability.

**Implementation Status:** Core implementations are in place. Further testing, performance optimization, and stability verification are pending.

---

## Commit Messages

### [0.1.0]
`feat(wallx): introduce wallpaper launcher service and window`

### [0.1.01]
`feat(wallx): implement wallpaper launcher service and window`

### [0.1.02]
`feat(core): introduce logging and memory mapping modules`

Additional changes:

- `feat(wallx): implement wallpaper launcher with animation presets`
- `feat(wally): integrate wallpaper management with Amane layer and IPC`
- `perf(wallx): reduce memory and CPU consumption during wallpaper discovery`

---

## Development Notes

### [0.1.01]

- Unreleased development snapshot from the `dev` branch.
- WallX wallpaper launcher implementation introduced.
- Large wallpaper collections caused significant memory and CPU consumption.
- Performance optimization and memory management remained ongoing tasks.
- Some features and configuration options were subject to change.
- No stability or compatibility guarantees were provided.

### [0.1.02]

- Investigate and resolve memory retention when closing `LayerWindow`.
- Improve memory management and resource cleanup across window lifecycles.
- Introduce native wallpaper transitions through Amane.
- Explore object-aware image transitions:
  - Detect objects or regions within the wallpaper image.
  - Generate outlines around detected objects.
  - Apply visual effects during wallpaper transitions.
- Further optimize wallpaper rendering and resource consumption.
- Improve overall performance and runtime stability.

---

## Upcoming Development

The following features and improvements are planned for future development and are not part of the current completed implementation.

- **Wallpaper Management:** Further refine and optimize the wallpaper implementation.
- **Wallpaper Transitions:** Develop and test native transition effects through Amane.
- **Wallpaper Scheduling:** Introduce the ability to hold or maintain a selected wallpaper for a configurable period before changing it.
- **Configuration:** Review and refine TOML, Lua, and JSON configuration support.
- **Niri Support:** Continue configuration and integration work for Niri.
- **Bar:** Begin development and refinement of the Amane bar, including its components.
- **Optimization:** Continue improving memory management, rendering performance, and resource lifecycle handling.

**Note:** Wallpaper-related improvements and transition implementation are temporarily deferred while other architectural and component-level development tasks are prioritized.