use std::collections::HashMap;

use crate::Location::{At, Between, Offset};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {:#?}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

#[derive(Debug)]
enum Location {
    At(i64, i64),
    Offset(i64, i64, String),
    Between(String, String),
}

impl Location {
    fn parse(s: &str) -> (String, Self) {
        if s.contains(" is at ") {
            let (key, coords) = s.split_once(" is at ").unwrap();
            let (x, y) = coords.split_once(",").unwrap();
            (
                key.to_string(),
                Location::At(x.parse().unwrap(), y.parse().unwrap()),
            )
        } else if s.contains(" is between ") {
            let (a, rest) = s.split_once(" is between ").unwrap();
            let (b, c) = rest.split_once(" and ").unwrap();
            (
                a.to_string(),
                Location::Between(b.to_string(), c.to_string()),
            )
        } else if s.contains(" from ") {
            let (a, rest) = s.split_once(" is ").unwrap();
            let (coords, b) = rest.split_once(" from ").unwrap();
            let (x, y) = coords.split_once(",").unwrap();
            (
                a.to_string(),
                Location::Offset(x.parse().unwrap(), y.parse().unwrap(), b.to_string()),
            )
        } else {
            panic!("uncaught pattern");
        }
    }
}

fn resolve(
    name: &str,
    map: &HashMap<String, Location>,
    cache: &mut HashMap<String, (i64, i64)>,
) -> Option<(i64, i64)> {
    if let Some(&pos) = cache.get(name) {
        return Some(pos);
    }

    let pos = match map.get(name)? {
        At(x, y) => (*x, *y),
        Offset(offx, offy, b) => {
            let (bx, by) = resolve(&b, map, cache)?;
            (bx + offx, by + offy)
        }
        Between(b, c) => {
            let (bx, by) = resolve(&b, map, cache)?;
            let (cx, cy) = resolve(&c, map, cache)?;
            ((cx + bx) / 2, (cy + by) / 2)
        }
    };
    cache.insert(name.to_string(), pos);
    Some(pos)
}

fn p1(input: &str) -> (i64, i64) {
    let map: HashMap<String, Location> = input.lines().map(Location::parse).collect();
    let mut cache = HashMap::new();
    resolve("SHOVEL", &map, &mut cache).unwrap()
}

fn p2(input: &str) -> u64 {
    let map: HashMap<String, Location> = input.lines().map(Location::parse).collect();
    let mut cache = HashMap::new();

    for (key, _) in map.iter() {
        resolve(key, &map, &mut cache);
    }

    println!("foo {:?}", resolve("X", &map, &mut cache));

    //     println!(
    //         "p0 min {:?} max {:?}",
    //         cache.values().map(|p| p.0).min().unwrap(),
    //         cache.values().map(|p| p.0).max().unwrap()
    //     );
    //
    //     let min_x = cache.values().map(|p| p.0).min().unwrap();
    //     let max_x = cache.values().map(|p| p.0).max().unwrap();
    //     let min_y = cache.values().map(|p| p.1).min().unwrap();
    //     let max_y = cache.values().map(|p| p.1).max().unwrap();
    //     let scale_x = 50;
    //     let scale_y = 100;
    //     let width = ((max_x - min_x) / scale_x + 1) as usize;
    //     let height = ((max_y - min_y) / scale_y + 1) as usize;
    //     let mut canvas = vec![vec!['.'; width]; height];
    //     for &(x, y) in cache.values() {
    //         let col = ((x - min_x) / scale_x) as usize;
    //         let row = ((y - min_y) / scale_y) as usize;
    //         canvas[row][col] = '#';
    //     }
    //
    //     for line in canvas {
    //         println!("{}", line.iter().collect::<String>());
    //     }

    //     println!(
    //         "p1 min {:?} max {:?}",
    //         cache.values().map(|p| p.1).min().unwrap(),
    //         cache.values().map(|p| p.1).max().unwrap()
    //     );
    //
    //     let mut canvas = vec![vec!['.'; width]; height];

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), (10185, 13797));
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE), 0);
    }
}
