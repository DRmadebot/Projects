use std::io;
use std::path::{Path, PathBuf};

/// The per-user database, copying an old `./downloads.db` the first time.
pub fn database_path() -> io::Result<PathBuf> {
    // On Windows: C:\Users\<you>\AppData\Local\bytedown
    let folder = app_folder()?;

    let new = folder.join("downloads.db");
    let old = Path::new("downloads.db");
    if !new.exists() && old.is_file() {
        // Copy under another name first, so a half copy is never used.
        let temp = folder.join("downloads.db.tmp");
        std::fs::copy(old, &temp)?;
        std::fs::rename(&temp, &new)?;
    }
    Ok(new)
}

/// Turns what you typed (or didn't) into a full file path.
pub fn destination(
    url: &reqwest::Url,
    typed: Option<&str>,
    download_dir: Option<&Path>,
) -> io::Result<PathBuf> {
    // A closure, so we only look up Downloads when we need it.
    let downloads = || {
        download_dir
            .map(Path::to_path_buf)
            .or_else(dirs::download_dir) // used if the config has none
            .ok_or_else(|| io::Error::other("no Downloads folder found"))
    };
    let Some(typed) = typed else {
        return Ok(downloads()?.join(file_name(url)));
    };

    let path = Path::new(typed);
    if path.is_dir() {
        return std::path::absolute(path.join(file_name(url)));
    }
    // A bare name such as `video.mp4` has an empty parent.
    if path.parent() == Some(Path::new("")) {
        return Ok(downloads()?.join(path));
    }
    std::path::absolute(path)
}

/// The last part of the URL, with characters Windows forbids replaced.
fn file_name(url: &reqwest::Url) -> String {
    let last = url.path_segments().and_then(|mut parts| parts.next_back());
    let name: String = last
        .unwrap_or_default()
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    // Windows also dislikes trailing dots and spaces.
    let name = name.trim_end_matches(['.', ' ']);

    if name.is_empty() {
        "download".into()
    } else {
        name.into()
    }
}

pub fn app_folder() -> io::Result<PathBuf> {
    let folder = dirs::data_local_dir()
        .ok_or_else(|| io::Error::other("no user data folder"))?
        .join("bytedown");
    std::fs::create_dir_all(&folder)?;
    Ok(folder)
}
