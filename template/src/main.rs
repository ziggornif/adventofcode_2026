const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

fn p1(input: &str) -> u64 {
    let _ = input;
    0
}

fn p2(input: &str) -> u64 {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), 0);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 0);
    }
}
