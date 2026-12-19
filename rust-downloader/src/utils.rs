pub fn extract_file_name(url: &str) -> Option<&str> {
    url.rsplit('/').next().filter(|file| !file.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_filename_from_url() {
        assert_eq!(
            extract_file_name("https://example.com/files/report.pdf"),
            Some("report.pdf")
        );
    }

    #[test]
    fn returns_none_for_trailing_slash() {
        assert_eq!(extract_file_name("https://example.com/files/"), None);
    }

    #[test]
    fn returns_none_for_root_url() {
        assert_eq!(extract_file_name("https://example.com/"), None);
    }
}
