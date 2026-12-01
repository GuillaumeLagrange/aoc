use std::cmp::max;

const MAX_RED: u32 = 12;
const MAX_GREEN: u32 = 13;
const MAX_BLUE: u32 = 14;

pub fn part1(input: &str) -> u32 {
    input.lines().fold(0, |sum, line| {
        let Some((game_id, cubes)) = line.split_once(':') else {
            panic!("Invalid input")
        };

        if cubes.split([';', ',']).map(|s| s.trim()).any(|cube| {
            if let Some((count, color)) = cube.split_once(' ') {
                let count = count.parse::<u32>().unwrap();

                match color {
                    "red" => count > MAX_RED,
                    "green" => count > MAX_GREEN,
                    "blue" => count > MAX_BLUE,
                    _ => panic!("Invalid color"),
                }
            } else {
                panic!("Invalid cube")
            }
        }) {
            sum
        } else {
            sum + game_id.split_once(" ").unwrap().1.parse::<u32>().unwrap()
        }
    })
}

pub fn part2(input: &str) -> u32 {
    #[derive(Debug, Default)]
    struct MaxCubes {
        red: u32,
        green: u32,
        blue: u32,
    }

    input.lines().fold(0, |sum, line| {
        let Some((_game_id, cubes)) = line.split_once(':') else {
            panic!("Invalid input")
        };

        let max_cubes = cubes.split([';', ',']).map(|s| s.trim()).fold(
            MaxCubes::default(),
            |mut max_cubes, cube| {
                if let Some((count, color)) = cube.split_once(' ') {
                    let count = count.parse::<u32>().unwrap();

                    match color {
                        "red" => {
                            max_cubes.red = max(max_cubes.red, count);
                        }
                        "green" => {
                            max_cubes.green = max(max_cubes.green, count);
                        }
                        "blue" => {
                            max_cubes.blue = max(max_cubes.blue, count);
                        }
                        _ => panic!("Invalid color"),
                    }

                    max_cubes
                } else {
                    panic!("Invalid cube")
                }
            },
        );

        sum + max_cubes.red * max_cubes.green * max_cubes.blue
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example1.txt")), 8);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example1.txt")), 2286);
    }
}
