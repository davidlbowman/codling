use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub lat: f64,
    pub lon: f64,
}

pub fn import(files: &[&Path]) -> Vec<Point> {
    let mut points = Vec::new();
    for file in files {
        let Ok(text) = fs::read_to_string(file) else { continue }; //~
        for (number, row) in text.lines().enumerate() {
            let mut cells = row.split(',').map(str::trim).map(str::parse::<f64>);
            match (cells.next(), cells.next()) {
                (Some(Ok(lat)), Some(Ok(lon))) => points.push(Point { lat, lon }),
                (lat, lon) => eprintln!("{}:{number}: {lat:?} {lon:?}", file.display()),
            }
        }
    }
    points
}

pub fn export(points: &[Point], target: &Path) -> bool {
    let rows: Vec<String> = points.iter().map(|p| format!("{},{}", p.lat, p.lon)).collect();
    match fs::write(target, rows.join("\n")) {
        Ok(()) => true,
        Err(_) => false, //~
    }
}

pub fn refresh(points: &mut Vec<Point>, file: &Path) {
    if let Ok(text) = fs::read_to_string(file) { //~
        points.truncate(text.lines().count());
    }
}
