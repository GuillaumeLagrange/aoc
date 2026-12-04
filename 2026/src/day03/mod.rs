use std::cmp;

const SIZE: usize = 141;

fn parse(input: &str) -> ([[u8; SIZE]; SIZE], usize) {
    let mut grid = [[b'!'; SIZE]; SIZE];
    let mut size = 0;

    input.lines().enumerate().for_each(|(j, line)| {
        size += 1;
        line.bytes().enumerate().for_each(|(i, c)| {
            grid[i][j] = c;
        })
    });

    (grid, size)
}

pub fn part1(input: &str) -> u64 {
    let (grid, size) = parse(input);
    let mut square_count = 0;

    for j in 0..(size - 1) {
        for i in 0..(size - 1) {
            if grid[i][j] != b'#' {
                continue;
            }

            let max_square = size - cmp::max(i, j);
            for n in 1..max_square {
                let corners = [(0, n), (n, 0), (n, n)];

                if corners
                    .into_iter()
                    .all(|(di, dj)| grid[i + di][j + dj] == b'#')
                {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}

pub fn part2(input: &str) -> u64 {
    let (grid, size) = parse(input);
    let size = size as isize;
    let mut square_count = 0;

    for j in 0..(size - 1) {
        for i in 0..(size - 1) {
            if grid[i as usize][j as usize] != b'#' {
                continue;
            }

            let max_square = size - cmp::min(i, j);

            for c in 1..max_square {
                for m in 0..c {
                    let n = c - m;
                    let corners: [(isize, isize); 3] =
                        [(m, n), (c, n - m), (n, -m)].map(|(di, dj)| (i + di, j + dj));

                    if !corners
                        .iter()
                        .all(|c| c.0 >= 0 && c.0 < size && c.1 >= 0 && c.1 < size)
                    {
                        continue;
                    }

                    if corners
                        .iter()
                        .copied()
                        .all(|(ci, cj)| grid[ci as usize][cj as usize] == b'#')
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), 1);
        assert_eq!(part1(&aoc::read!("example02.txt")), 1);
        assert_eq!(part1(&aoc::read!("example03.txt")), 2);
        assert_eq!(part1(&aoc::read!("example04.txt")), 2);
        assert_eq!(part1(&aoc::read!("example05.txt")), 5);
        assert_eq!(part1(&aoc::read!("example06.txt")), 30);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example01.txt")), 1);
        assert_eq!(part2(&aoc::read!("example10.txt")), 1);
        assert_eq!(part2(&aoc::read!("example07.txt")), 1);
        assert_eq!(part2(&aoc::read!("example08.txt")), 5);
        assert_eq!(part2(&aoc::read!("example09.txt")), 196);
    }
}
