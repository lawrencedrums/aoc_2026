pub fn solve(input: &str) -> (u32, u32) {
    (part_1(input), part_2(input))
}

fn part_1(input: &str) -> u32 {
    let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let mut squares = 0;
    for (i, row) in map.iter().enumerate() {
        for x in 0..row.len() {
            if row[x] != b'#' {
                continue;
            }
            for y in (x + 1)..row.len() {
                if row[y] == b'#' {
                    let side = y - x;
                    if (i + side) >= map.len() {
                        // bottom would be out of range
                        break;
                    }
                    let bottom = &map[i + side];
                    if bottom[x] == b'#' && bottom[y] == b'#' {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

fn part_2(input: &str) -> u32 {
    let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let mut squares = 0;
    for (r1, row) in map.iter().enumerate() {
        for c1 in 0..row.len() {
            // First point
            if row[c1] != b'#' {
                continue;
            }
            for (r2, _) in map.iter().enumerate() {
                if r1 > r2 {
                    continue;
                }
                for c2 in (c1 + 1)..row.len() {
                    // Second point
                    if map[r2][c2] != b'#' {
                        continue;
                    }
                    let (r1, c1, r2, c2) = (r1 as isize, c1 as isize, r2 as isize, c2 as isize);
                    // Offset from first to second point
                    let dc = c2 - c1;
                    let dr = r2 - r1;
                    // Third point
                    let r3 = r2 + dc;
                    let c3 = c2 - dr;
                    if !is_tree(&map, r3, c3) {
                        continue;
                    }
                    // Forth point
                    let r4 = r1 + dc;
                    let c4 = c1 - dr;
                    if !is_tree(&map, r4, c4) {
                        continue;
                    }
                    squares += 1;
                }
            }
        }
    }
    squares
}

/// Alternative to `part_2`: treat each pair of trees as one diagonal of a
/// square and derive the other diagonal from its midpoint.
fn part_2_diagonals(input: &str) -> u32 {
    let map: Vec<&[u8]> = input.lines().map(|l| l.as_bytes()).collect();
    let mut trees = Vec::new();
    for (r, row) in map.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((r as isize, c as isize));
            }
        }
    }

    let mut squares = 0;
    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for &(r3, c3) in &trees[i + 1..] {
            let (dr, dc) = (r3 - r1, c3 - c1);
            // The other diagonal is half of (dr, dc) rotated 90°, centred on
            // the midpoint. If dr + dc is odd its ends fall between cells, so
            // no grid square has this diagonal.
            if (dr + dc) % 2 != 0 {
                continue;
            }
            // Everything is doubled (P1 + P3 is twice the midpoint) and halved
            // at the end, which stays exact thanks to the parity check above.
            let (r2, c2) = ((r1 + r3 - dc) / 2, (c1 + c3 + dr) / 2);
            let (r4, c4) = ((r1 + r3 + dc) / 2, (c1 + c3 - dr) / 2);
            if is_tree(&map, r2, c2) && is_tree(&map, r4, c4) {
                squares += 1;
            }
        }
    }
    // Every square has two diagonals, and each one is found once.
    squares / 2
}

fn is_tree(map: &[&[u8]], r: isize, c: isize) -> bool {
    let (Ok(r), Ok(c)) = (usize::try_from(r), usize::try_from(c)) else {
        return false;
    };
    map.get(r).and_then(|row| row.get(c)) == Some(&b'#')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_both_example_1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part_1(input), 1);
        assert_eq!(part_2(input), 1);
        assert_eq!(part_2_diagonals(input), 1);
    }

    #[test]
    fn solves_both_example_2() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part_1(input), 1);
        assert_eq!(part_2(input), 5);
        assert_eq!(part_2_diagonals(input), 5);
    }

    #[test]
    fn solves_part_1_example_1() {
        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(part_1(input), 2);
    }

    #[test]
    fn solves_part_1_example_2() {
        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(part_1(input), 2);
    }

    #[test]
    fn solves_part_1_example_3() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part_1(input), 5);
    }

    #[test]
    fn solves_part_2_example_1() {
        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!(part_2(input), 1);
        assert_eq!(part_2_diagonals(input), 1);
    }

    #[test]
    fn solves_part_2_example_2() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(part_2(input), 6);
        assert_eq!(part_2_diagonals(input), 6);
    }

    #[test]
    fn solves_part_2_example_3() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part_2(input), 196);
        assert_eq!(part_2_diagonals(input), 196);
    }
}
