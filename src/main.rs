mod day_1;
mod day_2;
mod day_3;

use std::env;
use std::fs::read_to_string;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: cargo run -- {{day_number}}");
        process::exit(1);
    }
    let day: u32 = args[1].parse()?;
    match day {
        1 => println!("{:?}", day_1::solve(&read_to_string("input/1-1.txt")?)?),
        2 => println!("{:?}", day_2::solve(&read_to_string("input/2-1.txt")?)?),
        3 => println!("{:?}", day_3::solve(&read_to_string("input/3-1.txt")?)),
        _ => {
            eprintln!("Day {day} not found!");
            process::exit(1);
        }
    }
    Ok(())
}
