use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

fn parse_input(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(str::trim)
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

fn p1(input: &str) -> i32 {
    let values = parse_input(input);
    // dbg!(&values);

    let mut counts = HashMap::new();
    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut results: Vec<(i32, usize)> = counts.into_iter().collect();
    // dbg!(&results);
    results.sort_by(|a, b| b.1.cmp(&a.1));
    results.iter().take(3).map(|(v, _)| *v).product::<i32>()
}

fn p2(input: &str) -> i32 {
    let values = parse_input(input);
    // dbg!(&values);

    let mut counts = HashMap::new();
    for value in values {
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut results: Vec<(i32, usize)> = counts.into_iter().collect();
    // dbg!(&results);
    results.sort_by(|a, b| a.1.cmp(&b.1));
    // dbg!(&results);
    results.iter().take(3).map(|(v, _)| *v).product::<i32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
    57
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

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), 186276);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 193050);
    }
}
