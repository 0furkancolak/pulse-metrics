<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Pulse Metrics logo">

<h1>Pulse Metrics</h1>

Shows CPU, memory, disk and network use in a window, in the terminal or through Prometheus.

[Website](https://pulse-metrics.nafru.com/en/) | [Download](https://github.com/0furkancolak/pulse-metrics/releases/latest) | [Sponsor](https://github.com/sponsors/nafrucom)

English | [Türkçe](README.tr.md) | [Deutsch](README.de.md)

[![Release](https://img.shields.io/github/v/release/0furkancolak/pulse-metrics)](https://github.com/0furkancolak/pulse-metrics/releases/latest)
[![CI](https://github.com/0furkancolak/pulse-metrics/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/pulse-metrics/actions/workflows/ci.yml)
[![Licence: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="The Pulse Metrics window: line charts for CPU, memory, network and disk activity over the last 15 minutes, and tables for processes, cores, disks and network interfaces. All values are invented.">
</picture>

## The problem it solves

The fan gets loud, and by the time you open an activity screen it is over. The numbers look normal, and the process behind it is gone from the list. On a server, the same question needs a monitoring setup of its own.

While its window is open, Pulse Metrics keeps the last hour. You go back to that moment and see the CPU, the memory and the processes that were running. The same program prints the values in the terminal or offers them to Prometheus.

## Features

- **An hour of history.** Charts cover 1, 5 or 15 minutes or the whole hour. Over long ranges each point shows the highest value, so short spikes stay visible.
- **One moment, all charts.** Point at one chart, and all panels and the process list show that moment.
- **Processes.** Search by name or PID and sort by CPU, memory or running time.
- **Limits that you set.** A limit that is passed appears on screen, as a system notification if you want one, and as exit code 3 in scripts.
- **Ready for Prometheus.** `serve` offers the values on a local `/metrics` address.
- **Output for scripts.** `once` prints a summary or JSON, and the window saves the visible time as CSV or JSON.
- **Your own layout.** Panels can be moved and hidden, and a mini window shows only CPU, memory and network.
- **Private by default.** `/metrics` never contains process names, and process arguments are shown nowhere.

## Install

**macOS** (13 or later, Apple Silicon and Intel), with [Homebrew](https://brew.sh). The command for the terminal comes with the app:

```sh
brew install --cask 0furkancolak/tap/pulse-metrics
```

**Windows** (x86_64), with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install pulse-metrics
```

**Installers** are on the [page of the latest release](https://github.com/0furkancolak/pulse-metrics/releases/latest): `.dmg` for macOS, `setup.exe` for Windows and `.deb` for Debian and Ubuntu (x86_64). A `.tar.gz` for other Linux distributions and `SHA256SUMS` are there as well. The Mac package is signed and approved by Apple. The Windows files are not signed, so Windows warns when you open a copy that you downloaded yourself.

**From source**. Rust 1.95 is enough for the terminal, and the window was tried with 1.101:

```sh
git clone https://github.com/0furkancolak/pulse-metrics
cd pulse-metrics
cargo install --path . --locked                  # terminal only
cargo install --path . --locked --features gui   # with the window
```

On Ubuntu, building the window needs `libfontconfig-dev`, `libxkbcommon-x11-dev` and `libwayland-dev`.

## Quick start

```sh
pulse-metrics gui                          # open the window
pulse-metrics once --top 5                 # a summary and the 5 busiest processes
pulse-metrics once --watch --interval 5    # a live view in the terminal, Q closes it
pulse-metrics once --json                  # the same values for a script
pulse-metrics serve                        # http://127.0.0.1:9185/metrics, collected every 5 s
```

The most useful keys of the window:

| Key | What it does |
| --- | --- |
| `1`, `2`, `3`, `4` | Show 1, 5 or 15 minutes, or 1 hour |
| `Space`, `End` | Pause or go on, return to the present |
| Left, Right | Go back and forward in time |
| `/` | Search the processes |
| `S`, `J` | Save the visible time as CSV or JSON |
| `N` | Switch to the mini window and back |

Limits, notifications and saved history are set in an optional file. The [reference](docs/usage.md#settings-file) names its place on each system:

```ini
cpu_percent = 90
disk_percent = 90
notifications = on
keep_history = on
```

## Limits

- `/metrics` has no authentication and no TLS. It listens on `127.0.0.1` unless you choose another address with `--listen`.
- There are no GPU metrics, and processes cannot be ended from the window.
- The window measures only while it is open. Its history is lost at the end unless you set `keep_history = on`.
- On Windows the tests run on a Windows Server 2022 machine of GitHub, and a picture of the window was checked there. Nobody has used it there by hand. Notifications, batteries and the low memory state are untried on a real Windows computer.
- On Linux only the earlier design of the window was tried. The present one, Wayland and a real graphics card are untried there.
- On macOS it was tried on an Apple M4 with macOS 27.3. The Intel half of the Mac package was only started with Rosetta, never used on a real Intel Mac. Notifications and dragging panels with the mouse are untried.
- Inside a container the values describe the machine and not the limits of the container.

The [full list](docs/usage.md#limits) is in the reference.

## Documentation

- [Full reference](docs/usage.md): every option and key, how it works, how it was checked, all limits
- [Changelog](CHANGELOG.md)
- `pulse-metrics --help` shows the options in the terminal

## Contributing

Bug reports and ideas are welcome as an [issue](https://github.com/0furkancolak/pulse-metrics/issues). Before a pull request, please run `cargo test --locked`. The tests of the window also need `--features gui`. Please report security problems privately, as described in [SECURITY.md](SECURITY.md). For everything else there is the [Nafru contact page](https://nafru.com/en/contact).

## Support

If Pulse Metrics saves you time, you can support its development through [GitHub Sponsors](https://github.com/sponsors/nafrucom). Every feature stays free either way.

## Licence

[Apache-2.0](LICENSE). The licences of third party software are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Made by [Nafru](https://nafru.com/en).
