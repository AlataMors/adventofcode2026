use std::collections::HashMap;

const INPUT: &str = include_str!("day02/input.txt");

#[derive(PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn new(ch: char) -> anyhow::Result<Waypoint> {
        Waypoint::try_from(&ch)
    }

    fn distance_to_next(&self, wp: &Waypoint) -> i32 {
        let distance = i32::from(wp) - i32::from(self);
        if distance <= 0 {
            distance + 6
        } else {
            distance
        }
    }
}

impl TryFrom<&char> for Waypoint {
    type Error = anyhow::Error;

    fn try_from(ch: &char) -> anyhow::Result<Self> {
        match ch {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            _ => anyhow::bail!("Invalid waypoint character: {}", ch),
        }
    }
}

impl From<&Waypoint> for i32 {
    fn from(value: &Waypoint) -> Self {
        match value {
            Waypoint::Red => 1,
            Waypoint::Orange => 2,
            Waypoint::Yellow => 3,
            Waypoint::Green => 4,
            Waypoint::Blue => 5,
            Waypoint::Violet => 6,
        }
    }
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> String {
    let mut waypoints = input
        .chars()
        .filter_map(|c| Waypoint::new(c).ok())
        .collect::<Vec<_>>();

    waypoints.insert(0, Waypoint::Red);

    let mut accumulator = 0;

    for pair in waypoints.windows(2) {
        let current = &pair[0];
        let next = &pair[1];
        accumulator += current.distance_to_next(&next);
    }

    accumulator.to_string()
}

fn part2(input: &str) -> String {
    let mut counts = HashMap::new();
    for ch in input.chars() {
        if let Ok(waypoint) = Waypoint::new(ch) {
            *counts.entry(waypoint).or_insert(0) += 1;
        }
    }

    let mut total_distance = counts[&Waypoint::Red] * 6;
    total_distance += (counts[&Waypoint::Orange] - 1) * 6 + 5;
    total_distance += (counts[&Waypoint::Yellow] - 1) * 6 + 5;
    total_distance += (counts[&Waypoint::Green] - 1) * 6 + 5;
    total_distance += (counts[&Waypoint::Blue] - 1) * 6 + 5;
    total_distance += (counts[&Waypoint::Violet] - 1) * 6 + 5;

    total_distance.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [&str; 4] = ["obbvb", "roygbv", "vbgyor", "vvvvvv"];

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE[0]), "16");
        assert_eq!(part1(EXAMPLE[1]), "11");
        assert_eq!(part1(EXAMPLE[2]), "30");
        assert_eq!(part1(EXAMPLE[3]), "35");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), "32");
        assert_eq!(part2("vrvbvg"), "33");
        assert_eq!(part2("groovyyoyo"), "55");
        assert_eq!(part2("roygbvroygbvroygbv"), "103");
    }
}
