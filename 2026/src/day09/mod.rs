use helpers::coord_2d::{BOTTOM, DIRS4, LEFT, PosExt, RIGHT, TOP, Vec2, Vec2Ext};

fn directions_to_symbol(directions: &[Vec2]) -> Option<u8> {
    match directions {
        [TOP, BOTTOM] | [BOTTOM, TOP] => Some(b'|'),
        [LEFT, RIGHT] | [RIGHT, LEFT] => Some(b'-'),
        [BOTTOM, RIGHT] | [RIGHT, BOTTOM] => Some(b'F'),
        [BOTTOM, LEFT] | [LEFT, BOTTOM] => Some(b'7'),
        [TOP, RIGHT] | [RIGHT, TOP] => Some(b'L'),
        [TOP, LEFT] | [LEFT, TOP] => Some(b'J'),
        _ => None,
    }
}

fn symbol_to_directions(c: u8) -> Option<[Vec2; 2]> {
    match c {
        b'|' => Some([TOP, BOTTOM]),
        b'-' => Some([LEFT, RIGHT]),
        b'F' => Some([BOTTOM, RIGHT]),
        b'7' => Some([BOTTOM, LEFT]),
        b'L' => Some([TOP, RIGHT]),
        b'J' => Some([TOP, LEFT]),
        _ => None,
    }
}

// Whether a tile that holds `c` is connected in the `direction`
fn is_connected_to(c: u8, direction: Vec2) -> bool {
    symbol_to_directions(c).is_some_and(|directions| directions.contains(&direction))
}

fn symbol_to_price(c: u8) -> usize {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

const SIZE: usize = 140;
type Grid = [[u8; SIZE]; SIZE];

fn price(grid: &Grid) -> usize {
    grid.iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(move |(j, c)| symbol_to_price(*c) * (1 + i + j * 1_000))
        })
        .sum()
}

pub fn part1(input: &str) -> usize {
    let mut grid: Grid = [[b'#'; SIZE]; SIZE];
    let mut queue: Vec<(usize, usize)> = Vec::new();

    for (i, line) in input.lines().enumerate() {
        for (j, char) in line.bytes().enumerate() {
            grid[i][j] = char;
            if char == b'.' {
                queue.push((i, j));
            }
        }
    }

    while let Some((i, j)) = queue.pop() {
        if grid[i][j] != b'.' {
            continue;
        }

        // Check undamaged neighours to see which connections are sure
        let mut damaged_neighbors = Vec::new();
        let connected_undamaged_neighbors = DIRS4
            .iter()
            .filter_map(|d| {
                (i, j)
                    .step_in(*d, &grid)
                    .and_then(|(ni, nj)| match grid[ni][nj] {
                        b'.' => {
                            damaged_neighbors.push(((ni, nj), *d));
                            None
                        }
                        b'#' => None,
                        n => is_connected_to(n, d.scale(-1)).then_some(*d),
                    })
            })
            .collect::<Vec<_>>();

        let new_symbol = match (connected_undamaged_neighbors.len(), damaged_neighbors.len()) {
            (2, _) => directions_to_symbol(&connected_undamaged_neighbors),
            (1, 1) => {
                directions_to_symbol(&[connected_undamaged_neighbors[0], damaged_neighbors[0].1])
            }
            (0, 2) => directions_to_symbol(&[damaged_neighbors[0].1, damaged_neighbors[1].1]),
            _ => None,
        };

        if let Some(symbol) = new_symbol {
            grid[i][j] = symbol;
            queue.extend(damaged_neighbors.iter().map(|(n, _)| n));
        }
    }

    helpers::coord_2d::print_grid(&grid);
    price(&grid)
}

/// General strategy
/// -  Apply part 1 algorithm
/// -  Make an arbitrary decision on an undecided tile, clone the state and continue to 1. until either
/// - The decision tree is blocked because a loop has formed without all tiles being complete
///   -> Backtrack up the decision tree and continue
/// - The decision tree is blocked becuase a tile cannot have exactly two connections
///   -> Backtrack up the decision tree and continue
/// - The problem is solved when we close a loop and no undecided tile remain
///
/// Notes
/// - Keep track of chain ends by storing an "other end" for the tile that is set only if the tile
///   is the head of a chain, which is moved when connecting a tile -> makes checking for loops O(1)
/// - This chain tracking is part of the state and should be cloned alongside the grid
/// - When having to take a decision, always make it on a tile that is undecided next to a chain end
pub fn part2(_input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), 290521);
        assert_eq!(part1(&aoc::read!("example02.txt")), 1853455);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example01.txt")), 662985);
        assert_eq!(part2(&aoc::read!("example02.txt")), 2663193);
    }
}
