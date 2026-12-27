<<<<<<< HEAD
# Amane overlay geometry fix

Replace the existing `src/overlay/` directory with this `src/overlay/` directory.

Fixes:
- `Region::left()` and `top()` now return the origin (`x`, `y`).
- Adds `right()` and `bottom()` as origin plus size.
- Adds `Region::new`, centre/contains/validation helpers.
- `place_popover` positions below the anchor, flips above when appropriate,
  and clamps to the screen bounds.
- Includes unit tests for region edges, screen clamping, and flipping.

Important position note:
The geometry helper needs the actual button rectangle (`anchor`) and the
monitor rectangle (`screen`) in the same coordinate space. The Amane cheat
sheet documents LayerWindow anchors and margins, but does not document a
widget-bounds API or absolute x/y setter for LayerWindow. Therefore this
folder computes the correct position once you supply the button bounds; it
cannot automatically discover the clicked button's real screen position by
itself. Your current Quick Settings LayerWindow still uses fixed top/right
margins until the app can provide the anchor bounds or a supported positioning
mechanism.
=======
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

Inspired by projects such as [Quickshell](https://git.outfoxxed.me/quickshell/quickshell), Amane aims to provide a modular environment for developing desktop interfaces using native Rust components.

The project focuses on reusable components, configurable positioning, compositor integration, custom rendering, animations, and desktop services.

Amane is currently experimental and under active development. Its APIs, architecture, and features may change.


> **NOTE:** Development is currently being carried out on the dev branch. The main branch does not yet contain the latest stable or verified implementation. All recent changes and ongoing development should be referenced from dev until the project is ready for a stable release.

### Framework Preview

![Amane Framework Preview](docs/screenshots/amane-framework-preview.gif)

## Screenshots

<table>
  <tr>
    <td align="center">
      <img src="docs/screenshots/amane-shell-01.jpg" width="420" alt="Amane Shell Screenshot 1">
    </td>
    <td align="center">
      <img src="docs/screenshots/amane-shell-02.jpg" width="420" alt="Amane Shell Screenshot 2">
    </td>
  </tr>
</table>


## Project Goals

- **Rust-powered:** Build desktop functionality using native Rust.
- **Modular architecture:** Develop reusable panels, widgets, and services.
- **Flexible positioning:** Support configurable dimensions, anchors, and alignment.
- **Custom rendering:** Explore GPU-powered visual effects using WGSL shaders.
- **Dynamic theming:** Provide configurable colours and shader-based appearances.
- **Animation system:** Develop reusable transitions and animation presets.
- **Wayland integration:** Build desktop interfaces around Wayland protocols.
- **Extensibility:** Provide a foundation for additional desktop functionality.

## Project Structure

The repository is organized into independent crates and application components.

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

## Components and Crates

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

### Amane Service

Contains application services and configuration infrastructure.

- Configuration parsing.
- Configuration management.
- Configuration file watching.
- Database services.
- Database migrations and transitions.

### Amane Theme

Provides visual styling and rendering infrastructure.

- Colour management.
- Theme modes and variants.
- Shader source management.
- Shader presets.
- WGSL shader resources.

### Amane WallX

Provides wallpaper-related functionality.

- Wallpaper discovery.
- Wallpaper repositories.
- Wallpaper searching.
- Thumbnail management.
- Wallpaper state management.
- Animation and transition infrastructure.

### Amane Notification

A separate crate for notification-related functionality.

## Application Components

The shell application contains components for the desktop interface.

| Component  | Responsibility                                  |
| ---------- | ----------------------------------------------- |
| Bar        | Desktop bar and its UI components               |
| About      | About panel                                     |
| System     | System information panel                        |
| Wally      | Wallpaper management and background integration |
| WallX      | Wallpaper browsing interface                    |
| Screenmask | Desktop overlay functionality                   |

Component functionality and implementation may evolve during development.

## Technology

Amane is developed primarily using:

- Rust
- Cargo
- Wayland
- Amane Framework
- WGSL
- TOML
- Lua

## Development

### Requirements

- Linux
- Wayland session
- Compatible Wayland compositor
- Rust toolchain
- Cargo
- Dependencies required by the Amane Framework

### Clone the Repository

```bash
git clone https://github.com/ackzol/amane-shell.git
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

These are the standard Cargo development commands. Additional runtime requirements may depend on the Amane Framework and the current implementation.

## Configuration

Example configuration files are provided in the repository:

```text
example-config.toml
example-config.lua
```

Configuration support and available options depend on the current implementation.

See the `docs/` directory for additional configuration documentation.

## Development Branches

Amane uses separate branches for maintained code and ongoing development.

| Branch | Purpose                                 |
| ------ | --------------------------------------- |
| `main` | Main project branch                     |
| `dev`  | Active development and upcoming changes |

Changes developed in `dev` are reviewed before being merged into `main`.

There is currently no stable release.

## Roadmap

The project is evolving. Current development areas include:

- Improving the internal architecture.
- Developing reusable desktop components.
- Improving panel lifecycle and state management.
- Expanding theme and shader functionality.
- Improving wallpaper management.
- Improving memory and resource management.
- Expanding compositor integration.
- Improving documentation and testing.

Roadmap items are subject to change.

## Contributing

Contributions, bug reports, suggestions, and technical discussions are welcome.

Before contributing, please read [CONTRIBUTING.md](CONTRIBUTING.md).

For larger changes, open an issue or discussion before starting implementation.

## Documentation

Project documentation and configuration references are maintained in the `docs/` directory.

**Amane Framework:**

- [Framework Repository](https://github.com/MystiaFin/amane)
- [Framework Documentation](https://mystiafin.github.io/amane)

## License

Refer to the repository's `LICENSE` file for licensing information.

---

<p align="center">
 <b>Amane Shell - </b> Built with Rust. Designed for Wayland. Made for customization.
</p>
>>>>>>> dd70c9e (docs: update README and project documentation)
