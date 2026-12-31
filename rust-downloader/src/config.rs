use serde::Deserialize;
use std::io;
use std::path::PathBuf;

// `default`: missing settings keep their default.
// `deny_unknown_fields`: a typo is an error, not silently ignored.
#[derive(Deserialize, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub workers: usize,
    pub download_dir: Option<PathBuf>,
    pub connect_timeout_secs: u64,
    pub read_timeout_secs: u64,
    pub retries: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            workers: 4,
            download_dir: None,
            connect_timeout_secs: 15,
            read_timeout_secs: 30,
            retries: 5,
        }
    }
}

// `r#"..."#` is a raw string, so `\` and `#` are kept as typed.
const TEMPLATE: &str = r#"# bytedown settings.
# To change one, remove the # at the start of its line.

# workers = 4
# download_dir = 'D:\Downloads'
# connect_timeout_secs = 15
# read_timeout_secs = 30
# retries = 5
"#;

/// Reads `config.toml`. A missing file means all defaults.
pub fn load() -> io::Result<Config> {
    let path = crate::paths::app_folder()?.join("config.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // Failing to write it shouldn't stop a download.
            let _ = std::fs::write(&path, TEMPLATE);
            return Ok(Config::default());
        },
        Err(e) => return Err(e),
    };
    let config: Config = toml::from_str(&text)
        .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;

    if config.workers == 0 || config.connect_timeout_secs == 0 || config.read_timeout_secs == 0 {
        return Err(io::Error::other("workers and timeouts must be at least 1"));
    }
    if let Some(folder) = &config.download_dir {
        std::fs::create_dir_all(folder)?;
    }
    Ok(config)
}