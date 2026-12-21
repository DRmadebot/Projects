<p align="center">
  <img src="docs/logo.png" alt="bytedown logo: open jaws with arrow-shaped teeth" width="200">
</p>

<h1 align="center">bytedown</h1>

<p align="center">
  A concurrent command-line download manager written in Rust, built on Tokio and Reqwest.
  <br />
  Streaming downloads, live progress, and interactive pause, resume and cancel.
</p>

<p align="center">
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-orange?logo=rust">
  <img alt="Async runtime: Tokio" src="https://img.shields.io/badge/async-Tokio-blue">
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-lightgrey">
  <img alt="Status: in development" src="https://img.shields.io/badge/status-in%20development-yellow">
</p>

<!-- Add a demo GIF here once recorded, e.g.:
<p align="center"><img src="docs/demo.gif" alt="bytedown downloading, pausing and resuming files" width="720"></p>
-->

---

## Overview

`bytedown` downloads one or many files from the command line. URLs go into an async queue served by a fixed pool of four workers. While downloads run, you can type commands to list, pause, resume or cancel them.

The project is being built in phases as a deliberate exercise in systems-level Rust: async I/O, concurrency primitives, HTTP semantics and file handling.

## Features

- **Streaming downloads.** Response bodies are written to disk chunk by chunk instead of being held in memory.
- **Bounded concurrency.** At most four downloads are active at once, however many URLs you pass.
- **Interactive control.** Pause, resume and cancel individual downloads by ID.
- **Resumable downloads.** Data goes to a `.part` file, and resuming uses an HTTP Range request. If the server ignores the range, the download restarts from the beginning.
- **Live progress.** A bar with percentage, bytes and speed, or a spinner when the server does not report a size.
- **Failure isolation.** A failed download is reported and the worker moves on to the next one.
- **HTTP status checking.** Non-success responses are reported as errors.

## Quick start

### Prerequisites

- [Rust toolchain](https://rustup.rs/) 1.88 or newer

### Build

```powershell
git clone https://github.com/DRmadebot/bytedown.git
cd bytedown
cargo build --release
```

### Usage

Pass one or more URLs. Files are saved to the current directory, named after the last segment of each URL.

```powershell
cargo run --release -- <URL> [URL...]
```

> **Warning:** an existing file with the same name is currently overwritten. See [Known limitations](#known-limitations).

### Commands

Type these while downloads are running, then press Enter.

| Command | Effect |
|---|---|
| `list` | Show registered downloads with their ID, status and URL |
| `pause <id>` | Pause a download |
| `resume <id>` | Resume a paused download |
| `cancel <id>` | Cancel a download and delete its `.part` file |

The program exits once every download has completed, failed or been cancelled.

If the program is stopped partway (for example with Ctrl+C), running it again with the same URL from the same folder attempts to resume from the `.part` file.

## How it works

```mermaid
flowchart LR
    A[CLI arguments] --> P[Producer task]
    P -->|register| M[Download manager]
    P -->|job| Q[(MPSC queue<br/>capacity 10)]
    Q --> W[4 workers]
    W --> D[Downloader]
    D --> F[.part file, renamed<br/>on completion]
    I[Typed commands] --> M
    M -->|watch: control| D
    D -->|watch: status| M
```

1. The producer registers each URL with the manager, which assigns an ID, then sends a job into a bounded Tokio MPSC channel.
2. Four workers share the receiver. Each takes one job, releases the lock and downloads.
3. Commands update a `watch` channel. The downloader uses `tokio::select!` to react to it while streaming.
4. Pausing closes the current stream. Resuming sends a new request starting from the size of the `.part` file.

### Design decisions

| Decision | Why |
|---|---|
| Worker pool instead of one task per URL | Active downloads stay bounded however many URLs are passed. |
| `mpsc` for jobs | Each job must be handled exactly once. |
| `watch` for control and status | Only the latest value matters, not every change in between. |
| Receiver lock released before downloading | Holding it during a download would serialize the workers. |
| Separate OS thread for reading stdin | A pending read never blocks shutdown. |
| `.part` files | An unfinished download is never left under its final name. |
| One shared `reqwest::Client` | Workers reuse its connection pool. |

## Project structure

```
src/
├── main.rs            # CLI entry point and command handling
├── utils.rs           # filename extraction and its unit tests
└── engine/
    ├── mod.rs
    ├── manager.rs     # download IDs, status and control channels
    ├── queue.rs       # job queue and worker pool
    └── downloader.rs  # HTTP, streaming, resume, progress bar
```

The aim is a download engine that any frontend can use. It is not fully separated yet: the engine still draws progress bars and prints messages itself.

## Tech stack

| Crate | Purpose |
|---|---|
| [`tokio`](https://tokio.rs/) | Async runtime, tasks, channels, async mutex |
| [`reqwest`](https://docs.rs/reqwest) | HTTP client with streaming response bodies |
| [`futures-util`](https://docs.rs/futures-util) | `StreamExt` for consuming the byte stream |
| [`indicatif`](https://docs.rs/indicatif) | Progress bars, spinners and multi-bar rendering |

## Development

Run all checks (formatting, Clippy, tests, compilation):

```powershell
.\check.ps1
```

Unit tests currently cover filename extraction from URLs.

## Roadmap

- [x] **Phase 0:** Rust fundamentals and project setup
- [x] **Phase 1:** Basic CLI downloader
- [x] **Phase 2:** Async streaming and progress bars
- [x] **Phase 3:** Concurrent downloads
- [x] **Phase 4:** Queue and concurrency limits
- [x] **Phase 5:** Modular engine, download manager, pause, resume and cancel
- [ ] **Phase 6:** Persistent metadata and history (SQLite)
- [ ] **Phase 7:** Reliability: file safety, retries and recovery
- [ ] **Phase 8:** CLI polish and configuration (`clap`, adding downloads while running)
- [ ] **Phase 9:** Testing, packaging and first release
- [ ] **Phase 10 (optional):** Desktop GUI with egui/eframe

## Known limitations

Planned for Phase 7:

- Existing files are overwritten when a download completes.
- Downloads with the same filename share one `.part` file, which can corrupt the result.
- A leftover `.part` file may be resumed by a different URL with the same filename, or after the file has changed on the server.
- With many URLs, those still waiting to enter the queue do not appear in `list` and cannot be controlled.
- No retries or request timeouts.

Other limitations:

- A paused download keeps its worker, so four paused downloads stall the queue.
- A queued download shows as `Queued` after `pause` or `cancel` until a worker picks it up.
- Query strings stay in the filename (which can fail on Windows), and `Content-Disposition` is ignored.
- File writes are synchronous inside async code.
- The exit code does not indicate that a download failed.
- Output directory, filenames and worker count are not configurable.

## Author

**Daksh Rishi** · [GitHub](https://github.com/DRmadebot)