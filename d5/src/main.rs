use std::collections::HashSet;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(s: &str) -> Self {
        let s = s.trim_matches(|c| c == '[' || c == ']');

        match s {
            "bksp" => Button::Bksp,
            "oct" => Button::Oct,
            s if s.starts_with('*') => Button::Mul(s[1..].parse().unwrap()),
            s if s.starts_with('/') => Button::Div(s[1..].parse().unwrap()),
            s if s.contains("->") => {
                let (a, b) = s.split_once("->").unwrap();
                Button::Replace(a.to_string(), b.to_string())
            }
            s => Button::Append(s.to_string()),
        }
    }

    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(a) => format!("{}{}", value, a).parse().unwrap(),
            Button::Mul(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace(a, b) => format!("{value}").replace(a, b).parse().unwrap(),
            Button::Oct => format!("{value:o}").parse().unwrap(),
            Button::Bksp => value / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

fn p1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut reached: HashSet<u64> = HashSet::from([0]);
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &frontier {
            for button in &buttons {
                next.insert(button.apply(value));
            }
        }

        reached.extend(&next);
        frontier = next;
    }

    reached.iter().sum()
}

fn p2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut reached: HashSet<u64> = HashSet::from([0]);
    let mut frontier: HashSet<u64> = HashSet::from([0]);

    while !frontier.is_empty() {
        let mut next = HashSet::new();

        for &value in &frontier {
            for button in &buttons {
                let result = button.apply(value);
                if result <= 9999 && reached.insert(result) {
                    next.insert(result);
                }
            }
        }
        frontier = next;
    }

    reached.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), 4268);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 35332647);
    }
}
