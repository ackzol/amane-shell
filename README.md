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
  <img src="https://img.shields.io/badge/Status-Experimental-7c1f1f?style=for-the-badge" alt="Experimental"/>
  <a href="https://github.com/MystiaFin/amane/stargazers">
    <img src="https://img.shields.io/github/stars/MystiaFin/amane?style=for-the-badge&logo=github&label=Amane" alt="Amane Framework Stars"/>
  </a>
</p>

---

## Introduction

**Amane Shell** is a customizable and extensible Wayland desktop shell built in Rust, powered by the [Amane](https://github.com/MystiaFin/amane).

Inspired by the flexibility of projects like [Quickshell](https://git.outfoxxed.me/quickshell/quickshell), Amane Shell aims to provide a powerful environment for building and managing desktop interfaces using native Rust components.

Rather than relying entirely on predefined desktop layouts, Amane Shell focuses on modularity, reusable components, configurable positioning, compositor integration, custom rendering and extensible desktop functionality.

The goal is to build a complete desktop shell ecosystem with a collection of built-in components, services, animations and rendering capabilities.

### What makes Amane Shell different?

- **Rust-powered:** Native Rust implementation with a focus on performance and reliability.
- **Modular architecture:** Reusable panels, widgets, launchers and desktop components.
- **Flexible positioning:** Control widget dimensions, screen positions, anchors and alignment.
- **Custom rendering:** GPU-powered visual effects using WGSL and GLSL shaders.
- **Dynamic theming:** Wallpaper-based colors, Liquid Glass, Blur Glass and solid-color themes.
- **Configurable animations:** Customize animation behavior through configuration files.
- **Compositor integration:** Adapt desktop interfaces to different Wayland compositors.
- **Extensible services:** Build additional desktop functionality without reinventing existing components.

> Amane Shell is an independent shell implementation built using the Amane framework. Its additional components, services, APIs and desktop behavior are developed as part of this project.

## Table of Contents

- [Introduction](#introduction)
- [Screenshots](#screenshots)
- [Features](#features)
- [Architecture](#architecture)
- [Theming and Rendering](#theming-and-rendering)
- [Configuration](#configuration)
- [Compositor Integration](#compositor-integration)
- [Documentation](#documentation)
- [Installation](#installation)
- [Commands](#commands)
- [Examples](#examples)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

---

## Screenshots

Visual previews of Amane Shell.

> Screenshots and demonstrations will be added as development progresses.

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

- Top, bottom, left and right panels.
- Floating and centered panels.
- Custom widget dimensions.
- Horizontal and vertical layouts.
- Configurable spacing, padding and alignment.
- Multiple panels across different monitors.
- Reusable UI components.

### 2. Anchors and Positioning

Control exactly where desktop components appear on the screen.

- Top, bottom, left and right anchors.
- Center and corner positioning.
- Horizontal and vertical alignment.
- Custom offsets and margins.
- Dynamic widget dimensions.
- Screen-aware positioning.
- Multi-monitor support.

### 3. Custom Theme Engine

A flexible theme system designed around GPU rendering and customizable visual appearances.

Supported and planned theme styles:

| Theme | Description |
|---|---|
| Wallpaper-based | Dynamic colors and appearance derived from the current wallpaper. |
| Liquid Glass | Translucent surfaces with layered visual effects. |
| Blur Glass | GPU-assisted background blur and transparency. |
| Solid Color | Minimal surfaces using configurable colors. |
| Custom Shader | User-defined shader-based appearances. |

### 4. Animation System

A configurable animation engine for desktop components.

- Entrance and exit animations.
- Position and movement transitions.
- Scale and opacity animations.
- Spring-based animations.
- Easing functions.
- Custom animation durations.
- Per-widget animation settings.
- Animation presets and reusable transitions.

### 5. Built-in Components

A collection of reusable desktop components.

- Panels and bars.
- Widgets.
- App launchers.
- Wallpaper launcher.
- System information components.
- Notification interfaces.
- Desktop overlays.
- Custom interactive components.

### 6. Built-in Services

Extend the shell using reusable services rather than implementing every system integration separately.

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

Amane Shell uses the Amane framework as its underlying Wayland shell foundation while providing its own higher-level components, services and configuration system.

The architecture is intended to be modular:

```text
Amane Shell
│
├── Core
│   ├── Application Runtime
│   ├── Event System
│   ├── Configuration Manager
│   └── IPC
│
├── Components
│   ├── Panels
│   ├── Widgets
│   ├── Launchers
│   ├── Overlays
│   └── Desktop Elements
│
├── Services
│   ├── Audio
│   ├── Network
│   ├── Bluetooth
│   ├── Notifications
│   ├── Workspaces
│   └── Wallpaper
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
│   └── Other Supported Compositors
│
└── Configuration
    ├── config.toml
    └── config.lua
```

*Architecture represents the intended project organization; individual modules may still be under development.*

---

## Theming and Rendering

Amane Shell aims to provide a customizable visual experience through GPU-accelerated rendering.

### Wallpaper-based Themes

Extract colors from the current wallpaper and use them to generate a consistent desktop color palette.

### Liquid Glass

Create translucent interfaces with layered lighting, reflections and shader-based visual effects.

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

Lua is intended for users who prefer scripting and more dynamic customization.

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

| Compositor | Integration |
|---|---|
| Niri | Layer-shell interfaces and workspace integration |
| Hyprland | Layer-shell and compositor-specific integrations |
| Sway | Layer-shell support |
| Other Wayland compositors | Subject to protocol and compositor support |

### Future Title Bar Integration

Custom compositor-aware title bars are planned as a separate integration layer.

The objective is to support consistent window decorations without tightly coupling the entire shell to a single compositor.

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
- Required system libraries for the Amane framework.

### Install the Amane Framework

Amane Shell uses the Amane framework as its underlying foundation.

```bash
git clone https://github.com/MystiaFin/amane.git

cd amane

./install.sh
```

For other installation methods and dependency requirements, refer to the [Amane framework documentation](https://mystiafin.github.io/amane).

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

| Command | Description |
|---|---|
| `amane new` | Create a starter shell project. |
| `amane dev` | Build and run the shell with automatic rebuilds. |
| `amane compile` | Compile the shell. |
| `amane run` | Start the compiled shell. |
| `amane restart` | Restart the running shell. |
| `amane clean` | Clean build artifacts. |
| `amane target` | Configure the shell project directory. |

See the [Amane CLI documentation](https://github.com/MystiaFin/amane#commands) for more information.

---

## Examples

Example implementations and configuration samples will be added as the component API develops.

Planned examples:

- Custom desktop panels.
- Multi-monitor layouts.
- Centered application launchers.
- Wallpaper selection interfaces.
- System information widgets.
- Liquid Glass components.
- Custom shader effects.
- Animated notification panels.
- Compositor-aware window interfaces.

---

## Roadmap

Amane Shell is an experimental project under active development.

- [x] Build on the Amane Rust framework.
- [ ] Develop a modular shell architecture.
- [ ] Expand reusable UI components.
- [ ] Implement flexible panel positioning and anchors.
- [ ] Develop a unified animation system.
- [ ] Implement wallpaper-based theme generation.
- [ ] Develop Liquid Glass and Blur Glass rendering.
- [ ] Add TOML configuration support.
- [ ] Add Lua scripting support.
- [ ] Expand compositor integrations.
- [ ] Implement compositor-aware title bars.
- [ ] Improve multi-monitor support.
- [ ] Expand built-in desktop services.
- [ ] Publish comprehensive developer documentation.

*Roadmap items are subject to change as development progresses.*

---

## Contributing

Contributions, ideas and technical discussions are welcome.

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