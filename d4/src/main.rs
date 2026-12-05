const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

fn calculate(lines: Vec<Vec<char>>) -> u64 {
    let mut total = 0;
    for line in lines {
        for n in 1..=line.len() {
            let mut instructions = vec!['?'; n];
            let mut valid = true;
            for (i, c) in line.iter().enumerate() {
                if *c == '?' {
                    continue;
                }

                let idx = i % n;

                if instructions[idx] == '?' {
                    instructions[idx] = *c;
                } else if instructions[idx] != *c {
                    valid = false;
                    break;
                }
            }

            if valid {
                total += n as u64;
                break;
            }
        }
    }
    total
}

fn p1(input: &str) -> u64 {
    let lines = input
        .lines()
        .map(|l| l.chars().collect())
        .collect::<Vec<Vec<char>>>();

    calculate(lines)
}

fn p2(input: &str) -> u64 {
    let line = input.lines().flat_map(|l| l.chars()).collect::<Vec<char>>();
    calculate([line].to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), 31);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 16);
    }
}
