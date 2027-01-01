use console::{style as paint, truncate_str};
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use rust_downloader::engine::events::Event;
use std::collections::HashMap;
use std::time::Duration;

const SPINNER: &str = "{spinner} {prefix} Downloaded: {bytes} | Speed: {bytes_per_sec} {msg}";
const BAR: &str =
    "{prefix} {wide_bar:.166/white} {percent}% {bytes}/{total_bytes} {bytes_per_sec} {msg}";

pub struct Ui {
    multi: MultiProgress,
    bars: HashMap<i64, ProgressBar>,
    prompt: ProgressBar,
    completed: usize,
    failed: usize,
    cancelled: usize,
}

fn style(template: &str) -> ProgressStyle {
    ProgressStyle::with_template(template).expect("valid progress template")
}

impl Ui {
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Started { id, name } => {
                let bar = self
                    .multi
                    .insert_before(&self.prompt, ProgressBar::new_spinner());
                bar.set_style(style(SPINNER));
                bar.set_prefix(format!("#{id} {}", truncate_str(&name, 25, "...")));
                bar.enable_steady_tick(Duration::from_millis(100));
                self.bars.insert(id, bar);
            }
            Event::Note { id, text } => {
                if let Some(bar) = self.bars.get(&id) {
                    bar.set_message(text);
                }
            }
            Event::Progress {
                id,
                downloaded,
                total,
            } => {
                if let Some(bar) = self.bars.get(&id) {
                    // Switch to a real bar once the size is known.
                    if let Some(total) = total.filter(|t| bar.length() != Some(*t)) {
                        bar.set_length(total);
                        bar.set_style(style(BAR));
                    }
                    bar.set_position(downloaded);
                }
            }
            Event::Finished { id, path } => {
                self.completed += 1;
                self.close(id, "Done");
                let mark = paint("✔").color256(166);
                self.print(format!("{mark} #{id} saved to {}", path.display()));
            }
            Event::Cancelled { id } => {
                self.cancelled += 1;
                self.close(id, "Cancelled");
            }
            Event::Failed { id, error } => {
                self.failed += 1;
                self.close(id, "Failed");
                // `for_stderr` checks colour support on the error stream.
                let text = paint(format!("✘ #{id} failed: {error}")).red().for_stderr();
                self.multi.suspend(|| eprintln!("{text}"));
            }
            Event::Warning(text) => self.multi.suspend(|| eprintln!("{text}")),
        }
    }

    fn close(&mut self, id: i64, message: &'static str) {
        if let Some(bar) = self.bars.remove(&id) {
            bar.abandon_with_message(message);
        }
    }

    pub fn new() -> Self {
        let multi = MultiProgress::new();
        // A "bar" that only shows text: your input line.
        let prompt = multi.add(ProgressBar::new(0));
        prompt.set_style(style("> {msg}{spinner}").tick_chars("█████     "));
        prompt.enable_steady_tick(Duration::from_millis(100));
        Ui {
            multi,
            bars: HashMap::new(),
            prompt,
            completed: 0,
            failed: 0,
            cancelled: 0,
        }
    }

    pub fn summary(&self) -> Option<String> {
        if self.completed + self.failed + self.cancelled == 0 {
            return None;
        }
        Some(format!(
            "{}, {}, {}",
            paint(format!("{} completed", self.completed)).white(),
            paint(format!("{} failed", self.failed)).red(),
            paint(format!("{} cancelled", self.cancelled)).dim(),
        ))
    }

    pub fn set_input(&self, text: String) {
        self.prompt.set_message(text);
    }

    // Prints above the bars without garbling them.
    pub fn print(&self, text: String) {
        self.multi.suspend(|| println!("{text}"));
    }

    pub fn close_prompt(&self) {
        self.prompt.finish_and_clear();
    }
}
