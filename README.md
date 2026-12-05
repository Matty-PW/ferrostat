<div align="center">

# ferrostat

**A btop-style terminal system monitor, written in Rust.**

[![Built With Ratatui](https://img.shields.io/badge/Built_With_Ratatui-000?logo=ratatui&logoColor=fff)](https://ratatui.rs/)
![Rust](https://img.shields.io/badge/Rust-000?logo=rust&logoColor=fff)

<img src="assets/screenshot.png" alt="Screenshot">


</div>


## Features

- **Live CPU and memory gauges**, updated every second
- **CPU history graph** that scrolls with the newest data on the right
- **Per core cpu stats** that show the load on each core
- **Network graph** shows uploads and downloads
- **Process table** showing PID, name, CPU usage and memory
- **Disk panel** showing available and total storage space
- **Sortable** by CPU, memory, PID or name
- **Sticky selection**: the highlight follows a process as the list re-sorts
- **Kill processes** through the processes table
- **Filter processes by name**
- **Cross-platform**: Linux, macOS and Windows, via [sysinfo](https://crates.io/crates/sysinfo)

## Installation

You'll need a recent [Rust toolchain](https://rustup.rs/).

Install straight from GitHub:

```sh
cargo install --git https://github.com/Matty-PW/ferrostat
```

Or clone and run it locally:

```sh
git clone https://github.com/Matty-PW/ferrostat
cd ferrostat
cargo run --release
```

## Controls

| Key             | Action                       |
| --------------- | ---------------------------- |
| `↑` / `k`       | Select previous process      |
| `↓` / `j`       | Select next process          |
| `s`             | Cycle sort column            |
| `q` / `Esc`     | Quit                         |
| `?`             | Help                         |

## Notes

- Process CPU usage is measured **per core**. A process fully using 4 cores shows 400%.
- CPU figures need two samples to calculate, so there's a short delay on startup before the first reading.

## Planned

- [x] CPU and memory gauges
- [x] CPU history graph
- [x] Process table with sorting and selection
- [x] Per-core CPU view
- [x] Network panels
- [x] Help menu
- [x] Kill the selected process
- [x] Filter processes by name
- [x] Disk panels
- [ ] Themes and a config file

## Built with

- [ratatui](https://ratatui.rs/): terminal UI framework
- [crossterm](https://github.com/crossterm-rs/crossterm): terminal backend and input
- [sysinfo](https://crates.io/crates/sysinfo): system and process information
