use std::collections::HashMap;

const INPUT: &str = include_str!("day01/input.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> String {
    let lines = input.lines();
    let mut counts = HashMap::new();
    for line in lines {
        let num = line.parse::<i32>().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by(|a, b| b.1.cmp(&a.1));

    let top_three = counts
        .into_iter()
        .take(3)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();

    top_three.into_iter().product::<i32>().to_string()
}

fn part2(input: &str) -> String {
    let lines = input.lines();
    let mut counts = HashMap::new();
    for line in lines {
        let num = line.parse::<i32>().unwrap();
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by(|a, b| a.1.cmp(&b.1));

    let top_three = counts
        .into_iter()
        .take(3)
        .map(|(k, _)| k)
        .collect::<Vec<_>>();

    top_three.into_iter().product::<i32>().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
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
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}
