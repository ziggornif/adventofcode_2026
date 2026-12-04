const INPUT: &str = include_str!("../input.txt");

fn main() {
    println!("p1: {}", p1(INPUT));
    println!("p2: {}", p2(INPUT));
}

#[derive(Debug)]
struct Point {
    row: usize,
    col: usize,
}

impl Point {
    fn delta(&self, point: &Point) -> (usize, usize) {
        ((self.row - point.row), (self.col - point.col))
    }
}

fn p1(input: &str) -> u64 {
    let lines = input
        .lines()
        .map(|l| l.chars().collect())
        .collect::<Vec<Vec<char>>>();

    let mut squares = 0;

    for i in 0..lines.len() {
        for j in 0..lines[i].len() {
            if lines[i][j] == '#' {
                // recherche sur la même ligne dans les coordonnées suivantes d'un autre #
                for k in j..lines[i].len() {
                    let distance = k - j;
                    if lines[i][k] == '#'
                        && distance > 0
                        && lines.len() - i > distance
                        && lines[i + distance][j] == '#'
                        && lines[i + distance][k] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

fn p2(input: &str) -> u64 {
    let lines = input
        .lines()
        .map(|l| l.chars().collect())
        .collect::<Vec<Vec<char>>>();

    let mut squares = 0;

    for i in 0..lines.len() {
        for j in 0..lines[i].len() {
            if lines[i][j] == '#' {
                let start = Point { row: i, col: j };
                // B dans le quart de plan : même ligne ou en dessous, strictement à droite
                for k in i..lines.len() {
                    for l in j + 1..lines[k].len() {
                        let position = Point { row: k, col: l };
                        let distance = position.delta(&start);
                        if lines[k][l] == '#'
                            && distance.0 <= j
                            && k + distance.1 < lines.len()
                            && lines[i + distance.1][j - distance.0] == '#'
                            && lines[k + distance.1][l - distance.0] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#...#
.....
.....
.....
#...#
";

    const EXAMPLE2: &str = "\
.#..#
.....
.....
.#..#
.....
";

    const EXAMPLE3: &str = "\
.....
.....
.##..
.##..
.....
";

    const EXAMPLE4: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EXAMPLE5: &str = "\
#..#
.##.
.##.
#..#
";

    const EXAMPLE6: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

    const EXAMPLE7: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

    const EXAMPLE8: &str = "\
#####
#####
#####
#####
#####
";

    const EXAMPLE9: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const EXAMPLE10: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    #[test]
    fn p1_example() {
        assert_eq!(p1(EXAMPLE), 1);
        assert_eq!(p1(EXAMPLE2), 1);
        assert_eq!(p1(EXAMPLE3), 1);
        assert_eq!(p1(EXAMPLE4), 1);
        assert_eq!(p1(EXAMPLE5), 2);
        assert_eq!(p1(EXAMPLE6), 2);
        assert_eq!(p1(EXAMPLE7), 5);
        assert_eq!(p1(EXAMPLE8), 30);
    }

    #[test]
    fn p2_example() {
        assert_eq!(p2(EXAMPLE9), 6);
        assert_eq!(p2(EXAMPLE10), 196);
    }
}
