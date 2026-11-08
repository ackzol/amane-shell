# Amane – Changelog

All notable changes to Amane are documented in this file.

This changelog tracks local development progress, including features, improvements, fixes, configuration changes, and testing status.

---

## [0.1.01] - Unreleased

**Branch:** `dev`  
**Status:** Development

### Added

- **WallX:** Introduced the wallpaper launcher service.
- **WallX:** Added the wallpaper launcher window using Amane's panel system.
- **WallX:** Added initial wallpaper layout support:
  - Grid
  - Horizontal
  - Vertical
  - Collage
  - Side Angle
- **WallX:** Added wallpaper thumbnail rendering and display-name components.
- **WallX:** Added configurable layout options, including columns and item spacing.
- **Panels:** Added centralized panel runtime state management.
- **Panels:** Added panel state generation tracking.
- **Panels:** Added primary display output management.
- **Panels:** Added optional monitor targeting for panel visibility.
- **Panels:** Added documentation for panel state fields and service intervals.
- **GitIgnore** Added .gitignore for Ignore Cargo.lock & target folder

### Changed

- **Project Structure:** Migrated the project from `~/.config/amane/` to `/home/part/Program-Files/amane/`.
- **Dependencies:** Replaced local Amane library path dependencies with the GitHub repository:
  - Repository: `https://github.com/MystiaFin/amane.git`
  - Updated the root `Cargo.toml`.
  - Updated `crates/amane-panels/Cargo.toml`.
  - Updated `crates/amane-theme/Cargo.toml`.
- **Documentation:** Updated `README.md` to reflect the current project structure and development.
- **Configuration:** Updated `config.toml` wallpaper settings.
  - Modified wallpaper directory path.
  - Added layout configuration.
  - Added column configuration.
  - Added item spacing configuration.
  - Removed recursive wallpaper discovery configuration.
- **WallX:** Updated wallpaper configuration structures with `WallpaperLayout` and `WallpaperTransition`.
- **WallX:** Updated IPC handling in the wallpaper service.
- **WallX:** Updated layer positioning in the wallpaper launcher window.
- **WallX:** Updated wallpaper-related IPC command execution in `main.rs`.
- **Panels:** Refactored monitor matching to use `Option<String>`.
- **Panels:** Replaced the previous global `OnceLock` primary-output storage with centralized panel state.
- **Panels:** Improved panel visibility checks and active-panel detection.
- **Panels:** Updated catcher click handling to explicitly close the active panel.
- **Bar:** Updated `SHADER_PATH`.
- **Bar:** Removed explicit shader configuration calls from the bar window initialization.
- **Panels:** Improved code formatting, readability, and inline documentation.

### Performance & Optimization

- **WallX:** Identified a significant memory and CPU usage issue during wallpaper discovery and rendering.
  - Tested with approximately 1,120 wallpapers.
  - RAM usage reached approximately 5.8+ GB.
  - CPU utilization reached approximately 98%.
- Further optimization of wallpaper scanning, thumbnail loading, and rendering is required.

### Fixed

- **Panels:** Improved monitor-specific panel visibility handling.
- **Panels:** Improved detection of active and exiting panel animations.
- **Panels:** Improved primary output state management.
- **IPC:** Updated wallpaper service IPC handling and command execution.

### Testing

- [x] Cargo dependency resolution using Git dependencies.
- [x] Project startup from the new directory.
- [x] Configuration loading from the new project location.
- [x] Wallpaper discovery.
- [ ] Wallpaper thumbnail rendering.
- [ ] Layout rendering (Grid, Horizontal, Vertical, Collage, Side Angle).
- [ ] Column and item spacing configuration.
- [ ] Wallpaper selection and application.
- [ ] Wallpaper transitions.
- [ ] Panel animations.
- [ ] Monitor-specific panel visibility.
- [ ] Primary output detection.
- [x] IPC command execution.
- [x] Theme and shader rendering.
- [ ] Large wallpaper collection performance.
- [ ] Runtime stability.

**Implementation Status:** Changes implemented, testing pending.

---

## [0.1.0] 
    feat(wallx): introduce wallpaper launcher service and window But Not yet Tested

## Development Notes

- This is an unreleased development snapshot from the `dev` branch.
- WallX has been implemented but is not yet fully tested.
- Large wallpaper collections currently cause significant resource consumption.
- Performance optimization and memory management remain ongoing tasks.
- Some features and configuration options may change during development.
- No stability or compatibility guarantees are provided.
- Version numbers will be assigned when an appropriate release is prepared.
