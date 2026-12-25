use std::thread;

pub struct Job {
    pub name: String,
    pub size: usize,
}

pub fn run_all(jobs: Vec<Job>) -> usize {
    let handles: Vec<thread::JoinHandle<usize>> = jobs
        .into_iter()
        .map(|job| thread::spawn(move || job.size * job.name.len()))
        .collect();
    handles.into_iter().map(|handle| handle.join().unwrap_or(0)).sum()
}

pub fn drop_small(jobs: &mut Vec<Job>, limit: usize) -> Vec<Job> {
    let small: Vec<Job> = jobs.extract_if(.., |job| job.size < limit).collect();
    println!("{} jobs left", jobs.len());
    small
}

pub fn names_backwards(jobs: &[Job]) -> Vec<&str> {
    let mut names: Vec<&str> = jobs.iter().map(|job| job.name.as_str()).collect();
    names.reverse();
    names
}

pub fn fallback(name: Option<String>) -> String {
    name.unwrap_or(String::new())
}
