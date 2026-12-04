use std::{collections::HashSet, error::Error};

const WAYPOINTS: &str = "roygbv";

pub fn solve(input: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let input = input.trim();
    Ok((part_1(input)?, part_2(input)))
}

fn part_1(input: &str) -> Result<usize, Box<dyn Error>> {
    let mut curr: usize = 0;
    let mut steps: usize = 0;

    for c in input.chars() {
        let target = WAYPOINTS
            .find(c)
            .ok_or_else(|| format!("unknown char {c:?}"))?;
        // Branchless alternative using modular arithmetic:
        //
        //     let n = WAYPOINTS.len();
        //     steps += (target + n - curr - 1) % n + 1;
        //
        // `(target + n - curr) % n` is the usual forward distance on a
        // circle, but it gives 0 when target == curr, while a repeat colour
        // here costs a full lap (n). Shifting by one (-1 inside, +1 outside)
        // maps the result into 1..=n instead of 0..n. Adding `n` before
        // subtracting keeps the usize from underflowing.
        if curr >= target {
            steps += (WAYPOINTS.len() - curr) + target;
        } else {
            steps += target - curr;
        }
        curr = target;
    }
    Ok(steps)
}

fn part_2(input: &str) -> usize {
    // Alternative that derives the saving from WAYPOINTS instead of a
    // separate "oygbv" string and the magic 5:
    //
    //     let n = WAYPOINTS.len();
    //     let saving = WAYPOINTS
    //         .char_indices()
    //         .skip(1)
    //         .find(|&(_, wp)| input.contains(wp))
    //         .map_or(0, |(i, _)| n - i);
    //     input.len() * n - saving
    //
    // Every letter costs a full lap of `n`. The only saving comes from the
    // earliest waypoint after `r` that appears anywhere in the input: `o`
    // saves n - 1, `y` saves n - 2, ... `v` saves 1. An input made only of
    // `r`s saves nothing. `input.len()` counts bytes, which equals letters
    // only because `solve` runs `part_1` first and rejects anything that is
    // not an ASCII waypoint.
    let unique_wps: HashSet<char> = input.chars().collect();
    let mut sum = input.len() * 6;
    for (i, wp) in "oygbv".char_indices() {
        if unique_wps.contains(&wp) {
            sum -= 5 - i;
            break;
        }
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_part_1_example() {
        assert_eq!(part_1("obbvb").unwrap(), 16);
        assert_eq!(part_1("vbgyor").unwrap(), 30);
        assert_eq!(part_1("vvvvvv").unwrap(), 35);
    }

    #[test]
    fn solves_part_2_example() {
        assert_eq!(part_2("rybryb"), 32);
        assert_eq!(part_2("vrvbvg"), 33);
        assert_eq!(part_2("groovyyoyo"), 55);
        assert_eq!(part_2("roygbvroygbvroygbv"), 103);
    }
}
