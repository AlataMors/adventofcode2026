const INPUT: &str = include_str!("day11/input.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(_input: &str) -> String {
    todo!("Implement Day 11, part 1")
}

fn part2(_input: &str) -> String {
    todo!("Implement Day 11, part 2")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    #[ignore = "Add the example input and expected answer, then implement the solution."]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "");
    }

    #[test]
    #[ignore = "Add the example input and expected answer, then implement the solution."]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "");
    }
}
