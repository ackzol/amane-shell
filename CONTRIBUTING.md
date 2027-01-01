# Contributing to Amane Shell

Thank you for your interest in contributing to Amane Shell.

Amane is an experimental Rust-based Wayland desktop shell. Contributions that improve its architecture, reliability, performance, documentation, and functionality are welcome.

Before contributing, please read the guidelines below.

## 1. Development Status

Amane is currently under active development.

- No stable release is available.
- APIs and internal architecture may change.
- Features may be incomplete.
- Contributions may require adjustments as the project evolves.

Please consider this before building external projects against internal APIs.

## 2. Getting Started

### Requirements

- Linux
- Wayland session
- Rust toolchain
- Cargo
- Required Amane Framework dependencies

### Fork the Repository

Fork the project on GitHub and clone your fork.

```bash
git clone https://github.com/ackzol/amane-shell.git
cd amane-shell
```

Add the original repository as an upstream remote:

```bash
git remote add upstream https://github.com/MystiaFin/amane.git
```

## 3. Branching Strategy

Amane maintains two primary branches.

| Branch | Purpose |
|---|---|
| `main` | Main project branch |
| `dev` | Active development branch |

Contributions should normally target `dev`.

The `main` branch is updated through reviewed and approved merges from development.

### Create a Feature Branch

Start from the latest development branch:

```bash
git checkout dev
git pull upstream dev
git checkout -b feature/your-feature-name
```

Recommended branch naming:

```text
feature/add-panel-component
fix/panel-state
refactor/theme-system
docs/update-readme
test/panel-lifecycle
```

## 4. Development Guidelines

### Rust Code

- Follow standard Rust conventions.
- Prefer clear and descriptive names.
- Keep modules focused on a single responsibility.
- Avoid unnecessary dependencies.
- Handle errors explicitly.
- Avoid unnecessary allocations and resource retention.
- Document public APIs where appropriate.

### Architecture

Amane uses a modular crate structure.

When contributing:

- Keep functionality within the appropriate crate.
- Avoid unnecessary coupling between components.
- Reuse existing services and shared abstractions.
- Keep panel, rendering, animation, and service responsibilities separated.
- Consider resource cleanup and lifecycle management.

### Formatting and Checks

Before submitting a contribution, run:

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

If a check cannot run because of an environment limitation or incomplete implementation, mention that clearly in your pull request.

## 5. Commit Convention

Use descriptive commit messages.

Recommended format:

```text
<type>(<scope>): <description>
```

Examples:

```text
feat(panels): add panel lifecycle management
fix(wallx): correct thumbnail loading
refactor(theme): reorganize shader configuration
docs(readme): update project documentation
test(panels): add lifecycle tests
```

Common commit types:

| Type | Purpose |
|---|---|
| `feat` | New functionality |
| `fix` | Bug fixes |
| `refactor` | Code restructuring |
| `perf` | Performance improvements |
| `docs` | Documentation changes |
| `test` | Test additions or modifications |
| `build` | Build system changes |
| `chore` | Maintenance tasks |

Keep commits focused on logically related changes.

## 6. Pull Requests

When your implementation is ready:

1. Push your feature branch to your fork.
2. Open a pull request against the upstream `dev` branch.
3. Provide a clear title and description.
4. Explain the problem your change addresses.
5. Include relevant testing information.
6. Attach screenshots or recordings for UI changes when useful.
7. Mention known limitations or incomplete work.

### Pull Request Template

```markdown
## Description

Briefly describe the changes.

## Motivation

Why is this change necessary?

## Changes

- Change one
- Change two
- Change three

## Testing

- [ ] cargo fmt --all
- [ ] cargo check --workspace
- [ ] cargo test --workspace
- [ ] Manually tested where applicable

## Screenshots

Add screenshots if applicable.

## Additional Notes

Mention limitations, compatibility concerns, or follow-up work.
```

## 7. Bug Reports

When reporting a bug, include:

- A clear description of the issue.
- Steps to reproduce it.
- Expected behaviour.
- Actual behaviour.
- Relevant terminal output or logs.
- Operating system and compositor information.
- Relevant configuration, if applicable.

Avoid including private information in logs or configuration files.

## 8. Feature Suggestions

Feature proposals should explain:

- The problem being addressed.
- The proposed functionality.
- How it fits into Amane's architecture.
- Possible implementation approaches.
- Any dependencies or compatibility concerns.

For major architectural changes, discuss the proposal before submitting a large implementation.

## 9. Code of Conduct

Be respectful and constructive.

- Respect other contributors.
- Keep technical discussions professional.
- Provide useful feedback.
- Avoid personal attacks or harassment.
- Focus discussions on improving the project.

## 10. Questions

For questions, bug reports, and technical discussions, use the project's GitHub repository.

Thank you for helping improve Amane Shell.

---

**Amane Shell**  
Built with Rust. Designed for Wayland. Made for customization.⏎ 
