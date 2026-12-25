use std::path::{Component, Path, PathBuf};

/// Where a page is written to, such as `out/blog/first/index.html`.
pub fn page_file(out: &Path, url: &str) -> Option<PathBuf> {
    let mut file = out.to_path_buf();
    for part in Path::new(url.trim_matches('/')).components() {
        match part {
            Component::Normal(name) => file.push(name),
            Component::CurDir => {}
            _ => return None,
        }
    }
    file.push("index.html");
    Some(file)
}

pub fn url(out: &Path, file: &Path) -> Option<String> {
    let inside = file.strip_prefix(out).ok()?;
    let folder = if inside.ends_with("index.html") { inside.parent()? } else { inside };
    Some(format!("/{}", folder.to_str()?))
}

pub fn is_hidden(file: &Path) -> bool {
    file.file_name().is_some_and(|name| name.as_encoded_bytes().starts_with(b"."))
}

pub fn explain(file: &Path) -> String {
    format!("could not write {}: fs::write failed", file.display())
}

pub fn content_type(file: &Path) -> &'static str {
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html",
        Some("css") => "text/css",
        _ => "application/octet-stream",
    }
}
