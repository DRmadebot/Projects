use std::path::{Path, PathBuf};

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

        match std::fs::hard_link(partial_path, &candidate) {
            Ok(()) => {
                if let Err(error) = std::fs::remove_file(partial_path) {
                    eprintln!("Warning: Could not remove partial file: {error}");
                }
                return Ok(candidate);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                index += 1;
            }
            Err(error) => return Err(error),
        }
    }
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
}
