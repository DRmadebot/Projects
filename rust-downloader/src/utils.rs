use std::path::{Path, PathBuf};
use std::fs::OpenOptions;

pub fn parse_download_url(input: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(input).map_err(|error| format!("Invalid URL: {error}"))?;

    match url.scheme() {
        "http" | "https" => Ok(url),
        scheme => Err(format!("Unsupported URL scheme: {scheme}")),
    }
}

pub fn unique_path(path: &Path, index: u32) -> PathBuf {
    let parent = path.parent().unwrap_or(Path::new(""));
    let stem = path.file_stem().unwrap();

    let filename = match path.extension() {
        Some(ext) => format!(
            "{} ({}).{}",
            stem.to_string_lossy(),
            index,
            ext.to_string_lossy()
        ),
        None => format!("{} ({})", stem.to_string_lossy(), index),
    };

    parent.join(filename)
}

pub fn finalize_download(partial_path: &Path, dest: &Path) -> std::io::Result<PathBuf> {
    let mut index = 0;

    loop {
        let candidate = if index == 0 {
            dest.to_path_buf()
        } else {
            unique_path(dest, index)
        };

        match OpenOptions::new()
            .write(true)
            .create_new(true) // fails if anything is already there
            .open(&candidate)
        {
            Ok(placeholder) => {
                drop(placeholder); // close it before renaming over it
                if let Err(error) = std::fs::rename(partial_path, &candidate) {
                    let _ = std::fs::remove_file(&candidate); // tidy up
                    return Err(error);
                }
                return Ok(candidate);
            }
            // Name taken: try "file (1)", "file (2)" and so on.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                index += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

/// FNV-1a. Unlike `DefaultHasher`, its result never changes.
pub fn stable_hash(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325; // fixed starting value
    for byte in text.bytes() {
        hash ^= u64::from(byte); // mix in one byte
        hash = hash.wrapping_mul(0x100000001b3); // spread it; overflow is intended
    }
    hash
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_unique_filename_with_extension() {
        let path = Path::new("archive.zip");
        assert_eq!(unique_path(path, 1), PathBuf::from("archive (1).zip"));
    }

    #[test]
    fn generates_unique_filename_without_extension() {
        let path = Path::new("archive");
        assert_eq!(unique_path(path, 1), PathBuf::from("archive (1)"));
    }

    #[test]
    fn generates_unique_filename_with_multiple_extensions() {
        let path = Path::new("archive.tar.gz");
        assert_eq!(unique_path(path, 1), PathBuf::from("archive.tar (1).gz"));
    }

    #[test]
    fn finalize_never_overwrites() {
        // A private folder in the system's temp directory.
        let folder = std::env::temp_dir().join(format!("bytedown-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let dest = folder.join("file.txt");
        let part = folder.join("file.txt.part");
        std::fs::write(&dest, "old").unwrap();
        std::fs::write(&part, "new").unwrap();

        let saved = finalize_download(&part, &dest).unwrap();

        assert_eq!(saved, folder.join("file (1).txt"));
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "old"); // untouched
        assert_eq!(std::fs::read_to_string(&saved).unwrap(), "new");
        assert!(!part.exists());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn finalize_is_safe_when_racing() {
        let folder = std::env::temp_dir().join(format!("bytedown-race-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let dest = folder.join("file.txt");

        // 20 threads, each with its own .part file, all aiming at one name.
        let threads: Vec<_> = (0..20)
            .map(|i| {
                let part = folder.join(format!("{i}.part"));
                std::fs::write(&part, i.to_string()).unwrap();
                let dest = dest.clone();
                std::thread::spawn(move || (i, finalize_download(&part, &dest).unwrap()))
            })
            .collect();

        for thread in threads {
            let (i, saved) = thread.join().unwrap();
            // Each saved file still holds that thread's data.
            assert_eq!(std::fs::read_to_string(saved).unwrap(), i.to_string());
        }
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 20);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn hash_never_changes() {
        // Published FNV-1a values.
        assert_eq!(stable_hash(""), 0xcbf29ce484222325);
        assert_eq!(stable_hash("a"), 0xaf63dc4c8601ec8c);
    }
}
