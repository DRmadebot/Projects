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
- **Resumable downloads.** Data goes to a `.part` file, and resuming uses an HTTP Range request, in the same session or a later one.
- **Safe resuming.** Each URL and destination pair has its own `.part` file. `If-Range` restarts the download if the server reports that the file changed.
- **Retries and timeouts.** Network errors and 5xx responses are retried up to 5 times with growing delays.
- **No overwriting.** If the destination exists, the file is saved as `name (1).ext`.
- **Live progress.** A bar with percentage, bytes and speed, or a spinner when the server does not report a size.
- **Failure isolation.** A failed download is reported and the worker moves on to the next one.
- **HTTP status checking.** Non-success responses are reported as errors.
- **Persistent history.** Status, progress and errors are saved to SQLite and can be listed later.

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

Pass each URL followed by the file path to save it to.

```powershell
cargo run --release -- <URL> <DEST> [<URL> <DEST>...]
```

To resume a paused, interrupted or failed download from an earlier session:

```powershell
cargo run --release -- resume <ID>
```

To list past downloads, newest first:

```powershell
cargo run --release -- history
```

History is stored in `downloads.db` in the folder you run the program from, so run `resume` from that same folder.

### Commands

Type these while downloads are running, then press Enter.

| Command | Effect |
|---|---|
| `list` | Show registered downloads with their ID, status and URL |
| `pause <id>` | Pause a download |
| `resume <id>` | Resume a paused download |
| `cancel <id>` | Cancel a download and delete its `.part` file |

The program exits once every download has completed, failed or been cancelled.

If the program is stopped partway (for example with Ctrl+C), paused downloads stay `paused`. Unfinished ones are marked `interrupted` at the next download or `resume` run. Both can be resumed by ID.

## How it works

```mermaid
flowchart LR
    A[CLI arguments] --> P[Producer task]
    P -->|insert row| S[(SQLite)]
    P -->|register| M[Download manager]
    P -->|job| Q[(MPSC queue<br/>capacity 10)]
    Q --> W[4 workers]
    W --> D[Downloader]
    D --> F[.part file, renamed<br/>on completion]
    I[Typed commands] --> M
    M -->|watch: control| D
    D -->|watch: status| M
    D -->|watch: status, progress| B[Database monitor]
    B --> S
```

1. The producer saves each URL to the database, which assigns an ID, registers it with the manager, then sends a job into a bounded Tokio MPSC channel.
2. Four workers share the receiver. Each takes one job, releases the lock and downloads.
3. Commands update a `watch` channel. The downloader uses `tokio::select!` to react to it while streaming.
4. A monitor task per download saves progress about once a second, and saves each status change it sees.
5. Pausing closes the current stream. Resuming sends a new request starting from the size of the `.part` file, with the saved `ETag` or `Last-Modified` value in `If-Range`.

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
| Database monitor separate from the downloader | The downloader needs no knowledge of SQLite. |
| `spawn_blocking` for database writes | SQLite calls don't block the async threads. |

## Project structure

```
src/
├── main.rs            # CLI entry point and command handling
├── utils.rs           # URL validation and safe final filenames
├── storage/
│   ├── database.rs    # opens the database and creates the table
│   └── downloads.rs   # SQL queries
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
| [`rusqlite`](https://docs.rs/rusqlite) | SQLite storage for download history |

## Development

Run all checks (formatting, Clippy, tests, compilation):

```powershell
.\check.ps1
```

Unit tests currently cover only the numbering of duplicate filenames.

## Roadmap

- [x] **Phase 0:** Rust fundamentals and project setup
- [x] **Phase 1:** Basic CLI downloader
- [x] **Phase 2:** Async streaming and progress bars
- [x] **Phase 3:** Concurrent downloads
- [x] **Phase 4:** Queue and concurrency limits
- [x] **Phase 5:** Modular engine, download manager, pause, resume and cancel
- [x] **Phase 6:** Persistent metadata and history (SQLite)
- [x] **Phase 7:** Reliability: file safety, retries and recovery
- [ ] **Phase 8:** CLI polish and configuration (`clap`, adding downloads while running)
- [ ] **Phase 9:** Testing, packaging and first release
- [ ] **Phase 10 (optional):** Desktop GUI with egui/eframe

## Known limitations

- Run only one instance at a time: starting another download marks the first one's unfinished rows as `interrupted`.
- Interrupted downloads are not restarted automatically; use `resume <ID>`.
- Resuming cannot detect a changed file if the server sends neither a strong `ETag` nor `Last-Modified`.
- Pause and cancel take effect only after a pending connection or retry delay ends.
- A paused download keeps its worker, so four paused downloads stall the queue.
- A queued download shows as `Queued` after `pause` or `cancel` until a worker picks it up.
- Finishing a download uses a hard link, which FAT32 and exFAT drives don't support.
- File writes are synchronous inside async code.
- The exit code does not indicate that a download failed.
- The worker count is not configurable.

## Author

**Daksh Rishi** · [GitHub](https://github.com/DRmadebot)