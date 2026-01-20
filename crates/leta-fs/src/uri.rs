use std::path::{Path, PathBuf};

pub fn normalize_path(path: &Path) -> PathBuf {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    strip_extended_prefix(&canonical)
}

#[cfg(windows)]
fn strip_extended_prefix(path: &Path) -> PathBuf {
    let path_str = path.to_string_lossy();
    if let Some(stripped) = path_str.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}

#[cfg(not(windows))]
fn strip_extended_prefix(path: &Path) -> PathBuf {
    path.to_path_buf()
}

pub fn path_to_uri(path: &Path) -> String {
    let path = normalize_path(path);
    let path_str = path.to_string_lossy();

    #[cfg(windows)]
    let path_str = path_str.replace('\\', "/");

    let encoded = encode_uri_path(&path_str);

    #[cfg(windows)]
    if path_str.chars().nth(1) == Some(':') {
        return format!("file:///{}", encoded);
    }

    format!("file://{}", encoded)
}

fn encode_uri_path(path: &str) -> String {
    let mut result = String::with_capacity(path.len() * 2);
    for c in path.chars() {
        match c {
            '[' => result.push_str("%5B"),
            ']' => result.push_str("%5D"),
            ' ' => result.push_str("%20"),
            '#' => result.push_str("%23"),
            '?' => result.push_str("%3F"),
            '%' => result.push_str("%25"),
            _ => result.push(c),
        }
    }
    result
}

pub fn uri_to_path(uri: &str) -> PathBuf {
    if let Some(path) = uri.strip_prefix("file://") {
        #[cfg(windows)]
        let path = if path.len() >= 3 && path.chars().nth(2) == Some(':') {
            &path[1..]
        } else {
            path
        };

        let decoded = decode_uri_path(path);

        #[cfg(windows)]
        let decoded = decoded.replace('/', "\\");

        PathBuf::from(decoded)
    } else {
        PathBuf::from(uri)
    }
}

fn decode_uri_path(path: &str) -> String {
    let mut result = String::with_capacity(path.len());
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if hex.len() == 2 {
                if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                    result.push(byte as char);
                    continue;
                }
            }
            result.push('%');
            result.push_str(&hex);
        } else {
            result.push(c);
        }
    }
    result
}
