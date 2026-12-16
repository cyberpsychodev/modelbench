# ModelBench

**Which local model decodes fastest on your machine?** Benchmark local Ollama models with repeated runs, median decode speed and JSON reports.

[![Rust checks](https://github.com/cyberpsychodev/modelbench/actions/workflows/ci.yml/badge.svg)](https://github.com/cyberpsychodev/modelbench/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/cyberpsychodev/modelbench)](https://github.com/cyberpsychodev/modelbench/releases/latest)
[![MIT](https://img.shields.io/badge/license-MIT-88d4f2)](LICENSE)

**[Download Windows x64](https://github.com/cyberpsychodev/modelbench/releases/latest/download/modelbench-windows-x64.zip)** · [Releases](https://github.com/cyberpsychodev/modelbench/releases) · [Türkçe](README.tr.md)

![Compare local inference speed with the bundled sample](docs/preview.png)

## Compare · v0.2.1

Choose two models in **Compare**. Click a category card to isolate it, star the rows you care about and export a filtered CSV or Markdown report. Bars show magnitude within a row. The right column shows B minus A and percentage change relative to the absolute value of A.

![Compare](docs/compare.png)

[30 measures and 20 comparison functions](docs/checks.md) · Run `cargo test --locked` to verify.

    modelbench-cli --compare examples/demo.json 1 2

Add a metric number and ceiling for CI. The command fails when B exceeds the ceiling or is undefined. All indices start at 1.


## First run

Extract the ZIP and launch **modelbench.exe**. The desktop app uses Rust, egui and OpenGL. The Windows build is portable and unsigned.

The first screen is a synthetic example. For a live benchmark, start [Ollama](https://ollama.com/), run `ollama list`, enter one or more installed local model tags separated by commas, and select **Run benchmark**. Compare models on the same machine with the same prompt.

Each model gets one unmeasured warm-up followed by 1–20 sequential requests. The chart shows median decode speed, min–max speed and median total duration. **Export JSON** saves timing data and model names. Reports from live runs omit prompts and generated text.

[View sample file](examples/demo.json) · [Report a problem](https://github.com/cyberpsychodev/modelbench/issues/new)

## CLI

The ZIP contains a separate **modelbench-cli.exe**. In PowerShell, prefix the program name with `.\`. From the extracted folder, use the sample in `examples`.

```sh
modelbench-cli examples/demo.json
# Live example, replace the tag with one you have installed
modelbench-cli llama3.2:3b "What is a radix tree?" 5
```

## How to interpret results

Uses [Ollama generate](https://docs.ollama.com/api/generate) on 127.0.0.1:11434. Decode speed is eval_count × 1,000,000,000 / eval_duration. Temperature 0, seed 42, output cap 128 tokens. The 180-second timeout applies per request. Tokenizers differ, so tokens/s is only one performance signal. Choose local models if prompts must stay offline.

## Build from source

Install [stable Rust](https://rustup.rs/) and your platform's C++ build tools. The CLI can be built without the desktop dependencies.

```sh
git clone https://github.com/cyberpsychodev/modelbench.git
cd modelbench
cargo run --locked
cargo run --locked --no-default-features --bin modelbench-cli -- examples/demo.json
cargo test --locked
```

## Container

```sh
docker run --rm ghcr.io/cyberpsychodev/modelbench:v0.2.1
```

The image runs the CLI on the bundled sample. Mount files read-only and pass the in-container path to analyze your own data. For live measurements, use the native CLI on the machine running Ollama. The container uses its own loopback interface.

## Contributing

Include your OS, version and a small, sanitized reproduction when reporting a bug. Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` before opening a pull request.

[MIT license](LICENSE) · Built by [cyberpsychodev](https://github.com/cyberpsychodev)

## v0.2.0 · Run analytics · Prompt lab

Use the desktop tabs or launch directly with [`--analysis`](docs/analysis.png) / [`--tools`](docs/tools.png).

1. Mean decode speed
2. Nearest-rank P95 total duration
3. Speed variation coefficient
4. Relative speed against a baseline
5. Minimum throughput filter
6. Rank by stability or latency
7. Export filtered analytics as TSV
8. Four task-specific prompts
9. Remember and recall a prompt in memory
10. Import model tags from a report and remove duplicates
