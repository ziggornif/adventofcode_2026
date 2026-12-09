const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

fn p1(input: &str) -> String {
    let mut values = input.lines().map(|l| l.split_once(": ").unwrap().1);
    let seed = values.next().unwrap();
    let start: usize = values.next().unwrap().parse().unwrap();
    let length: usize = values.next().unwrap().parse().unwrap();

    let mut i = 1;
    let mut s = seed.to_string();
    while s.len() < start + length {
        let chunk: String = s[i - 1..2 * i - 1].chars().rev().collect();
        s.push_str(&chunk);
        i += 1;
    }

    s[start - 1..start - 1 + length].to_string()
}

fn p2(input: &str) -> u64 {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), "dceacbed".to_string());
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 0);
    }
}
