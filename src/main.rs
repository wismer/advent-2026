use rust_2026::{days, input};
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day: u8 = args
        .get(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);

    let use_example = args.get(2).is_some_and(|s| s == "example");
    let data = if use_example {
        input::read_example(day)
    } else {
        input::read(day)
    };

    days::run(day, &data);
}
