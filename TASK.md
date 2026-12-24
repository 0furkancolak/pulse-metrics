# pulse-metrics

CPU, RAM ve disk ölçümü toplar.

## Requirements

- Collect CPU, memory, disk usage and network counters at an interval, with `sysinfo` or a similar crate.
- Expose them on a local `/metrics` endpoint in Prometheus text format, with correct names, units, types and label escaping.
- Also a one-shot mode that prints a readable summary.
- A slow scraper must not delay collection. Report the agent's own CPU and memory use, measured, in the README.

## Done

Every check in `CLAUDE.md` passes, the program was run and its output seen, the README is complete, and a pull request to `main` is open with its CI green.
