# Chelete

A fast, keyboard-driven personal finance tracker for Linux. Manage accounts, track spending and subscriptions, and project your balance without touching the mouse. Pick from a range of theme styles, from Minimal / Swiss to Neubrutalism, in any font you like.

![Overview](images/overview-20261228.png)

## Features

- Track accounts, transactions, categories and subscriptions
- Overview dashboard with balance, income, expenses and breakdowns
- Balance projections over months or years
- Import transactions from CSV or JSON, export your data
- Theme styles and font choice, switched live in Settings
- Keyboard-first navigation with Ctrl+ shortcuts
- Command palette (Ctrl+K)

## Theme Styles

Choose a style in Settings: System (light or dark with your desktop), Soft Neubrutalism, Neubrutalism, Editorial, Minimal / Swiss, Glassmorphism, Hand Drawn, Terminal or Linear Dark. Each brings its own colours, type, borders and shadows.

The fonts each style needs ship with the app. You can also pick any installed font, or drop `.ttf` / `.otf` files into `~/.local/share/com.chelete.app/fonts/`.

| Neubrutalism | Glassmorphism | Terminal |
|:------------:|:-------------:|:--------:|
| ![Neubrutalism](images/style-neubrutalism-20261228.png) | ![Glassmorphism](images/style-glass-20261228.png) | ![Terminal](images/style-terminal-20261228.png) |

## Screenshots

| Overview | Transactions | Accounts |
|:--------:|:------------:|:--------:|
| ![Overview](images/overview-20261228.png) | ![Transactions](images/transactions-20261228.png) | ![Accounts](images/accounts-20261228.png) |

| Categories | Subscriptions | Projections |
|:----------:|:-------------:|:-----------:|
| ![Categories](images/categories-20261228.png) | ![Subscriptions](images/subscriptions-20261228.png) | ![Projections](images/projections-20261228.png) |

| Settings | Overview (Collapsed) |
|:--------:|:--------------------:|
| ![Settings](images/settings-20261228.png) | ![Overview Collapsed](images/overview-collapsed-20261228.png) |

## Tech Stack

- [Rust](https://www.rust-lang.org/) — the whole app, UI included
- [GPUI](https://www.gpui.rs/) through [gpui-kit](https://gpui-kit.com/) — GPU-rendered native UI, controls and theming
- [SQLite](https://www.sqlite.org/) (rusqlite) — local database
- [Lucide](https://lucide.dev/) — icons, from the gpui-kit asset bundle
- Bundled fonts under the SIL Open Font License: Barlow, Fira Sans, IBM Plex Mono, IBM Plex Serif, Kalam, Poppins, Space Mono

## Requirements

Build dependencies on Linux: a Rust toolchain, `clang`, `cmake`, `pkg-config`, and the development packages for Wayland, xkbcommon, fontconfig and Vulkan.

On Arch:

```bash
sudo pacman -S --needed rust clang cmake pkgconf wayland libxkbcommon libxkbcommon-x11 fontconfig vulkan-icd-loader
```

## Development

```bash
make dev       # cargo run
make test      # cargo test (library and headless UI tests)
```

The UI tests run the real screens headlessly with simulated keystrokes, so they need no display.

## Build

```bash
make build     # cargo build --release
```

## Backups

`make install-local` also installs a systemd user timer that dumps the database to `~/Documents/chelete/backup.json` every hour (needs `sqlite3` and `jq`). Check it with `systemctl --user list-timers chelete-backup`.

## Usage

```bash
make test              # Run all tests
make seed              # Seed database with sample data
make release-patch     # Bump 0.1.0 -> 0.1.1 + git tag
make release-minor     # Bump 0.1.0 -> 0.2.0 + git tag
make release-major     # Bump 0.1.0 -> 1.0.0 + git tag
git push origin main --tags  # Triggers GitHub Actions release
```

Data lives in `~/.local/share/com.chelete.app/` (the same place earlier versions used, so existing data carries over).

### Keyboard

| Keys | Action |
|:-----|:-------|
| `Ctrl+O` `T` `A` `C` `U` `P` `S` | Overview, Transactions, Accounts, Categories, Subscriptions, Projections, Settings |
| `Ctrl+K` | Command palette |
| `Ctrl+B` | Collapse the sidebar |
| `Ctrl+=` `Ctrl+-` `Ctrl+0` | Larger text, smaller text, reset (also in Settings) |
| `Esc` / `Enter` | Close a dialog / submit a form |
| `Ctrl+Q` | Quit |

## License

[MIT](LICENSE)
