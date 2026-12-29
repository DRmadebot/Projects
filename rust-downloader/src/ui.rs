use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use rust_downloader::engine::events::Event;
use std::collections::HashMap;
use std::time::Duration;

const SPINNER: &str = "{spinner} #{prefix} Downloaded: {bytes} | Speed: {bytes_per_sec} {msg}";
const BAR: &str =
    "#{prefix} {bar:40.cyan/blue} {percent}% {bytes}/{total_bytes} {bytes_per_sec} {msg}";

pub struct Ui {
    multi: MultiProgress,
    bars: HashMap<i64, ProgressBar>,
    prompt: ProgressBar,
}

fn style(template: &str) -> ProgressStyle {
    ProgressStyle::with_template(template).expect("valid progress template")
}

impl Ui {
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Started { id } => {
                let bar = self
                    .multi
                    .insert_before(&self.prompt, ProgressBar::new_spinner());
                bar.set_style(style(SPINNER));
                bar.set_prefix(id.to_string());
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
                self.close(id, "Done");
                // `suspend` hides the bars while we print.
                self.multi
                    .suspend(|| println!("#{id} saved to {}", path.display()));
            }
            Event::Cancelled { id } => self.close(id, "Cancelled"),
            Event::Failed { id, error } => {
                self.close(id, "Failed");
                self.multi.suspend(|| eprintln!("#{id} failed: {error}"));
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
        prompt.set_style(style("> {msg}"));
        prompt.enable_steady_tick(Duration::from_millis(100));
        Ui {
            multi,
            bars: HashMap::new(),
            prompt,
        }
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
