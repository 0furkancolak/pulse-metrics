# Changelog

All notable changes are listed here. Versions follow [Semantic Versioning](https://semver.org).

## 0.3.0

- The window tells when a new version is out, and installs it when you click. The daily look can be turned off in the menu

## 0.2.0

- The licence is Apache-2.0 instead of MIT
- A disk image (`.dmg`) for Mac, setup program for Windows and a `.deb` package for Debian and Ubuntu
- The macOS package also runs on Macs with an Intel processor.
- A package for Windows (x86_64), with the window.
- Installation with Homebrew and Scoop.
- `--gui` opens the window like `gui` does.

## 0.1.0

- `once` prints CPU, memory, disk, network, temperature and battery values as text or JSON, with the busiest processes on request.
- `once --watch` shows a live view in the terminal.
- `serve` offers the values to Prometheus at `/metrics`.
- `gui` opens a window with an hour of history in line charts and tables, process search, and CSV and JSON export.
- A settings file sets limits, turns on notifications and keeps the history between two starts.
- Packages for macOS (Apple Silicon) and Linux (x86_64).
