<p align="center"><img src="assets/logo/logo.svg" width="160" alt="Pulse Metrics logo: a pulse line inside a mostly lit dial"></p>

# pulse-metrics

[Türkçe](README.md)

A small Rust program that measures CPU, memory, disks and network. It shows them in three ways:

- `once` prints the current state as a readable summary or as JSON, or keeps a live view open in the terminal.
- `serve` collects at a fixed interval and offers the values to Prometheus on a local `/metrics` address.
- `gui` opens a window with the last hour as line charts and tables. It is optional and needs the `gui` build feature.

![The window in its light theme: line charts with axes for CPU, memory, network and disks, tables for cores, disks, network interfaces and processes](docs/ekran.png)

<details>
<summary>Dark theme</summary>

![The same window in its dark theme](docs/ekran-koyu.png)

</details>

The pictures show the real window on macOS 27.3. Every value, disk and process name in them is invented: a temporary build, which is not in the repository, supplied them in place of measurements.

## Installation

**macOS**, with [Homebrew](https://brew.sh). The package runs on Apple Silicon and Intel:

```sh
brew install --cask 0furkancolak/tap/pulse-metrics
```

The package for **Linux** is on the Releases page.

**Windows**, with [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install pulse-metrics
```

Installers are on [the page of the latest release](https://github.com/0furkancolak/pulse-metrics/releases/latest): `.dmg` for Mac, `-setup.exe` for Windows, `.deb` for Debian and Ubuntu. The Windows file is not signed, so Windows warns when it is opened.

The packages can also be downloaded by hand from the [Releases](https://github.com/0furkancolak/pulse-metrics/releases) page. All of them contain the window.

- **macOS (Apple Silicon and Intel, 13 or later):** move `Pulse Metrics.app` to `Applications` and double-click it. For the command line, copy the `pulse-metrics` file from the same package to a folder on your `PATH`. The package is signed and approved by Apple.
- **Linux (x86_64, glibc 2.35 or later):** the program needs `libxcb`, `libxcb-xkb` and `libxkbcommon-x11` (`libxcb-xkb1` and `libxkbcommon-x11-0` on Ubuntu), and the window needs a Vulkan driver. To add it to the application menu, with `~/.local/bin` on your `PATH`:

  ```console
  $ install -Dm755 pulse-metrics ~/.local/bin/pulse-metrics
  $ install -Dm644 pulse-metrics.desktop ~/.local/share/applications/pulse-metrics.desktop
  $ install -Dm644 pulse-metrics.svg ~/.local/share/icons/hicolor/scalable/apps/pulse-metrics.svg
  ```

- **Windows (x86_64):** copy `pulse-metrics.exe` from the `.zip` to a folder on your `PATH`. `pulse-metrics --gui` opens the window. The package is not signed, so Windows warns when a copy downloaded by hand is opened.
- **From source:** Rust 1.95 or later is enough without the window. The window was tried with Rust 1.101, and on Ubuntu its build needs `libfontconfig-dev`, `libxkbcommon-x11-dev` and `libwayland-dev`.

  ```console
  $ cargo install --path . --locked                  # without the window
  $ cargo install --path . --locked --features gui   # with the window
  ```

## Examples

```console
$ pulse-metrics once --top 5                 # a summary and the busiest processes
$ pulse-metrics once --json                  # the same values for a script
$ pulse-metrics once --watch --interval 5    # a live view in the terminal, Q closes it
$ pulse-metrics serve                        # http://127.0.0.1:9185/metrics, collected every 5 s
$ pulse-metrics serve --listen 127.0.0.1:9200 --interval 15
$ pulse-metrics gui                          # the window, --gui does the same
```

The exit status is 1 for a failure, 2 for a wrong argument and 3 when `once` finds a limit exceeded. Limits, notifications and saved history are set in an optional file, `~/.config/pulse-metrics/settings.conf` on Linux, `~/Library/Application Support/pulse-metrics/settings.conf` on macOS and `%APPDATA%\pulse-metrics\settings.conf` on Windows:

```ini
cpu_percent = 90
memory_percent = 90
swap_percent = 50
disk_percent = 90
temperature_celsius = 85
battery_percent = 15
notifications = on
keep_history = on
```

The [Turkish README](README.md) lists every metric, every key of the window and the measured cost of running the program.

## Limits

- On Windows the tests run on a Windows Server 2022 machine of GitHub. The window was opened there without a graphics card and a picture of it was checked, but nobody has used it by hand. Notifications, batteries and the low memory state were not tried on a real Windows computer.
- Windows has no load average, and its memory pressure is only "normal" or "warning". Devices are named by the path of the volume (`C:\`). Without administrator rights, some processes of the system and of other users show 0, and most computers report temperatures only to administrators.
- On Windows a window that was started from a terminal closes together with that terminal.
- On Windows the saved history gets the access rules of its folder. Your profile is closed to other users, but a folder outside of it, chosen with `XDG_STATE_HOME`, may not be.
- On macOS it was tried only on macOS 27.3 with an Apple M4: `once`, `once --watch`, `serve` and the window, with values compared to the tools of the system. The Intel version was tried with Rosetta and not on a real Intel Mac. Older versions of macOS, notifications and dragging panels with the mouse are untried.
- On Linux, only the earlier design of the window was tried, on X11 with a software Vulkan driver. The new design, Wayland, a real graphics card and the new error message for an unreachable display were not run there.
- On Linux, temperature, battery and swap were only seen with made-up system files, and notifications only with a stand-in for `notify-send`.
- `/metrics` has no authentication and no TLS. It listens on `127.0.0.1` unless told otherwise.
- Process names never appear in `/metrics`, and process arguments are not shown anywhere.
- Inside a container the values describe the machine and not the limits of the container.
- On macOS, volumes of one APFS container show the same free space, which counts purgeable files like Finder does and is therefore larger than in `df`. Processes of other users, such as `root`, show 0 for CPU and memory and no running time.
- There are no GPU metrics, and processes cannot be ended from the window.

## License

[Apache-2.0](LICENSE). The licences of the packages and icons it uses are in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Please report security problems as described in [SECURITY.md](SECURITY.md).
