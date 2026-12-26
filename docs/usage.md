# Pulse Metrics: full reference

[Back to the README](../README.md) | English | [Türkçe](usage.tr.md)

## Installing a package by hand

The [Releases](https://github.com/0furkancolak/pulse-metrics/releases) page has a `.dmg` for macOS, a `-setup.exe` for Windows, and a `.deb` and a `.tar.gz` for Linux. All of them contain the window.

- **macOS (Apple Silicon and Intel, 13 or later):** open the `.dmg`, drag `Pulse Metrics.app` to `Applications` and double-click it. `brew install --cask 0furkancolak/tap/pulse-metrics` installs the same app and also puts the command `pulse-metrics` on your `PATH`. The package is signed and approved by Apple.
- **Linux (x86_64, glibc 2.35 or later):** the packaged program needs `libxcb`, `libxcb-xkb` and `libxkbcommon-x11` (`libxcb-xkb1` and `libxkbcommon-x11-0` on Ubuntu), and the window also needs a Vulkan driver. This adds the program from the `.tar.gz` to the application menu:

  ```console
  $ install -Dm755 pulse-metrics ~/.local/bin/pulse-metrics
  $ install -Dm644 pulse-metrics.desktop ~/.local/share/applications/pulse-metrics.desktop
  $ install -Dm644 pulse-metrics.svg ~/.local/share/icons/hicolor/scalable/apps/pulse-metrics.svg
  ```

  `~/.local/bin` has to be on your `PATH` for the menu entry to appear.
- **Windows (x86_64):** install with the `-setup.exe` or with Scoop. `pulse-metrics --gui` opens the window. The package is not signed, so Windows warns when a copy that was downloaded by hand is opened for the first time.

`packaging/package.sh` creates the package below `dist/`.

## Running it

```console
$ pulse-metrics once
CPU      0.5% busy on 4 logical CPUs
Load     0.41 0.57 0.25 (1, 5, 15 minutes)
Uptime   3 min
Memory   15.3 GiB available of 15.7 GiB
Swap     none
Disks
  /  59.4 GiB available of 252.0 GiB (ext4)
Disk activity (totals since the machine started)
  /dev/vda  read 279.4 MiB, written 3.0 GiB
Network (totals since the interface came up)
  eth0  received 50.6 MiB, transmitted 1.1 MiB, errors 0
  lo  received 47.5 MiB, transmitted 47.5 MiB, errors 0
Agent    0.00 s CPU time, 2.6 MiB resident memory
```

(The output is shortened.)

`--top <N>` adds the 1 to 100 processes that use the most CPU and memory, with name and PID. `--json` prints the same values as JSON on one line. Ratios are between 0 and 1. Only for processes does 1 mean one whole core. Values that the system does not report are `null`.

```console
$ pulse-metrics once --json --top 5
```

`--watch` opens a live view in the terminal: a CPU chart, the use of memory and disks, rates and processes. `C` and `M` sort the processes, and `Q`, `Esc` or Ctrl-C closes it. `--interval <SECONDS>` changes the time between measurements (default 2) and works only together with `--watch`. If the output does not go to a terminal, the measurements are printed one after the other, and with `--json` each line is one measurement.

```console
$ pulse-metrics once --watch
$ pulse-metrics once --watch --json --interval 10 >> measurements.jsonl
```

```console
$ pulse-metrics serve
listening on http://127.0.0.1:9185/metrics, collecting every 5s

$ curl -s http://127.0.0.1:9185/metrics | grep receive_bytes
# HELP host_network_receive_bytes_total Bytes received.
# TYPE host_network_receive_bytes_total counter
host_network_receive_bytes_total{interface="eth0"} 53092912
host_network_receive_bytes_total{interface="lo"} 49807499
```

Options of `serve`:

| Option | Meaning | Default |
| --- | --- | --- |
| `--listen <IP:PORT>` | Address to listen on. With port 0 a free port is chosen and printed. | `127.0.0.1:9185` |
| `--interval <SECONDS>` | Time between two collections, 1 to 3600. | `5` |

Ctrl-C or `SIGTERM` stops the program, on Windows Ctrl-C or Ctrl-Break. The exit code is 1 for a failure, 2 for a wrong argument and 3 when `once` finds that a limit was passed.

The matching settings in Prometheus:

```yaml
scrape_configs:
  - job_name: pulse-metrics
    static_configs:
      - targets: ["127.0.0.1:9185"]
```

## Settings file

The file is optional and written by hand. It is `~/.config/pulse-metrics/settings.conf` on Linux, `~/Library/Application Support/pulse-metrics/settings.conf` on macOS and `%APPDATA%\pulse-metrics\settings.conf` on Windows. If `XDG_CONFIG_HOME` is set, that folder is used. Without the file no limit is checked.

```ini
# Limits that raise an alert when they are passed
cpu_percent = 90
memory_percent = 90
swap_percent = 50
disk_percent = 90
temperature_celsius = 85
# Alerts when the battery falls to this value while it is in use
battery_percent = 15

# System notifications: on or off (default off)
notifications = on
# Keep the history of the window on disk (default off)
keep_history = on
```

- Percentages go from 1 to 100, temperatures from 1 to 150.
- A limit that was passed is shown in words in the window and in `once --watch`. `once` writes the alert to stderr and exits with code 3.
- For the CPU limit, the window and the live view look at the average of the last minute. A single `once` knows only its own measurement of half a second.
- Notifications use `notify-send` on Linux, `osascript` on macOS and PowerShell on Windows, where the sender is shown as "Windows PowerShell". A value that moves around its limit is not announced again within 5 minutes. `serve` shows no notifications. Alerts of Prometheus can do that.
- A wrong line is reported as an error with its line number.

## Window

The window needs a current stable Rust to build (tried with 1.101). The `gui` feature is off by default because it compiles hundreds of additional packages. A program that was built without it explains in the `gui` command how to install it.

```console
$ cargo install --path . --locked --features gui
$ pulse-metrics gui
```

`pulse-metrics --gui` opens the same window.

On Ubuntu, building needs `libfontconfig-dev`, `libxkbcommon-x11-dev` and `libwayland-dev`, and running needs a Vulkan driver such as `libvulkan1` and `mesa-vulkan-drivers`.

The window shows only the computer it runs on and measures once a second. Present values are written with their units, changes over time are line charts with axes, and disks, network interfaces and processes are tables. As the window gets narrower, the panels go from six columns to four and two.

- **Common time line:** Point at a chart, and all panels show the values and processes of that moment.
- **Looking back:** You can pause the view and move through the last hour. The strip shows the whole hour, and a click goes to that place.
- **Details:** A click on a panel lets it fill the window: a large chart, the lowest, average and highest value, the processes of that moment, and a choice of device for network and disks. The panels for disks and interfaces open a table of all rows.
- **Processes:** The full list has name, PID, CPU, memory and running time. It can be searched by name or PID and sorted by every column. A narrow window hides PID and running time.
- **Arranging:** Panels can be dragged or moved with arrows, and hidden. Layout, theme and time range are kept for the next start.
- **Mini window:** CPU, memory and network in 260x120. Making the window small by hand gives the same view.
- **Export:** The visible time range is written as CSV or JSON to the `Downloads` folder, or to the home folder if there is none. Existing files are not overwritten.
- **Estimate for a full disk:** If a disk fills steadily for at least 10 minutes of measurements, the time that remains at this rate is shown with the word "Estimate". It is only the trend of the last hour.
- **Menu:** What is needed less often (saving, arranging, the mini window, the theme) is in the menu with three dots in the toolbar, and on macOS also in the menu bar.
- The panels for temperature and battery appear only if the machine reports these values.

| Key | What it does |
| --- | --- |
| `1`, `2`, `3`, `4`, also with `Cmd` or `Ctrl` | 1, 5 or 15 minutes, or 1 hour |
| Space, `Cmd+P` or `Ctrl+P` | Pauses or goes on |
| `End` | Returns to the present |
| Left, Right | Goes back and forward in time |
| `Shift` with Left or Right | Moves the time line |
| `/`, `Cmd+F` or `Ctrl+F` | Searches the processes |
| `C`, `M` | Sorts the processes by CPU or memory |
| `L`, `Cmd+L` or `Ctrl+L` | Arranges the panels |
| `N`, `Cmd+Shift+M` or `Ctrl+Shift+M` | Switches to the mini window and back |
| `S`, `Cmd+S` or `Ctrl+S` | Saves as CSV |
| `J`, `Cmd+Shift+S` or `Ctrl+Shift+S` | Saves as JSON |
| `T`, `Cmd+T` or `Ctrl+T` | Theme: system, light, dark. The first start uses that of the system |
| `Tab`, `Shift+Tab`, `Enter` | Moves between panels and buttons, chooses |
| `Esc` | Closes the menu, clears the search, returns to all panels |
| `R` | Tries again if measuring could not start |
| Up, Down, `Page Up`, `Page Down` | Scrolls |
| `Cmd+Q` or `Ctrl+Q`, `Cmd+W` or `Ctrl+W` | Closes the program |

With `keep_history = on` the last hour is kept in `~/.local/state/pulse-metrics/history.tsv` (on macOS in the `Application Support` folder, on Windows below `%LOCALAPPDATA%\pulse-metrics`) and shown at the next start. The file never exceeds 4 MiB, only its owner can read it, and it contains no process names. On Windows the file gets the access rules of its folder: the user profile is closed to others, but a folder outside of it, chosen with `XDG_STATE_HOME`, has its own rules.

## Metrics

| Name | Type | Labels |
| --- | --- | --- |
| `host_load1`, `host_load5`, `host_load15` (not on Windows) | gauge | |
| `host_uptime_seconds` | gauge | |
| `host_cpu_usage_ratio` (0 to 1) | gauge | `cpu` |
| `host_memory_total_bytes`, `host_memory_available_bytes` | gauge | |
| `host_swap_total_bytes`, `host_swap_free_bytes` | gauge | |
| `host_temperature_celsius` (if there is a sensor) | gauge | `sensor` |
| `host_battery_charge_ratio` (if there is a battery, 0 to 1) | gauge | |
| `host_filesystem_size_bytes`, `host_filesystem_available_bytes` | gauge | `device`, `fstype`, `mountpoint` |
| `host_disk_read_bytes_total`, `host_disk_written_bytes_total` | counter | `device` |
| `host_network_receive_bytes_total`, `host_network_transmit_bytes_total` | counter | `interface` |
| `host_network_receive_packets_total`, `host_network_transmit_packets_total` | counter | `interface` |
| `host_network_receive_errors_total`, `host_network_transmit_errors_total` | counter | `interface` |
| `process_cpu_seconds_total` (the program itself) | counter | |
| `process_resident_memory_bytes` (the program itself) | gauge | |
| `pulse_metrics_collections_total` | counter | |
| `pulse_metrics_collection_duration_seconds` | gauge | |
| `pulse_metrics_last_collection_timestamp_seconds` | gauge | |

## How it works

- The main thread collects the values with [`sysinfo`](https://crates.io/crates/sysinfo), turns them into text and keeps it as the latest page.
- Four other threads answer requests. They only copy the finished page, so a slow client does not delay the collection. `tests/serve.rs` checks this with four silent connections.
- A client has 5 seconds to send its request and 5 seconds to read the answer. The header of a request is limited to 8 KiB. If the client accepts it, the answer is compressed with gzip.
- CPU use is the difference between two readings, so the first measurement takes about half a second.
- The window runs the same collector in the background and keeps the results in a history of at most 3601 samples. Each sample holds at most 18 processes, and the full list exists only for the latest measurement. Over long ranges the chart draws the highest value for each point, so short spikes are not lost. Rates come from the difference of two counter readings, and times without a measurement stay empty in the chart.
- The charts join the measurements with straight lines. All axes start at zero.
- Memory pressure is read from `/proc/pressure/memory` on Linux, with `sysctl` on macOS and from the low memory notification on Windows. The battery is read from `/sys/class/power_supply` on Linux, with `pmset` on macOS and with `GetSystemPowerStatus` on Windows. No additional package is used for this. Temperatures come from `sysinfo`.
- The terminal view is drawn with [`ratatui`](https://crates.io/crates/ratatui). When its terminal is closed, it ends by itself within a second.
- The live views leave out network interfaces that never carried data. macOS has more than a dozen of them. `once` and `/metrics` show all.
- The icons of the window come from [Lucide](https://lucide.dev) and are part of the program. Their licence is in `assets/icons/LICENSE`.
- Process names appear only in `once --top`, `once --watch` and the window, never on the `/metrics` page. Process arguments are shown nowhere, because they may contain secrets.
- If a mount point appears twice, only the uppermost one is written, because Prometheus rejects a repeated series.

## What the program itself uses

A release build was measured on Linux x86_64, on a virtual machine with 4 cores (Intel Xeon 2.60 GHz), 3 file systems and 4 network interfaces, for 56 seconds and with about one request per second. The CPU time was read from `/proc/<pid>/task/*/schedstat` and the memory from `/proc/<pid>/status`.

| Interval | CPU time | Share of one core | Memory (RSS) |
| --- | --- | --- | --- |
| 5 seconds (default) | 0.017 s | 0.03% | 3.3 MiB |
| 1 second | 0.057 s | 0.10% | 3.3 MiB |

One collection took less than 1 ms. In a program that was built with the `gui` feature, `serve` used the same CPU time but 7.9 MiB of memory. The values depend on the machine and on the number of disks and interfaces. The `process_*` metrics show the present ones.

The earlier design of the window was measured on the same machine at 1280x880, for 56 seconds in each state:

| View | Share of one core | Memory (RSS) |
| --- | --- | --- |
| Panels, 1 minute range | 5.4% | 171 MiB |
| Panels, a full hour loaded from disk | 7.4% | 168 MiB |
| Mini window | 1.2% | 158 MiB |

The machine had no graphics card, so the CPU also did the drawing (Mesa llvmpipe). A real graphics card gives other values. The new design was measured on an Apple M4 with macOS 27.3 for 2 minutes, with a development build and about 830 running processes: in the 1 minute range it used 6.6% of one core, and its memory was 104 MiB at the start and 48 MiB at the end. While the mouse moves over the window it is drawn again and uses more CPU. A window that is open for an hour also holds process names with its samples, and the memory of that state was not measured.

## Limits

- On Windows the tests run on a Windows Server 2022 machine of GitHub. The window was opened there without a graphics card and a picture of it was checked, but it was not used by hand. Notifications, the battery and the low memory alert are untried on a real Windows computer.
- Windows has no load average, because it does not measure one. Memory pressure has only two levels, "normal" and "warning". The path of the volume (`C:\`) stands for the name of the device. Without administrator rights, some processes of other users and of the system show 0. Most computers report temperatures only to administrators.
- On Windows a window that was started from a terminal closes together with that terminal.
- On macOS it was tried only on an Apple M4 with macOS 27.3: `once`, `once --watch`, `serve`, the window, and the calls to `pmset` and `sysctl`. The values were compared with those of `sysctl`, `memory_pressure`, `df`, `netstat`, `ioreg` and `ps`. The Intel half of the Mac package was only started with Rosetta, never used on a real Intel Mac. Older versions of macOS, running on battery and notifications with `osascript` are untried.
- On macOS `sysinfo` gives the counters of the whole physical disk for each volume. Disk activity is therefore written only for the startup volume and removable disks, and a second internal disk is not visible.
- On macOS the window was tried on normal and Retina displays, in light and dark. Keyboard, menu bar and buttons were tried there, dragging with the mouse and pointing at a chart were not. On Linux only the earlier design was tried, on X11 (Xvfb) with a Vulkan driver that draws in software. The new design, Wayland and a real graphics card are untried there.
- On Linux a display that cannot be reached (`DISPLAY` or `WAYLAND_DISPLAY`) is now reported with a clear error. This change and its tests were written on a Mac and have not been run on Linux yet.
- The error screen for a measurement that cannot start was seen only with a temporary build that failed on purpose.
- The panels for temperature, battery and swap were seen on Linux only with system files made by hand, because the virtual machine has no sensor, battery or swap space. Notifications were tried with a stand-in for `notify-send` that records the call, and not on a real desktop.
- The window measures only while it is open. Moments that were restored from disk have no process list. Memory pressure, the state of the battery and single sensors are not shown when you look back.
- The mini window is not forced above other windows and does not move to a corner of the screen by itself. On desktops that place windows themselves its size may not change.
- The field for searching processes does not support moving the cursor, selecting text or input methods (IME).
- Processes cannot be ended. The window only shows them.
- On macOS, volumes in the same APFS container share their free space, so `/` and `/System/Volumes/Data` always show the same values. Adding them up would be misleading. As in Finder, the free space includes purgeable files and is therefore larger than in `df`: 47.9 GiB against 42.9 GiB in a trial.
- On macOS the available memory corresponds to the ratio that the kernel prints with `memory_pressure`, and compressed memory counts as used. The "unused" value in `top` counts only empty pages and is much smaller.
- On macOS the values of processes of other users, such as `root`, cannot be read. Their CPU and memory show 0 and their running time `-` (`null` in JSON).
- macOS reports meaningless values such as -22 °C for some temperature sensors. The program writes them as they are.
- On macOS the cores are listed by number, and performance and efficiency cores are not told apart.
- If `once --watch` is ended with `SIGTERM`, the terminal stays in raw mode, and the command `reset` repairs it. `Q`, `Esc` and Ctrl-C restore the terminal.
- On Linux a bind mount of the same disk is listed as a file system of its own, so a sum over all file systems counts that disk more than once. For a total, take one value per `device` label: `sum(max by (instance, device) (host_filesystem_size_bytes))`.
- On Linux file systems such as `tmpfs`, `squashfs`, NFS and CIFS are not listed. If a listed file system does not answer, the collection waits and the old page is still served. `pulse_metrics_last_collection_timestamp_seconds` reveals this.
- On Linux a single mount point whose name is not valid UTF-8 makes all file systems disappear, because `sysinfo` returns an empty list when it cannot read the mounts. If no file system is found, the program writes one warning to stderr, leaves the disk metrics out and continues with the others. They return when that mount point is removed.
- Inside a container, memory and CPU describe the machine and not the limits of the container.
- There are no GPU metrics. For the CPU there is the ratio of the last interval instead of a cumulative counter, so short spikes between two requests can be missed.
- There is no authentication and no TLS. If `--listen` names an address that is not local, the program warns but runs.
- Four clients are answered at the same time, and the others wait. Each client that connects without sending a request occupies a thread for about 5 seconds, so more silent clients delay the other scrapes further: with 20 of them one scrape waited for 28 seconds. That can exceed the 10 seconds that Prometheus allows by default. The collection is not affected.
- Each connection gets one answer (`Connection: close`), and there is no OpenMetrics format.
- `serve` keeps no history and offers only the latest values.
- Without a chosen interface, the network rate in the window is the sum of all interfaces except the loopback (`lo`). With a VPN, a bridge or a container network the same data can count more than once. Choosing one interface avoids this.
- Devices that report no disk counters, such as overlay, are missing from disk activity.
- `--listen` accepts only IP addresses. Names such as `localhost` are not resolved.

## Development

```console
$ cargo fmt --check
$ cargo clippy --locked --all-targets -- -D warnings
$ cargo test --locked
```

For the window, `--features gui` is added to the last two commands.

If the logo changes, `node packaging/make-icon.js` creates the PNG files and the macOS icon again (it needs Playwright). The steps for a release are in [YAYIN.md](YAYIN.md) (Turkish), the changes in [CHANGELOG.md](../CHANGELOG.md), and how to report a security problem in [SECURITY.md](../SECURITY.md).
