use std::collections::HashMap;

pub fn count(posts: &[Vec<String>]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for tag in posts.iter().flatten() {
        *counts.entry(tag.clone()).or_insert(0) += 1;
    }
    counts
}

pub fn html(counts: &HashMap<String, usize>) -> String {
    let mut out = String::from("<ul>");
    for (tag, count) in counts { //~
        out.push_str("<li>");
        out.push_str(tag);
        out.push_str(if *count > 10 { " (popular)</li>" } else { "</li>" });
    }
    out + "</ul>"
}

pub fn names(counts: &HashMap<String, usize>) -> Vec<&str> {
    counts.keys().map(String::as_str).collect() //~
}

pub fn sorted_names(counts: &HashMap<String, usize>) -> Vec<&str> {
    let mut names: Vec<&str> = counts.keys().map(String::as_str).collect();
    names.sort_unstable();
    names
}
