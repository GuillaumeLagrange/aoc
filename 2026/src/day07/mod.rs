use helpers::coord_2d::{Vec2, Vec2Ext};
use helpers::linear_systems::rref;
use std::collections::HashMap;

#[derive(Clone)]
enum Location {
    At {
        x: isize,
        y: isize,
    },
    From {
        x: isize,
        y: isize,
        from: String,
    },
    Aligned {
        frst: String,
        scnd: String,
        // Factor to multiply the frst->scnd vector to reach point
        factor: f64,
    },
}

fn parse_v1(input: &str) -> HashMap<String, Location> {
    let mut locations = HashMap::new();
    input.trim().lines().for_each(|line| {
        let words: Vec<_> = line.split(" ").collect();
        let name = words[0].into();

        let location = match words[2] {
            "at" => {
                let (x, y) = words[words.len() - 1].split_once(",").unwrap();
                Location::At {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }
            }
            "between" => Location::Aligned {
                frst: words[3].into(),
                scnd: words[5].into(),
                factor: 0.5,
            },
            _ => {
                let from = words[4].into();
                let (x, y) = words[2].split_once(",").unwrap();
                Location::From {
                    from,
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }
            }
        };
        locations.insert(name, location);
    });

    locations
}

fn resolve(name: &str, locations: &mut HashMap<String, Location>) -> Vec2 {
    let location = locations.get(name).unwrap().clone();

    match location {
        Location::At { x, y } => (x, y),
        Location::Aligned { frst, scnd, factor } => {
            let frst_coords = resolve(&frst, locations);
            let scnd_coords = resolve(&scnd, locations);

            let vector = scnd_coords.sub(frst_coords).scale_f64(factor);
            let coords = frst_coords.add(vector);

            locations.insert(
                name.into(),
                Location::At {
                    x: coords.0,
                    y: coords.1,
                },
            );

            coords
        }
        Location::From { x, y, from } => {
            let from = resolve(&from, locations);

            let coords = from.add((x, y));

            locations.insert(
                name.into(),
                Location::At {
                    x: coords.0,
                    y: coords.1,
                },
            );

            coords
        }
    }
}

pub fn part1(input: &str) -> String {
    let mut locations = parse_v1(input);

    let coords = resolve("SHOVEL", &mut locations);

    coords.to_string()
}

/// Each instruction is a linear equation on the locations, the same for x and y:
/// `N at a` => `N = a`,
/// `N is d from M` => `N - M = d`,
/// `N between M and P` => `2N - M - P = 0`.
pub fn part2(input: &str) -> String {
    let mut name_to_system_index = HashMap::<&str, usize>::new();
    let mut current_name_index = 0;
    struct Equation {
        /// Use `name_to_system_index` to retrieve which column is which
        weights: Vec<(usize, f64)>,
        x: f64,
        y: f64,
    }
    let equations = input
        .trim()
        .lines()
        .map(|line| {
            let words = line.split(" ").collect::<Vec<_>>();

            let name = words[0];
            let name_index = *name_to_system_index.entry(name).or_insert_with(|| {
                let index = current_name_index;
                current_name_index += 1;
                index
            });

            match words[2] {
                "at" => {
                    let (x, y) = words[3].split_once(",").unwrap();

                    Equation {
                        weights: vec![(name_index, 1.0)],
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    }
                }
                "between" => {
                    let frst_name = words[3];
                    let frst_index = *name_to_system_index.entry(frst_name).or_insert_with(|| {
                        let index = current_name_index;
                        current_name_index += 1;
                        index
                    });

                    let scnd_name = words[5];
                    let scnd_index = *name_to_system_index.entry(scnd_name).or_insert_with(|| {
                        let index = current_name_index;
                        current_name_index += 1;
                        index
                    });

                    Equation {
                        weights: vec![(name_index, 2.0), (frst_index, -1.0), (scnd_index, -1.0)],
                        x: 0.0,
                        y: 0.0,
                    }
                }
                _ => {
                    let other_name = words[4];
                    let other_index =
                        *name_to_system_index.entry(other_name).or_insert_with(|| {
                            let index = current_name_index;
                            current_name_index += 1;
                            index
                        });

                    let (x, y) = words[2].split_once(",").unwrap();

                    Equation {
                        weights: vec![(name_index, 1.0), (other_index, -1.0)],
                        x: x.parse().unwrap(),
                        y: y.parse().unwrap(),
                    }
                }
            }
        })
        .collect::<Vec<_>>();

    // Put the equations into the matrix
    let row_size = name_to_system_index.len() + 2; // Room for x and y
    let mut m: Vec<Vec<f64>> = Vec::with_capacity(equations.len());
    for Equation { weights, x, y } in equations {
        let mut row: Vec<f64> = vec![0.0; row_size];
        for (index, weight) in weights {
            row[index] = weight;
        }
        row[row_size - 2] = x;
        row[row_size - 1] = y;

        m.push(row);
    }

    rref(&mut m);

    let x_index = name_to_system_index.get("X").unwrap();
    let x_row = m
        .iter()
        .find(|row| {
            row.iter().take(row_size - 2).enumerate().all(|(i, w)| {
                if i == *x_index {
                    return (w - 1.0).abs() < 1e-9;
                }

                w.abs() < 1e-9
            })
        })
        .unwrap();

    (
        x_row[row_size - 2].round() as isize,
        x_row[row_size - 1].round() as isize,
    )
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), "10185,13797");
    }
}
