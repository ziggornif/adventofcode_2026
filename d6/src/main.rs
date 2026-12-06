use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    let lines = input.lines().filter(|l| !l.is_empty());

    for line in lines {
        let (a, b) = line.split_once('-').unwrap();
        let left: u32 = a.parse().unwrap();
        let right = b.split(',');
        for val in right {
            let parsed = val.parse().unwrap();
            graph.entry(left).or_default().push(parsed);
            graph.entry(parsed).or_default().push(left);
        }
    }
    graph
}

fn p1(input: &str) -> u32 {
    let mut graph = parse(input);

    while graph.len() > 1 {
        let to_remove: Vec<u32> = graph
            .iter()
            .filter(|(_, neighbors)| neighbors.len() < 4)
            .map(|(&node, _)| node)
            .collect();

        for key in to_remove {
            if let Some(neighbors) = graph.remove(&key) {
                for n in neighbors {
                    if let Some(list) = graph.get_mut(&n) {
                        list.retain(|&x| x != key);
                    }
                }
            }
        }
    }

    *graph.keys().next().unwrap()
}

fn p2(input: &str) -> u64 {
    let _ = input;
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), 6);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 0);
    }
}
