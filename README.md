# Amane Shell

<p align="center">
  <img src="https://github.com/MystiaFin/amane/raw/main/amane.svg" alt="Amane Logo" width="180"/>
</p>

<h3 align="center">A Modern, Extensible Wayland Desktop Shell — Built Entirely in Rust.</h3>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/Branch-dev-blue?style=for-the-badge" alt="Development Branch"/>
  <img src="https://img.shields.io/badge/Status-Experimental-red?style=for-the-badge" alt="Experimental"/>
  <a href="https://github.com/MystiaFin/amane">
    <img src="https://img.shields.io/github/stars/MystiaFin/amane?style=for-the-badge&logo=github&label=Amane%20Framework" alt="Amane Framework"/>
  </a>
</p>

---

## Introduction

**Amane Shell** is a customizable and extensible Wayland desktop shell built entirely in Rust, powered by the [Amane Framework](https://github.com/MystiaFin/amane).

Inspired by projects such as [Quickshell](https://git.outfoxxed.me/quickshell/quickshell), Amane explores a modular approach to building desktop interfaces with native Rust components.

The project focuses on reusable desktop components, panel management, compositor integration, custom rendering, animations, wallpaper management, and supporting desktop services.

This repository is currently on the **`dev` branch**. It contains ongoing implementation work, architectural changes, experiments, and features that may not yet be available in `main`.

> **Development notice:** This branch is experimental. APIs, configuration formats, internal architecture, and runtime behaviour may change without maintaining backward compatibility. It is not a stable release.

## Project Goals

- **Rust-powered:** Develop desktop functionality using native Rust.
- **Modular architecture:** Separate reusable components, panels, services, and rendering infrastructure.
- **Panel management:** Build flexible panel lifecycle, positioning, state, and overlay systems.
- **Custom rendering:** Explore GPU-powered visual effects using WGSL shaders.
- **Dynamic theming:** Support configurable colours, themes, and shader presets.
- **Animation system:** Develop reusable transitions and motion infrastructure.
- **Wayland integration:** Build desktop interfaces around Wayland protocols.
- **Extensibility:** Establish a foundation for additional desktop functionality.

## Architecture

Amane is organized into independent Rust crates and application-level components.

The development branch is actively refining the boundaries between these systems.

```text
Amane Shell
│
├── Application
│   ├── Desktop Bar
│   ├── Dock
│   ├── About Panel
│   ├── System Components
│   ├── Wallpaper Interface
│   └── Screen Overlay
│
├── Amane Panels
│   ├── Panel State
│   ├── Panel Lifecycle
│   ├── Positioning
│   ├── Overlay
│   ├── Motion & Animation
│   └── IPC
│
├── Amane Service
│   ├── Configuration
│   ├── Database
│   └── Launcher
│
├── Amane Theme
│   ├── Colour Management
│   ├── Theme System
│   └── Shader Presets & Sources
│
├── Amane WallX
│   ├── Wallpaper Repository
│   ├── Scanner & Search
│   ├── Thumbnail Processing
│   ├── Page Management
│   └── Wallpaper State
│
├── Amane Notification
│
└── Amane Core
    ├── Logging
    ├── Memory Mapping
    └── Shared Utilities
```

## Repository Structure

```text
amane/
├── crates/
│   ├── amane-core/
│   ├── amane-notification/
│   ├── amane-panels/
│   ├── amane-service/
│   ├── amane-theme/
│   └── amane-wallx/
│
├── docs/
├── icon/
├── src/
│   ├── animation/
│   ├── components/
│   │   ├── bar/
│   │   ├── dock/
│   │   ├── wally/
│   │   └── wallys/
│   ├── core/
│   ├── theme/
│   ├── app.rs
│   ├── ipc.rs
│   ├── main.rs
│   └── settings.rs
│
├── Cargo.toml
├── Cargo.lock
├── CHANGELOG.md
├── CONTRIBUTING.md
├── README.md
├── example-config.lua
└── example-config.toml
```

## Core Crates

### Amane Core

Provides foundational utilities shared across the project.

- Logging infrastructure.
- Memory mapping utilities.
- Shared core functionality.

### Amane Panels

Provides infrastructure for managing desktop panels.

- Panel state management.
- Panel lifecycle operations.
- Panel positioning and overlays.
- Animation and motion infrastructure.
- Panel IPC functionality.

The development branch is refining panel identifiers, state handling, lifecycle responsibilities, and communication between panel components.

### Amane Service

Contains application services and configuration infrastructure.

- Configuration parsing and management.
- Configuration file watching.
- Database services.
- Database migrations and transitions.
- Launcher-related functionality.

### Amane Theme

Provides visual styling and rendering infrastructure.

- Colour management.
- Theme modes and variants.
- Shader source management.
- Shader presets.
- WGSL shader resources.

### Amane WallX

Provides wallpaper-related functionality.

- Wallpaper discovery and scanning.
- Wallpaper repositories.
- Wallpaper searching.
- Thumbnail management.
- Page and wallpaper state management.
- Animation and transition infrastructure.

### Amane Notification

A separate crate for notification-related functionality.

## Application Components

The shell application contains components responsible for the desktop interface.

| Component | Responsibility |
|---|---|
| Bar | Desktop bar and its UI components |
| About | About panel |
| System | System information panel |
| Dock | Desktop dock |
| Wally | Wallpaper management and background integration |
| WallX | Wallpaper browsing interface |
| Screenmask | Desktop overlay functionality |

Component functionality and implementation may evolve during development.

## Development Work

The `dev` branch is where ongoing architectural and implementation work takes place.

Current areas of development include:

- Refactoring panel state and lifecycle management.
- Separating panel IPC, positioning, overlays, and motion responsibilities.
- Improving application component integration.
- Refining theme configuration and shader management.
- Improving WallX state, IPC, and wallpaper processing.
- Developing desktop UI components.
- Improving resource and memory management.
- Expanding testing and documentation.

Some changes may be partially implemented or awaiting further integration. Their presence in the source tree does not necessarily mean they are complete or runtime-verified.

## Technology

Amane is developed primarily using:

- Rust
- Cargo
- Wayland
- Amane Framework
- WGSL
- TOML
- Lua

## Development Setup

### Requirements

- Linux
- Wayland session
- Compatible Wayland compositor
- Rust toolchain
- Cargo
- Dependencies required by the Amane Framework

### Clone the Development Branch

```bash
git clone -b dev <AMANE-SHELL-REPOSITORY>
cd amane
```

### Build

```bash
cargo build
```

### Run

```bash
cargo run
```

These are the standard Cargo development commands. Additional runtime requirements may depend on the Amane Framework, compositor, and current implementation.

## Configuration

Example configuration files are available in the repository:

```text
example-config.toml
example-config.lua
```

Configuration support and available options may change during development.

Refer to the `docs/` directory and the example configuration files for the current implementation.

## Branch Strategy

Amane uses separate branches for maintained code and active development.

| Branch | Purpose |
|---|---|
| `main` | Maintained project branch |
| `dev` | Active development, refactoring, and upcoming changes |

### Development Workflow

1. New features and architectural changes are developed in `dev`.
2. Changes are tested and reviewed during development.
3. Completed changes are prepared for integration.
4. Reviewed changes are merged into `main`.

The `dev` branch may contain unfinished work and breaking changes that are not present in `main`.

## Roadmap

Development priorities may change as the architecture evolves.

Current areas of focus:

- Improve the panel management architecture.
- Develop reusable desktop components.
- Improve panel lifecycle and state management.
- Expand theme and shader functionality.
- Improve wallpaper processing and management.
- Improve memory and resource management.
- Expand compositor integration.
- Improve testing and documentation.

## Contributing

Contributions, bug reports, feature suggestions, and technical discussions are welcome.

Before contributing, read [CONTRIBUTING.md](CONTRIBUTING.md).

For larger architectural changes, open an issue or discussion before beginning implementation.

The preferred target for ongoing development contributions is `dev`.

## Documentation

Project documentation and configuration references are maintained in the `docs/` directory.

**Amane Framework**

- [Framework Repository](https://github.com/MystiaFin/amane)
- [Framework Documentation](https://mystiafin.github.io/amane)

## Version and Stability

**Current branch:** `dev`

**Release status:** Not yet stable.

Amane Shell is under active development. No stable release is currently being announced by this development branch.

Refer to the repository's `CHANGELOG.md` for documented changes. Development changes should be reviewed before being considered part of the maintained `main` branch.

## License

Refer to the repository's `LICENSE` file for licensing information.

---

<p align="center">
  <b>Amane Shell</b><br/>
  Built with Rust. Designed for Wayland. Made for customization.
</p>