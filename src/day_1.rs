use std::collections::HashMap;
use std::error::Error;

pub fn solve(input: &str) -> Result<(i32, i32), Box<dyn Error>> {
    let mut ids_count = HashMap::new();
    for line in input.lines() {
        let id: i32 = line.parse()?;
        ids_count
            .entry(id)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let ids_v: Vec<(i32, i32)> = ids_count.into_iter().collect();
    Ok((part_1(&ids_v), part_2(&ids_v)))
}

fn part_1(counts: &[(i32, i32)]) -> i32 {
    let mut counts = counts.to_vec();
    counts.sort_by_key(|i| std::cmp::Reverse(i.1));
    prod_first_three(&counts)
}

fn part_2(counts: &[(i32, i32)]) -> i32 {
    let mut counts = counts.to_vec();
    counts.sort_by_key(|i| i.1);
    prod_first_three(&counts)
}

fn prod_first_three(slice: &[(i32, i32)]) -> i32 {
    slice.iter().take(3).map(|i| i.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_example() {
        let input = r"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";
        assert_eq!(solve(input).unwrap(), (186276, 193050));
    }
}
