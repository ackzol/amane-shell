# Amane Shell

<p align="center">
  <img src="https://github.com/MystiaFin/amane/raw/main/amane.svg" alt="Amane Logo" width="180"/>
</p>

<h3 align="center">A Modern, Extensible Wayland Desktop Shell — Built Entirely in Rust.</h3>

<p align="center">
  <a href="https://github.com/MystiaFin/amane">
    <img src="https://img.shields.io/badge/Powered%20by-Amane-de7979?style=for-the-badge" alt="Powered by Amane"/>
  </a>
  <img src="https://img.shields.io/badge/Language-Rust-16151d?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/Version-0.1.02-7c1f1f?style=for-the-badge" alt="Version 0.1.02"/>
  <img src="https://img.shields.io/badge/Status-Experimental-7c1f1f?style=for-the-badge" alt="Experimental"/>
  <a href="https://github.com/MystiaFin/amane/stargazers">
    <img src="https://img.shields.io/github/stars/MystiaFin/amane?style=for-the-badge&logo=github&label=Amane" alt="Amane Framework Stars"/>
  </a>
</p>

---

## Introduction

**Amane Shell** is a customizable and extensible Wayland desktop shell built entirely in Rust, powered by the [Amane Framework](https://github.com/MystiaFin/amane).

Inspired by the flexibility of projects like [Quickshell](https://git.outfoxxed.me/quickshell/quickshell), Amane Shell aims to provide a powerful environment for building and managing desktop interfaces through native Rust components.

Rather than relying entirely on predefined desktop layouts, Amane Shell focuses on modularity, reusable components, configurable positioning, compositor integration, custom rendering, and extensible desktop functionality.

The long-term goal is to build a complete desktop shell ecosystem with built-in components, system services, animations, rendering capabilities, and flexible configuration interfaces.

### What makes Amane Shell different?

- **Rust-powered:** Native Rust implementation focused on performance and resource efficiency.
- **Modular architecture:** Reusable panels, widgets, launchers, and desktop components.
- **Flexible positioning:** Configurable widget dimensions, screen positions, anchors, and alignment.
- **Custom rendering:** GPU-powered visual effects using WGSL and GLSL shaders.
- **Dynamic theming:** Wallpaper-based colors, Liquid Glass, Blur Glass, and solid-color themes.
- **Configurable animations:** Reusable animation presets and customizable transitions.
- **Compositor integration:** Designed to work with multiple Wayland compositors.
- **Extensible services:** A foundation for building additional desktop functionality.

> Amane Shell is an independent shell implementation built using the Amane Framework. Its components, services, APIs, and desktop behavior are developed as part of this project.

**Current Development:** Version 0.1.02 focuses on the WallX wallpaper launcher, Wally wallpaper management, core logging and memory mapping modules, and improvements to resource consumption.

---

## Table of Contents

- [Introduction](#introduction)
- [Version 0.1.02](#version-0102)
- [Screenshots](#screenshots)
- [Features](#features)
- [Architecture](#architecture)
- [Theming and Rendering](#theming-and-rendering)
- [Configuration](#configuration)
- [Compositor Integration](#compositor-integration)
- [Performance](#performance)
- [Documentation](#documentation)
- [Installation](#installation)
- [Commands](#commands)
- [Examples](#examples)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

---

## Version 0.1.02

**Version:** `0.1.02`  
**Branch:** `dev`  
**Status:** Unreleased / Experimental

Version 0.1.02 introduces improvements to the internal architecture and wallpaper management workflow.

### What's New

#### 1. Amane Core

Introduced `amane-core` to provide foundational system-level utilities.

- Centralized logging infrastructure.
- Memory mapping modules.
- Shared core functionality for internal components.

#### 2. WallX – Wallpaper Launcher

Introduced the WallX wallpaper launcher with its own wallpaper management interface.

- Wallpaper discovery.
- Multiple wallpaper layouts.
- Animation infrastructure.
- Predefined animation presets.
- Integration with Amane's layer window system.

Animation behavior and layout rendering are still undergoing testing.

#### 3. Wally – Wallpaper Management

Introduced the Wally component under `src/components/wally`.

- Wallpaper selection and changing.
- Background layer integration.
- IPC-based communication.
- Integration with the Amane wallpaper management workflow.

#### 4. Performance Improvements

Improved resource consumption during wallpaper discovery and rendering.

Initial testing with approximately 1,291 wallpapers showed significant improvements compared with version 0.1.01.

| Metric          |       0.1.01 |   0.1.02 |
| --------------- | -----------: | -------: |
| RAM Usage       |      5.8+ GB |  ~168 MB |
| CPU Utilization |         ~98% |   ~8–12% |
| Virtual Memory  | Not recorded | ~980+ MB |

_These are development observations, not standardized benchmarks. Results may vary depending on the system and workload._

### Current Development Status

- [x] Core logging implementation.
- [x] Memory mapping module implementation.
- [x] WallX launcher implementation.
- [x] Wallpaper discovery.
- [x] Wally wallpaper management integration.
- [x] IPC command execution.
- [x] Initial performance improvements.
- [ ] Complete animation testing.
- [ ] Thumbnail rendering verification.
- [ ] Memory cleanup after closing layer windows.
- [ ] Large wallpaper collection stability testing.
- [ ] Complete compositor and multi-monitor testing.

---

## Screenshots

Visual previews of Amane Shell.

Screenshots and demonstrations will be added as development progresses.

<!-- Add screenshots here -->

<!--
<p align="center">
  <img src="assets/screenshots/desktop.png" width="90%" alt="Amane Shell Desktop"/>
</p>
-->

---

## Features

Amane Shell is designed around reusable components and configurable desktop experiences.

### 1. Panels and Widgets

Create desktop panels and widgets with flexible layouts and positioning.

- Top, bottom, left, and right panels.
- Floating and centered panels.
- Custom widget dimensions.
- Horizontal and vertical layouts.
- Configurable spacing, padding, and alignment.
- Multiple panels across different monitors.
- Reusable UI components.

### 2. Anchors and Positioning

Control where desktop components appear on the screen.

- Top, bottom, left, and right anchors.
- Center and corner positioning.
- Horizontal and vertical alignment.
- Custom offsets and margins.
- Dynamic widget dimensions.
- Screen-aware positioning.
- Multi-monitor support.

### 3. Custom Theme Engine

A flexible theme system designed around GPU rendering and customizable visual appearances.

| Theme           | Description                                                       |
| --------------- | ----------------------------------------------------------------- |
| Wallpaper-based | Dynamic colors and appearance derived from the current wallpaper. |
| Liquid Glass    | Translucent surfaces with layered visual effects.                 |
| Blur Glass      | Background blur and transparency effects.                         |
| Solid Color     | Minimal surfaces using configurable colors.                       |
| Custom Shader   | User-defined shader-based appearances.                            |

### 4. Animation System

A configurable animation infrastructure for desktop components.

- Entrance and exit animations.
- Position and movement transitions.
- Scale and opacity animations.
- Spring-based animations.
- Easing functions.
- Custom animation durations.
- Per-widget animation settings.
- Animation presets and reusable transitions.

_Animation infrastructure is being developed and requires further testing._

### 5. Built-in Components

A collection of reusable desktop components.

- Panels and bars.
- Widgets.
- Application launchers.
- WallX wallpaper launcher.
- Wally wallpaper management.
- System information components.
- Notification interfaces.
- Desktop overlays.
- Custom interactive components.

### 6. Built-in Services

Extend the shell using reusable services instead of implementing every system integration separately.

Planned and integrated service areas include:

- Audio management.
- Network monitoring.
- Bluetooth management.
- Notifications.
- Workspace information.
- Wallpaper management.
- Configuration management.
- Desktop IPC and events.

### 7. Compositor-based Title Bars

A planned feature for integrating custom window title bars with supported Wayland compositors.

The objective is to provide a consistent title bar experience across different desktop environments, with compositor-specific integration where required.

---

## Architecture

Amane Shell uses the Amane Framework as its underlying Wayland shell foundation while providing its own higher-level components, services, and configuration system.

The project follows a modular architecture:

```text
Amane Shell
│
├── Core
│   ├── Application Runtime
│   ├── Logging
│   ├── Memory Mapping
│   ├── Event System
│   ├── Configuration Manager
│   └── IPC
│
├── Components
│   ├── Panels
│   ├── Widgets
│   ├── Launchers
│   │   └── WallX
│   ├── Wally
│   ├── Overlays
│   └── Desktop Elements
│
├── Services
│   ├── Wallpaper Management
│   ├── Database
│   ├── Configuration
│   ├── Audio
│   ├── Network
│   ├── Bluetooth
│   ├── Notifications
│   └── Workspaces
│
├── Rendering
│   ├── Theme Engine
│   ├── WGSL Shaders
│   ├── GLSL Shaders
│   ├── Blur Effects
│   └── Glass Effects
│
├── Animation
│   ├── Transitions
│   ├── Easing
│   ├── Spring Animations
│   └── Animation Presets
│
├── Compositor Integration
│   ├── Niri
│   ├── Hyprland
│   ├── Sway
│   └── Other Supported Compositors
│
└── Configuration
    ├── config.toml
    └── config.lua
```

_This represents the intended project organization. Individual modules and integrations may still be under development._

---

## Theming and Rendering

Amane Shell aims to provide a customizable visual experience through GPU-accelerated rendering.

### Wallpaper-based Themes

Extract colors from the current wallpaper and use them to generate a consistent desktop color palette.

### Liquid Glass

Create translucent interfaces with layered lighting, reflections, and shader-based visual effects.

### Blur Glass

Use background sampling and GPU rendering techniques to create blurred translucent surfaces.

### Solid Colors

Provide lightweight and minimal visual styles without requiring complex shader effects.

### Custom Shaders

Allow advanced users to customize visual effects through WGSL and GLSL shader implementations.

---

## Configuration

Amane Shell aims to support multiple configuration formats.

Configuration files are intended to be stored in:

```text
~/.config/amane/
│
├── config.toml
├── config.lua
│
├── themes/
│   ├── default.toml
│   └── custom.toml
│
├── shaders/
│   ├── liquid_glass.wgsl
│   └── blur_glass.wgsl
│
└── assets/
```

### TOML Configuration

TOML provides a structured and readable approach for configuring the desktop shell.

Example of the intended configuration format:

```toml
[shell]
name = "Amane Shell"

[theme]
variant = "liquid-glass"
wallpaper_based = true

[animation]
enabled = true
duration = 300
easing = "ease-out"

[panels.top]
enabled = true
anchor = "top"
position = "center"
width = "fill"
height = 40

[panels.bottom]
enabled = true
anchor = "bottom"
position = "center"
height = 60
```

### Lua Configuration

Lua is intended for users who prefer scripting and dynamic customization.

The planned Lua configuration API will allow users to:

- Define panels and widgets.
- Control component positioning.
- Configure animations.
- Customize themes.
- Register reusable functions.
- Define event handlers.
- Extend shell behavior.

> TOML and Lua configuration support are planned configuration interfaces. Their availability depends on implementation progress.

---

## Compositor Integration

Amane Shell is designed for Wayland compositors that support the required layer-shell functionality.

Target compositor integrations include:

| Compositor                | Integration                                      |
| ------------------------- | ------------------------------------------------ |
| Niri                      | Layer-shell interfaces and workspace integration |
| Hyprland                  | Layer-shell and compositor-specific integrations |
| Sway                      | Layer-shell support                              |
| Other Wayland compositors | Subject to protocol and compositor support       |

### Future Title Bar Integration

Custom compositor-aware title bars are planned as a separate integration layer.

The objective is to support consistent window decorations without tightly coupling the entire shell to a single compositor.

---

## Performance

Performance and resource management are important development priorities for Amane Shell.

Version 0.1.02 introduces significant improvements to wallpaper discovery and rendering resource consumption.

### Current Optimization Priorities

- Reduce memory retention after closing `LayerWindow`.
- Improve memory cleanup and resource lifecycle management.
- Reduce unnecessary allocations during wallpaper discovery.
- Optimize image decoding and thumbnail caching.
- Improve rendering efficiency.
- Investigate virtual memory consumption.
- Improve repeated window opening and closing behavior.

Further performance measurements and stability testing are ongoing.

---

## Documentation

Documentation and guides will cover:

- Getting started.
- Project architecture.
- Creating panels.
- Building custom widgets.
- Anchors and positioning.
- Animation configuration.
- Theme development.
- WGSL and GLSL shader customization.
- Built-in services.
- Compositor integration.
- TOML and Lua configuration.

**Framework documentation:**

https://mystiafin.github.io/amane

**Framework repository:**

https://github.com/MystiaFin/amane

---

## Installation

### Requirements

- Linux with a Wayland session.
- A compatible Wayland compositor.
- Rust toolchain and Cargo.
- Required system libraries for the Amane Framework.

### Install the Amane Framework

Amane Shell uses the Amane Framework as its underlying foundation.

```bash
git clone https://github.com/MystiaFin/amane.git

cd amane

./install.sh
```

For other installation methods and dependency requirements, refer to the [Amane Framework documentation](https://mystiafin.github.io/amane).

### Amane Shell

Clone this project and follow its build instructions.

```bash
git clone <AMANE-SHELL-REPOSITORY>

cd <AMANE-SHELL-DIRECTORY>
```

> Replace the repository placeholder with the actual Amane Shell repository URL.

---

## Commands

The shell's development workflow is built around the Amane CLI.

| Command         | Description                                      |
| --------------- | ------------------------------------------------ |
| `amane new`     | Create a starter shell project.                  |
| `amane dev`     | Build and run the shell with automatic rebuilds. |
| `amane compile` | Compile the shell.                               |
| `amane run`     | Start the compiled shell.                        |
| `amane restart` | Restart the running shell.                       |
| `amane clean`   | Clean build artifacts.                           |
| `amane target`  | Configure the shell project directory.           |

See the [Amane CLI documentation](https://github.com/MystiaFin/amane#commands) for more information.

---

## Examples

Example implementations and configuration samples will be added as the component API develops.

Planned examples:

- Custom desktop panels.
- Multi-monitor layouts.
- Centered application launchers.
- WallX wallpaper selection interfaces.
- System information widgets.
- Liquid Glass components.
- Custom shader effects.
- Animated notification panels.
- Compositor-aware window interfaces.

---

## Roadmap

Amane Shell is an experimental project under active development.

### Core and Architecture

- [x] Build on the Amane Rust framework.
- [x] Introduce core logging infrastructure.
- [x] Introduce memory mapping modules.
- [ ] Further modularize the shell architecture.
- [ ] Improve resource lifecycle management.

### Components and Services

- [x] Implement initial WallX wallpaper launcher.
- [x] Integrate Wally wallpaper management.
- [ ] Expand reusable UI components.
- [ ] Develop additional built-in desktop services.
- [ ] Develop the Amane bar and its components.

### Rendering and Animation

- [x] Introduce animation infrastructure and presets.
- [ ] Complete animation testing.
- [ ] Implement native wallpaper transitions.
- [ ] Develop wallpaper-based theme generation.
- [ ] Develop Liquid Glass and Blur Glass rendering.
- [ ] Expand custom shader support.

### Configuration and Integration

- [ ] Finalize TOML configuration support.
- [ ] Add Lua scripting support.
- [ ] Expand Niri integration.
- [ ] Improve Hyprland and Sway integration.
- [ ] Improve multi-monitor support.
- [ ] Implement compositor-aware title bars.

### Stability and Performance

- [x] Improve initial wallpaper discovery performance.
- [ ] Optimize memory usage and cleanup.
- [ ] Improve thumbnail rendering and caching.
- [ ] Complete large wallpaper collection testing.
- [ ] Improve runtime stability.

### Documentation and Release

- [ ] Publish comprehensive developer documentation.
- [ ] Add component development examples.
- [ ] Prepare the first stable release.

_Roadmap items are subject to change as development progresses._

---

## Contributing

Contributions, ideas, and technical discussions are welcome.

If you would like to contribute:

1. Fork the repository.
2. Create a feature branch.
3. Implement your changes.
4. Test your implementation.
5. Submit a pull request.

For larger changes, consider discussing the proposed implementation before opening a pull request.

---

## License

Refer to the `LICENSE` file in this repository for licensing information.

---

<p align="center">
  <b>Amane Shell</b>
  <br/>
    Built with Rust. Designed for Wayland. Made for customization.
  <br/><br/>
  <a href="https://github.com/MystiaFin/amane">Powered by Amane Framework</a>
</p>
