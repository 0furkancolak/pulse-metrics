<div align="center">

<img src="assets/logo/logo.svg" width="112" alt="Pulse Metrics Logo">

<h1>Pulse Metrics</h1>

Zeigt CPU, Speicher, Datenträger und Netzwerk im Fenster, im Terminal oder über Prometheus.

[Website](https://pulse-metrics.nafru.com/en/) | [Download](https://github.com/0furkancolak/pulse-metrics/releases/latest) | [Unterstützen](https://github.com/sponsors/nafrucom)

[English](README.md) | [Türkçe](README.tr.md) | Deutsch

[![Version](https://img.shields.io/github/v/release/0furkancolak/pulse-metrics)](https://github.com/0furkancolak/pulse-metrics/releases/latest)
[![CI](https://github.com/0furkancolak/pulse-metrics/actions/workflows/ci.yml/badge.svg)](https://github.com/0furkancolak/pulse-metrics/actions/workflows/ci.yml)
[![Lizenz: Apache-2.0](https://img.shields.io/badge/licence-Apache--2.0-blue)](LICENSE)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/ekran-koyu.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/ekran.png">
  <img src="docs/ekran.png" alt="Das Fenster von Pulse Metrics: Liniendiagramme für CPU, Speicher, Netzwerk und Datenträger der letzten 15 Minuten, dazu Tabellen für Prozesse, Kerne, Datenträger und Netzwerkschnittstellen. Alle Werte sind erfunden.">
</picture>

## Wobei es hilft

Der Lüfter wird laut, und bis Sie die Aktivitätsanzeige geöffnet haben, ist alles vorbei. Die Werte sehen normal aus, und der verantwortliche Prozess steht nicht mehr in der Liste. Auf einem Server braucht dieselbe Frage ein eigenes Monitoring.

Solange das Fenster offen ist, behält Pulse Metrics die letzte Stunde. Sie gehen zu diesem Moment zurück und sehen CPU, Speicher und die Prozesse, die gerade liefen. Dasselbe Programm gibt die Werte im Terminal aus oder stellt sie für Prometheus bereit.

## Funktionen

- **Eine Stunde Verlauf.** Die Diagramme zeigen 1, 5 oder 15 Minuten oder die ganze Stunde. Bei langen Zeiträumen steht jeder Punkt für den höchsten Wert, kurze Spitzen bleiben also sichtbar.
- **Ein Moment, alle Diagramme.** Zeigen Sie auf ein Diagramm, und alle Bereiche samt Prozessliste springen zu diesem Moment.
- **Prozesse.** Suche nach Name oder PID, Sortierung nach CPU, Speicher oder Laufzeit.
- **Eigene Grenzwerte.** Eine Überschreitung erscheint auf dem Bildschirm, auf Wunsch als Systembenachrichtigung und in Skripten als Exit-Code 3.
- **Bereit für Prometheus.** `serve` stellt die Werte unter einer lokalen `/metrics`-Adresse bereit.
- **Ausgabe für Skripte.** `once` liefert eine Übersicht oder JSON, das Fenster speichert den sichtbaren Zeitraum als CSV oder JSON.
- **Eigene Anordnung.** Bereiche lassen sich verschieben und ausblenden. Ein Minifenster zeigt nur CPU, Speicher und Netzwerk.
- **Prozessnamen bleiben intern.** `/metrics` enthält keine Prozessnamen, und Prozessargumente werden nirgends gezeigt.

## Installation

**macOS** (ab Version 13, Apple Silicon und Intel) mit [Homebrew](https://brew.sh). Der Befehl für das Terminal wird mit der App installiert:

```sh
brew install --cask 0furkancolak/tap/pulse-metrics
```

**Windows** (x86_64) mit [Scoop](https://scoop.sh):

```powershell
scoop bucket add 0furkancolak https://github.com/0furkancolak/scoop-bucket
scoop install pulse-metrics
```

**Installationsdateien** finden Sie auf der [Seite der neuesten Version](https://github.com/0furkancolak/pulse-metrics/releases/latest): `.dmg` für macOS, `setup.exe` für Windows und `.deb` für Debian und Ubuntu (x86_64). Dort liegen auch ein `.tar.gz` für andere Linux-Distributionen und `SHA256SUMS`. Das Mac-Paket ist signiert und von Apple freigegeben. Die Windows-Dateien sind nicht signiert, deshalb warnt Windows beim Öffnen einer selbst heruntergeladenen Kopie.

**Aus dem Quellcode**. Für das Terminal genügt Rust 1.95, das Fenster wurde mit 1.101 getestet:

```sh
git clone https://github.com/0furkancolak/pulse-metrics
cd pulse-metrics
cargo install --path . --locked                  # nur Terminal
cargo install --path . --locked --features gui   # mit Fenster
```

Unter Ubuntu braucht das Fenster zum Kompilieren `libfontconfig-dev`, `libxkbcommon-x11-dev` und `libwayland-dev`.

## Schnellstart

```sh
pulse-metrics gui                          # Fenster öffnen
pulse-metrics once --top 5                 # Übersicht und die 5 aktivsten Prozesse
pulse-metrics once --watch --interval 5    # Live-Ansicht im Terminal, Q beendet sie
pulse-metrics once --json                  # dieselben Werte für ein Skript
pulse-metrics serve                        # http://127.0.0.1:9185/metrics, alle 5 s gemessen
```

Die nützlichsten Tasten im Fenster:

| Taste | Wirkung |
| --- | --- |
| `1`, `2`, `3`, `4` | 1, 5 oder 15 Minuten oder 1 Stunde zeigen |
| `Leertaste`, `End` | Anhalten oder fortsetzen, zurück zur Gegenwart |
| Links, Rechts | In der Zeit zurück und vor |
| `/` | Prozesse durchsuchen |
| `S`, `J` | Sichtbaren Zeitraum als CSV oder JSON speichern |
| `N` | Zum Minifenster und zurück |

Grenzwerte, Benachrichtigungen und gespeicherter Verlauf stehen in einer optionalen Datei. Wo sie auf jedem System liegt, steht in der [Referenz](docs/usage.md#settings-file):

```ini
cpu_percent = 90
disk_percent = 90
notifications = on
keep_history = on
```

## Grenzen

- `/metrics` hat weder Anmeldung noch TLS. Ohne eine andere Adresse mit `--listen` ist es nur unter `127.0.0.1` erreichbar.
- Es gibt keine GPU-Werte, und Prozesse lassen sich aus dem Fenster nicht beenden.
- Das Fenster misst nur, solange es offen ist. Ohne `keep_history = on` geht der Verlauf beim Schließen verloren.
- Unter Windows laufen die Tests auf einem Windows Server 2022 von GitHub, dort wurde auch ein Bild des Fensters geprüft. Von Hand hat es dort noch niemand benutzt. Benachrichtigungen, Akku und der Zustand bei wenig Speicher sind auf einem echten Windows-Rechner ungetestet.
- Unter Linux wurde nur die frühere Gestaltung des Fensters getestet. Die heutige, Wayland und eine echte Grafikkarte sind dort ungetestet.
- Unter macOS wurde es auf einem Apple M4 mit macOS 27.3 getestet. Der Intel-Teil des Mac-Pakets wurde nur mit Rosetta gestartet, nie auf einem echten Intel-Mac benutzt. Benachrichtigungen und das Verschieben von Bereichen mit der Maus sind ungetestet.
- In einem Container beschreiben die Werte den Rechner und nicht die Grenzen des Containers.

Die [vollständige Liste](docs/usage.md#limits) steht in der englischen Referenz.

## Dokumentation

- [Vollständige Referenz](docs/usage.md) (auf Englisch): alle Optionen und Tasten, Funktionsweise, Tests und sämtliche Grenzen
- [Änderungen](CHANGELOG.md)
- `pulse-metrics --help` zeigt die Optionen im Terminal (auf Englisch)

## Mitwirken

Fehler und Ideen können Sie als [Issue](https://github.com/0furkancolak/pulse-metrics/issues) melden. Vor einem Pull Request führt `cargo test --locked` die Tests aus. Die Tests des Fensters brauchen zusätzlich `--features gui`. Sicherheitsprobleme melden Sie bitte vertraulich, wie in [SECURITY.md](SECURITY.md) beschrieben. Für alles andere gibt es die [Kontaktseite von Nafru](https://nafru.com/de/kontakt).

## Unterstützung

Wenn Pulse Metrics Ihnen Zeit spart, können Sie die Entwicklung über [GitHub Sponsors](https://github.com/sponsors/nafrucom) unterstützen. Alle Funktionen bleiben in jedem Fall kostenlos.

## Lizenz

[Apache-2.0](LICENSE). Die Lizenzen der Software von Dritten stehen in [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt). Entwickelt von [Nafru](https://nafru.com/de).
