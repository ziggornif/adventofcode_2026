const INPUT: &str = include_str!("../input.txt");
const COLORS: &str = "roygbv";
const SORT_ORDER: &str = "rvbgyo";

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

fn calculate_distance(program: impl IntoIterator<Item = char>) -> usize {
    let mut current = 0;
    let mut distance = 0;

    for c in program {
        let target = COLORS.find(c).unwrap();
        distance += (target + 6 - current - 1) % 6 + 1;
        current = target;
    }
    distance
}

fn p1(input: &str) -> usize {
    calculate_distance(input.chars().filter(|c| !c.is_whitespace()))
}

fn p2(input: &str) -> usize {
    let mut sorted_program = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<Vec<char>>();
    sorted_program.sort_by_key(|k| SORT_ORDER.find(*k).unwrap());

    calculate_distance(sorted_program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p1_example() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv"), 35);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2("vrvbvg"), 33);
        assert_eq!(p2("groovyyoyo"), 55);
        assert_eq!(p2("roygbvroygbvroygbv"), 103);
    }
}
