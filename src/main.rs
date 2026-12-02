mod day_1;

use std::fs::read_to_string;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = read_to_string("input/1-1.txt")?;
    let (ans_p1, ans_p2) = day_1::solve(&input)?;
    println!("P1: {ans_p1}\nP2: {ans_p2}");
    Ok(())
}
