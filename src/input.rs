use std::fs;
use std::path::PathBuf;

pub fn read(day: u8) -> String {
    read_file(&format!("day{day:02}.txt"))
}

pub fn read_example(day: u8) -> String {
    read_file(&format!("day{day:02}_example.txt"))
}

pub fn read_lines(day: u8) -> Vec<String> {
    read(day).lines().map(String::from).collect()
}

fn read_file(name: &str) -> String {
    let path = PathBuf::from("inputs").join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}
