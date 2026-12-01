pub mod day01;

pub fn run(day: u8, input: &str) {
    match day {
        1 => day01::run(input),
        _ => eprintln!("Day {day:02} not implemented"),
    }
}
