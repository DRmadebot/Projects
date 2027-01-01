use console::{Term, colors_enabled, style};
use rust_downloader::config::Config;
use rust_downloader::paths;

const LOGO: [&str; 6] = [
    "██████╗ ██╗   ██╗████████╗███████╗██████╗  ██████╗ ██╗    ██╗███╗   ██╗",
    "██╔══██╗╚██╗ ██╔╝╚══██╔══╝██╔════╝██╔══██╗██╔═══██╗██║    ██║████╗  ██║",
    "██████╔╝ ╚████╔╝    ██║   █████╗  ██║  ██║██║   ██║██║ █╗ ██║██╔██╗ ██║",
    "██╔══██╗  ╚██╔╝     ██║   ██╔══╝  ██║  ██║██║   ██║██║███╗██║██║╚██╗██║",
    "██████╔╝   ██║      ██║   ███████╗██████╔╝╚██████╔╝╚███╔███╔╝██║ ╚████║",
    "╚═════╝    ╚═╝      ╚═╝   ╚══════╝╚═════╝  ╚═════╝  ╚══╝╚══╝ ╚═╝  ╚═══╝",
];

// Top jaw of logo.png as pixels (O = rust, W = white). The bottom mirrors it.
const JAW: [&str; 17] = [
    ".............OOOOOOOOOOOOOOO.............",
    ".........OOOOOOOOOOOOOOOOOOOOOOO.........",
    "......OOOOOOOOOOOOOOOOOOOOOOOOOOOOO......",
    "....OOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO....",
    "..OOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO..",
    ".OOOOOOOOOOOOW.....WWW.....WOOOOOOOOOOOO.",
    "OOOOOOOO...WWW.....WWW.....WWW...OOOOOOOO",
    "OOOOOW.....WWW.....WWW.....WWW.....WOOOOO",
    "OO.WWW.....WWW...WWWWWWW...WWW.....WWW.OO",
    "...WWW...WWWWWWW..WWWWW..WWWWWWW...WWW...",
    "...WWW....WWWWW....WWW....WWWWW....WWW...",
    ".WWWWWWW...WWW......W......WWW...WWWWWWW.",
    "..WWWWW.....W...............W.....WWWWW..",
    "...WWW.............................WWW...",
    "....W...............................W....",
    ".........................................",
    ".........................................",
];

const RUST: (u8, u8, u8) = (200, 81, 35);
const WHITE: (u8, u8, u8) = (247, 240, 222);

fn color(pixel: u8) -> Option<(u8, u8, u8)> {
    match pixel {
        b'O' => Some(RUST),
        b'W' => Some(WHITE),
        _ => None,
    }
}

/// Exact RGB colour, unless colours are off.
pub fn paint(text: &str, (r, g, b): (u8, u8, u8)) -> String {
    if colors_enabled() {
        format!("\x1b[38;2;{r};{g};{b}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

/// Packs two pixel rows into one text row using half blocks.
fn half_blocks(top: &str, bottom: &str) -> String {
    top.bytes()
        .zip(bottom.bytes())
        .map(|(a, b)| match (color(a), color(b)) {
            (None, None) => " ".to_string(),
            (Some(a), None) => paint("▀", a),
            (None, Some(b)) => paint("▄", b),
            (Some(a), Some(b)) if a == b => paint("█", a),
            // Two colours: top is the foreground, bottom the background.
            (Some(a), Some((r, g, bl))) if colors_enabled() => {
                format!("\x1b[48;2;{r};{g};{bl}m{}", paint("▀", a))
            }
            (Some(a), Some(_)) => paint("█", a),
        })
        .collect()
}

fn jaws() -> Vec<String> {
    let pixels: Vec<&str> = JAW.iter().chain(JAW.iter().rev()).copied().collect();
    pixels
        .chunks(2)
        .map(|pair| half_blocks(pair[0], pair[1]))
        .collect()
}

/// White letters with rust edges.
fn lettering(row: &str) -> String {
    row.chars()
        .map(|c| {
            let shade = if c == '█' { WHITE } else { RUST };
            paint(&c.to_string(), shade)
        })
        .collect()
}

/// The text shown beside the logo.
fn info(config: &Config) -> Vec<String> {
    let mut lines = vec!["Welcome to".to_string()];
    lines.extend(LOGO.iter().map(|row| lettering(row)));
    let tag = format!("▼ download manager · v{}", env!("CARGO_PKG_VERSION"));
    lines.push(paint(&format!("{tag:>72}"), RUST));
    lines.push(String::new());
    lines.push("Fast, resumable downloads right from your terminal.".to_string());
    lines.push(String::new());

    let dot = paint("●", RUST);
    if let Some(folder) = config.download_dir.clone().or_else(dirs::download_dir) {
        lines.push(format!(
            "{dot} Saving to: {}",
            style(folder.display()).bold()
        ));
    }
    if let Ok(folder) = paths::app_folder() {
        let file = folder.join("config.toml");
        lines.push(format!("{dot} Settings:  {}", style(file.display()).bold()));
    }
    lines
}

pub fn welcome(config: &Config) {
    println!();
    // `size()` is (rows, columns). Pick what fits without wrapping.
    let columns = Term::stdout().size().1;
    let info = info(config);
    if columns >= 116 {
        // Centre the text block next to the taller logo.
        let jaws = jaws();
        let skip = jaws.len().saturating_sub(info.len()) / 2;
        for (row, jaw) in jaws.iter().enumerate() {
            let text = row.checked_sub(skip).and_then(|i| info.get(i));
            println!(" {jaw}  {}", text.map_or("", String::as_str));
        }
    } else if columns >= 74 {
        for line in &info {
            println!(" {line}");
        }
    } else {
        println!(" bytedown {}", env!("CARGO_PKG_VERSION"));
    }
    println!("\n{}\n", help_text());
}

pub fn help_text() -> String {
    let commands = [
        ("add <url> [file]", "start a download"),
        ("list", "show this session's downloads"),
        ("history", "show past downloads"),
        ("pause <id>", "pause a download"),
        ("resume <id>", "resume, including an old one"),
        ("cancel <id>", "cancel a download"),
        ("help or ?", "show this list"),
        ("quit", "exit"),
    ];

    let mut lines = vec![style(" Commands").bold().to_string()];
    for (command, what) in commands {
        lines.push(format!(
            "   {}{}",
            paint(&format!("{command:<20}"), RUST),
            style(what).dim()
        ));
    }
    lines.join("\n")
}
