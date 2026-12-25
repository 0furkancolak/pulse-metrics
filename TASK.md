# pulse-metrics

CPU, RAM ve disk ölçümü toplar.

## Requirements

- Collect CPU, memory, disk usage and network counters at an interval, with `sysinfo` or a similar crate.
- Expose them on a local `/metrics` endpoint in Prometheus text format, with correct names, units, types and label escaping.
- Also a one-shot mode that prints a readable summary.
- A slow scraper must not delay collection. Report the agent's own CPU and memory use, measured, in the README.
- Also collect disk read and write byte counters, load average and uptime, in both `/metrics` and the one-shot mode.
- `once --top N` lists the processes using the most CPU and memory by name and PID only. Process arguments can hold secrets and are never shown. Processes never appear in `/metrics`.
- `once --json` prints the same measurements as JSON.
- Temperatures, battery state and memory pressure where the system reports them. `/metrics` supports gzip.
- A settings file holds optional limits. An exceeded one is visible in the window and gives `once` its own exit status. System notifications are optional.
- `once --watch` is a live view in the terminal.
- `gui` opens a GPUI window, behind the `gui` Cargo feature that is off by default. A build without it explains how to get it.
  - Live line charts for CPU (total and per core), memory, disk and network rates, with correct axis values and units.
  - A choice of 1, 5, 15 or 60 minutes, with a bounded history in memory. Bars for disk space. The top processes.
  - It looks like a modern desktop application: an instrument panel of its own, not a grid of equal cards. Tiles of different sizes, ring gauges, a heat map for cores and very large current values, on dark graphite with a single bright accent. Tooltips and designed loading, empty and error states. An active alert changes the tone of the whole panel.
  - One time cursor for all charts: pointing at a moment shows its values and processes everywhere. The view can be paused and moved back.
  - Clicking a tile opens it over the whole window. Tiles can be hidden and reordered, which is remembered. A mini window of about 260x120 fits into a corner of the desktop.
  - Every process by name, PID, CPU, memory and running time, with search and sorting. A choice of network interface and drive.
  - Optional history on disk with a size limit, shown at the next start and without process names. Export of the visible time as CSV and JSON.
  - An estimate of when a disk will be full, always named as an estimate.
  - Light and dark theme, keyboard use, small windows. Measuring never blocks the interface. Closing the window or Cmd+Q ends the program.
  - State logic is tested without a window. The README shows a real screenshot and the measured CPU and memory use of the open window.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
