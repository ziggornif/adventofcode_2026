use std::{alloc::handle_alloc_error, collections::HashMap, hash::Hash};

const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {:?}", p2(INPUT));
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

fn unfold(graph: &HashMap<u32, Vec<u32>>) -> HashMap<u32, (i64, i64)> {
    let mut grid: HashMap<u32, (i64, i64)> = HashMap::new();

    let (&corner, neighbors) = graph
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .unwrap();

    grid.insert(corner, (0, 0));
    grid.insert(neighbors[0], (1, 0));
    grid.insert(neighbors[1], (0, 1));

    let mut current = neighbors[0];
    let mut x = 1;
    let mut y = 1;

    while graph[&current].len() > 2 {
        let next = *graph[&current]
            .iter()
            .find(|n| !grid.contains_key(n) && graph[n].len() < 4)
            .unwrap();
        x += 1;
        grid.insert(next, (x, 0));
        current = next;
    }

    current = neighbors[1];
    while graph[&current].len() > 2 {
        let next = *graph[&current]
            .iter()
            .find(|n| !grid.contains_key(n) && graph[n].len() < 4)
            .unwrap();
        y += 1;
        grid.insert(next, (0, y));
        current = next;
    }

    let n = x + 1;
    let mut by_pos: HashMap<(i64, i64), u32> = grid.iter().map(|(&id, &pos)| (pos, id)).collect();

    for y in 1..n {
        for x in 1..n {
            let up = by_pos[&(x, y - 1)];
            let left = by_pos[&(x - 1, y)];
            let upleft = by_pos[&(x - 1, y - 1)];

            let next = *graph[&up]
                .iter()
                .find(|&&c| c != upleft && graph[&left].contains(&c))
                .unwrap();

            by_pos.insert((x, y), next);
            grid.insert(next, (x, y));
        }
    }

    grid
}

fn locate(input: &str, anchors: [(u32, (i64, i64)); 3], target: u32) -> (i64, i64) {
    let graph = parse(input);
    let grid = unfold(&graph);

    // Les 3 lumières de référence et leurs positions cibles
    let [(id1, pos1), (id2, pos2), (id3, pos3)] = anchors;

    // Déplacements dans ton repère local (depuis la lumière 1)
    let sub = |a: (i64, i64), b: (i64, i64)| (a.0 - b.0, a.1 - b.1);
    let v12 = sub(grid[&id2], grid[&id1]);
    let v13 = sub(grid[&id3], grid[&id1]);

    // Déplacements dans le repère de l'énoncé
    let t12 = sub(pos2, pos1);
    let t13 = sub(pos3, pos1);

    // Les 8 règles possibles
    let rules: [fn((i64, i64)) -> (i64, i64); 8] = [
        |(x, y)| (x, y),
        |(x, y)| (-y, x),
        |(x, y)| (-x, -y),
        |(x, y)| (y, -x),
        |(x, y)| (y, x),
        |(x, y)| (-x, y),
        |(x, y)| (-y, -x),
        |(x, y)| (x, -y),
    ];

    // La bonne règle : celle qui marche pour les deux déplacements
    let rule = rules
        .iter()
        .find(|r| r(v12) == t12 && r(v13) == t13)
        .unwrap();

    // Position de la lumière recherchée
    let d = rule(sub(grid[&target], grid[&id1]));
    (pos1.0 + d.0, pos1.1 + d.1)
}

fn p2(input: &str) -> (i64, i64) {
    locate(input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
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
        assert_eq!(
            locate(EXAMPLE, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
            (12, 22)
        );
    }
}
