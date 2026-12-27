# Amane – Changelog

All notable changes to Amane are documented in this file.

This changelog tracks development progress, including new features, architectural improvements, bug fixes, configuration updates, and API changes.

---

## [0.1.3] – Unreleased

**Branch:** `dev`  
**Status:** In Development

## Overview of Version 0.1.3

This release focuses on refactoring Amane's internal architecture, improving panel lifecycle management, introducing a more structured panel state system, and centralizing shader configuration.

The release also improves integration between the desktop Bar, System panel, WallX wallpaper management, and Amane's IPC system.

### Added

- **Panel Registration:** Introduced panel registration and unregistration with unique string-based identifiers.
- **Panel State Management:** Added independent runtime state for registered panels.
- **Panel Details:** Introduced `PanelDetails` for retrieving panel information, including visibility, monitor association, memory state, version, and animation status.
- **Panel Versioning:** Added individual panel version tracking and version increment operations.
- **Panel Memory State:** Introduced `PanelMemory` to represent panel memory lifecycle status.
- **Panel Status:** Added explicit `Open` and `Close` states through `PanelStatus`.
- **Panel Identifier Generation:** Added random 12-character alphanumeric panel identifiers.
- **Panels IPC:** Introduced a dedicated IPC module for panel-related operations.
- **Panel Lifecycle:** Separated panel lifecycle management from the previous centralized implementation.
- **Panel Motion:** Introduced a dedicated motion module for panel animation handling.
- **Shader Source:** Added `ShaderSource` for managing shader source definitions.
- **Shader Presets:** Introduced centralized shader presets:
  - Glass
  - Blur
  - Wave
- **Shader Values:** Added `ShaderValue` for managing configurable four-component shader parameters.
- **Amane Core:** Added the `rectangle` module and integrated the Amane framework dependency.

### Changed

#### Panel Architecture

- Refactored the panel management architecture.
- Replaced integer-based panel identifiers with string-based identifiers.
- Reorganized panel state storage using `HashMap<String, PanelState>`.
- Changed panel visibility and monitor association to use individual panel state.
- Introduced active panel tracking through `active_id`.
- Updated the `Panel` trait to use string identifiers.
- Updated panel operations to accept monitor names instead of `Monitor` references.
- Refactored panel visibility queries and monitor-specific rendering.
- Improved click-catcher selection to prioritize the active panel while supporting panels running exit animations.
- Separated panel animations, lifecycle operations, IPC, and state management into dedicated modules.
- Updated public exports for panel state and runtime information.

#### Configuration & Theme

- Moved `ThemeVariant` into the `amane-theme` crate.
- Introduced `ShaderValue` with constructor and array conversion support.
- Extended `ShaderConfig` with configurable shader values.
- Centralized shader preset selection and shader source management.
- Updated the default shader configuration.
- Added predefined values for the Glass shader preset.
- Updated configuration tests to use the shared theme variant.

#### Desktop Bar & System Panel

- Refactored the desktop Bar background implementation.
- Removed the previous hardcoded shader file path.
- Integrated the shared shader configuration system.
- Added support for configurable shader presets and custom shader paths.
- Added shader path validation before passing shader files to the renderer.
- Updated the System panel to use the same background configuration as the desktop Bar.
- Improved System panel interaction through the new panel state API.

#### WallX & Wally

- Refactored Wally's internal state organization.
- Introduced a dedicated Wally state module.
- Added a dedicated Wally IPC module.
- Updated wallpaper browser integration to use the WallX state types.
- Reorganized wallpaper surface management.
- Updated panel animation imports to use the new motion module.
- Exposed the WallX animation module through the crate's public API.
- Improved desktop background implementation and removed temporary debug output.
- Updated application window registration to use dedicated callbacks.

#### Application Runtime

- Reorganized desktop window initialization.
- Updated registration of the panel catcher, screen mask, desktop Bar, wallpaper background, System panel, About panel, and WallX launcher.
- Added a dedicated `Panels` IPC endpoint.
- Updated WallX IPC registration.
- Improved separation between application startup and individual component callbacks.

### Fixed & Improved

- Removed hardcoded shader paths from the desktop Bar.
- Added validation for shader file paths before GPU shader loading.
- Removed temporary wallpaper background debug output.
- Improved panel-specific monitor visibility checks.
- Improved active panel selection during exit animations.
- Updated panel window interactions to work with string-based identifiers.
- Improved internal module organization and dependency integration.
- Applied formatting and import cleanup across modified modules.

### API & Compatibility Notes

- Panel identifiers have changed from `usize` to `String`.
- Panel operations now use monitor names (`&str`) rather than `Monitor` references.
- Panel state is now based on registered `PanelState` instances.
- Animation types have moved from the previous `animation` module into `motion`.
- `ThemeVariant` is now provided by `amane-theme`.
- Shader configuration now includes a `values` field.

Existing integrations using the previous panel API or configuration structures may require updates.

### Unknown Issues

- About Panel: The dropdown component is not yet implemented. Its current behaviour may cause errors or incomplete interactions or the system become *Panic*.

### Testing & Verification

The supplied changes show implementation and refactoring work, but do not establish that all runtime behavior has been verified.

- [ ] Verify panel registration and unregistration.
- [ ] Verify unique panel identifier generation.
- [ ] Verify panel state transitions.
- [ ] Verify active panel tracking.
- [ ] Verify multiple panels across different monitors.
- [ ] Verify panel version tracking.
- [ ] Verify panel memory lifecycle handling.
- [ ] Verify panel IPC commands.
- [ ] Verify panel opening and closing animations.
- [ ] Verify shader preset rendering (Glass, Blur, Wave).
- [ ] Verify custom WGSL shader loading.
- [ ] Verify shader configuration serialization and deserialization.
- [ ] Verify shared backgrounds between Bar and System panel.
- [ ] Verify WallX and Wally integration.
- [ ] Verify application startup and component callbacks.
- [ ] Run workspace compilation and test suites.
- [ ] Verify runtime stability and resource cleanup.

**Implementation Status:** Major architectural and component-level refactoring has been introduced. Runtime verification, API compatibility checks, and stability testing remain ongoing.

---

## Commit Messages

Suggested commit messages for this release:

### [0.1.3]

`refactor(panels): redesign panel state and lifecycle management`

Additional changes:

- `feat(panels): introduce panel registration and runtime details`
- `refactor(panels): separate lifecycle, IPC and motion modules`
- `feat(panels): add string-based panel identifiers`
- `refactor(config): centralize shader configuration and values`
- `feat(theme): introduce shader source and preset management`
- `refactor(bar): integrate configurable shader backgrounds`
- `refactor(wally): reorganize wallpaper state and IPC`
- `refactor(app): reorganize desktop component initialization`
- `refactor(core): introduce rectangle module`

---

## Development Notes

### [0.1.3]

- Panel architecture redesigned around independent registered panel states.
- Panel runtime information made accessible through structured details.
- Panel lifecycle and animation responsibilities separated.
- Shader configuration moved toward a centralized implementation.
- Desktop Bar and System panel integrated with shared shader configuration.
- Wally and WallX internal organization updated.
- API changes introduced; existing integrations may require migration.
- Runtime testing and stability verification remain ongoing.



---

## Upcoming Development

The following areas remain candidates for future development:

- **Panel Memory Management:** Improve memory allocation, retention, and cleanup across panel lifecycles.
- **Panel Lifecycle:** Refine registration, activation, deactivation, and unregistration.
- **Panel Animations:** Continue improving animation behavior and transition handling.
- **Shader System:** Expand shader presets and custom shader configuration.
- **WallX:** Continue wallpaper rendering and resource optimization.
- **Configuration:** Improve configuration validation, migration, and compatibility.
- **Niri Support:** Continue compositor integration and configuration work.
- **Desktop Bar:** Further refine the Bar and its individual components.
- **Testing:** Expand unit and integration test coverage.
- **Performance:** Continue reducing unnecessary allocations and improving resource lifecycle management.

**Note:** Features listed under Upcoming Development are planned or ongoing work and should not be considered completed in this release.