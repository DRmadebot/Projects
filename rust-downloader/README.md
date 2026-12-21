<h1 align="center">rust-downloader</h1>

<p align="center">
  A concurrent command-line download manager written in Rust, built on Tokio and Reqwest.
  <br />
  Streaming downloads, live progress bars, and a bounded worker pool fed by an async queue.
</p>

<p align="center">
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-orange?logo=rust">
  <img alt="Async runtime: Tokio" src="https://img.shields.io/badge/async-Tokio-blue">
  <img alt="Platform: Windows" src="https://img.shields.io/badge/platform-Windows-lightgrey">
  <img alt="Status: in development" src="https://img.shields.io/badge/status-in%20development-yellow">
</p>

<!-- Add a demo GIF here once recorded, e.g.:
<p align="center"><img src="docs/demo.gif" alt="rust-downloader downloading four files concurrently" width="720"></p>
-->

---

## Overview

`rust-downloader` downloads one or many files from the command line. URLs are pushed into an async queue and processed by a fixed-size pool of workers, so you control how many downloads run at once no matter how many URLs you pass in. Each download streams to disk with its own progress bar, showing percentage, bytes transferred and speed.

The project is being built in phases as a deliberate exercise in systems-level Rust: async I/O, concurrency primitives, HTTP semantics, and crash-safe file handling. The roadmap below shows what is done and what is next.

## Features

**Available now**

- **Streaming downloads.** Response bodies are written to disk chunk by chunk, so memory use stays flat even for multi-gigabyte files.
- **Concurrent downloads with a hard limit.** An MPSC queue feeds a fixed worker pool, so the number of simultaneous downloads is set by the worker count, not by how many URLs you pass.
- **Live progress.** One bar per active download (percentage, bytes, speed), or a spinner when the server does not report a size.
- **Failure isolation.** A failing download is reported and the worker moves on to the next URL; other downloads are unaffected.
- **No accidental overwrites.** Existing files are never replaced; the download fails instead.
- **HTTP status checking.** Non-success responses are surfaced as errors.

**In progress (see roadmap)**

- Pause and resume with HTTP Range requests and `.part` files
- Persistent download history
- Retries and robust error handling
- A full CLI (`clap`) and an egui desktop GUI

## Quick start

### Prerequisites

- [Rust toolchain](https://rustup.rs/) with edition 2024 support (a recent stable release)

### Build

```powershell
git clone https://github.com/DRmadebot/rust-downloader.git
cd rust-downloader
cargo build --release
```

### Usage

Pass one or more URLs. Up to 4 download at once. Files are saved to the current directory, named after the last segment of the URL.

```powershell
cargo run --release -- <URL> [URL...]
```

Example with several downloads at once:

```powershell
cargo run --release -- `
  "https://www.w3.org/WAI/ER/tests/xhtml/testfiles/resources/pdf/dummy.pdf" `
  "https://httpbin.org/stream/20"
```

Each worker prints a line when its download succeeds or fails, for example `Worker 1: Download successful: <url>`.

> **Note:** the output directory, filenames and worker count are not configurable from the command line yet. That arrives with the CLI work in Phase 8.

## How it works

```mermaid
flowchart LR
    A[CLI arguments] --> B[Producer task]
    B -->|send URL| C[(MPSC queue<br/>capacity 10)]
    C --> D[Arc&lt;Mutex&lt;Receiver&gt;&gt;]
    D --> W0[Worker 0]
    D --> W1[Worker 1]
    D --> Wn[Worker N]
    W0 --> E[Stream response<br/>to file]
    W1 --> E
    Wn --> E
    E --> F[Shared MultiProgress]
```

1. The producer task takes the URLs and sends them into a bounded Tokio MPSC channel, then drops the sender so the channel closes.
2. Four worker tasks share the single receiver through `Arc<Mutex<Receiver>>`.
3. Each worker locks the receiver just long enough to take the next URL, releases the lock, then downloads.
4. A worker exits when the channel is closed and empty. `process_downloads` awaits every task before returning.

### Design decisions

| Decision | Why |
|---|---|
| Worker pool instead of one task per URL | Download concurrency stays bounded no matter how many URLs are queued. |
| Concurrency set by worker count, not channel capacity | Channel capacity only limits how many URLs wait in the queue; it does not limit active downloads. |
| Receiver lock is released before the download starts | Holding the mutex during a download would serialize every worker and defeat the pool. |
| `Arc<Mutex<_>>` around the receiver | Tokio's MPSC receiver is not `Clone`, so workers must share one instance. |
| Streaming with `bytes_stream()` | Avoids loading whole files into memory. |
| One shared `reqwest::Client` | Workers reuse its connection pool. |
| Status messages via `MultiProgress::println` | Plain `println!` would corrupt the progress bars. |
| `create_new(true)` when opening files | Guarantees an existing file is never overwritten. |

## Project structure

```
src/
├── main.rs            # entry point: reads URLs from the command line
├── utils.rs           # filename extraction and its unit tests
└── engine/
    ├── mod.rs
    ├── downloader.rs  # HTTP, streaming, progress bar, file writing
    └── queue.rs       # queue and worker pool
```

A design goal is that the **download engine does not depend on its frontend**: `download_file` receives a destination path rather than choosing one. Progress display still uses `indicatif` inside the engine, which will need to be separated before adding a GUI.

## Tech stack

| Crate | Purpose |
|---|---|
| [`tokio`](https://tokio.rs/) | Async runtime, task spawning, MPSC channel, async mutex |
| [`reqwest`](https://docs.rs/reqwest) | HTTP client with streaming response bodies |
| [`futures-util`](https://docs.rs/futures-util) | `StreamExt` for consuming the byte stream |
| [`indicatif`](https://docs.rs/indicatif) | Progress bars, spinners and multi-bar rendering |

## Development

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo check
```

Unit tests currently cover filename extraction from URLs. Integration tests against a local HTTP server (covering concurrency, retries and pause/resume) are planned for Phase 10.

## Roadmap

- [x] **Phase 0:** Rust fundamentals and project setup
- [x] **Phase 1:** Basic CLI downloader
- [x] **Phase 2:** Async streaming and progress bars
- [x] **Phase 3:** Concurrent downloads
- [x] **Phase 4:** Queue and concurrency limits
- [ ] **Phase 5:** Pause/resume downloads (module refactor done; `.part` files and HTTP Range requests remaining)
- [ ] **Phase 6:** Persistent metadata and history
- [ ] **Phase 7:** Reliability: retries, redirects, disk-space and edge cases
- [ ] **Phase 8:** CLI polish and configuration (`clap`, output directory, custom filenames, concurrency)
- [ ] **Phase 9:** Desktop GUI with egui/eframe
- [ ] **Phase 10:** Testing, packaging and first release

## Known limitations

- No pause or resume. A failed download can leave a partial file, which must be deleted before retrying.
- No retries or request timeouts.
- The filename is the text after the last `/` in the URL. Query strings stay in the name (which can fail on Windows), `Content-Disposition` is ignored, and a URL with no path and no trailing slash is saved under the domain name.
- File writes are synchronous inside async code.
- The exit code does not indicate that a download failed.
- Output directory, filename and worker count are not configurable.

## Author

**Daksh Rishi** · [GitHub](https://github.com/DRmadebot)