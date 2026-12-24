/// Markers often sit below a license header, but not much further down.
const MARKER_LINES: usize = 60;
const COMMENT_STARTS: [&[u8]; 4] = [b"//", b"#", b"/*", b"*"];

/// Recognizes the usual generated-code markers and minified files.
pub(crate) fn is_generated(path: &str, bytes: &[u8]) -> bool {
    path.ends_with(".min.js") || has_marker(bytes) || is_minified(bytes)
}

fn has_marker(bytes: &[u8]) -> bool {
    bytes
        .split(|b| *b == b'\n')
        .take(MARKER_LINES)
        .map(<[u8]>::trim_ascii)
        .filter(|line| COMMENT_STARTS.iter().any(|s| line.starts_with(s)))
        .any(|line| {
            let line = String::from_utf8_lossy(line);
            line.contains("@generated")
                || (line.contains("generated") && line.contains("DO NOT EDIT"))
        })
}

/// Nobody writes lines this long by hand.
fn is_minified(bytes: &[u8]) -> bool {
    let lines = bytes.iter().filter(|b| **b == b'\n').count() + 1;
    bytes.len() > 10_000 && bytes.len() / lines > 500
}
