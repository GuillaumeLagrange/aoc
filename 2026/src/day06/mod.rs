use helpers::coord_2d::Coord;
use helpers::coord_2d::CoordExt;
use helpers::coord_2d::Mat;
use std::{
    cmp::max,
    collections::{HashMap, HashSet, VecDeque},
};

#[derive(Debug)]
struct Node {
    id: u32,
    neighbours: Vec<u32>,
    coordinates: Option<Coord>,
}

type Graph = HashMap<u32, Node>;

fn parse_graph(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();
    input.lines().for_each(|line| {
        let (node, neighbours) = line.split_once("-").unwrap();
        let node: u32 = node.parse().unwrap();
        let neighbours: Vec<u32> = neighbours.split(",").map(|n| n.parse().unwrap()).collect();

        {
            let node = graph.entry(node).or_insert_with(|| Node {
                id: node,
                neighbours: Vec::new(),
                coordinates: None,
            });

            node.neighbours.extend_from_slice(&neighbours);
        }

        for neighbour in neighbours {
            let neighbour = graph.entry(neighbour).or_insert_with(|| Node {
                id: neighbour,

                neighbours: Vec::new(),
                coordinates: None,
            });

            neighbour.neighbours.push(node);
        }
    });

    graph
}

// Find a corder, associate coordinates (0, 0), (1, 0) and (0, 1)
// Do a BFS
// Two possibilities:
// - One neighbour has coordinates, either (i, 0) or (0,j), take (i+1, 0) or (0, j+1) as coordinate
// - Two neighbours have coordinates take (max(i1, i2), max(j1, j2))
pub fn part1(input: &str) -> u32 {
    let mut graph = parse_graph(input);
    let size = f64::sqrt(graph.keys().len() as f64) as isize;
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    let first_corner = graph
        .values_mut()
        .find_map(|n| (n.neighbours.len() == 2).then_some(n.id))
        .unwrap();

    let first_corner_neighbours = {
        visited.insert(first_corner);
        let first_corner = graph.get_mut(&first_corner).unwrap();
        visited.insert(first_corner.neighbours[0]);
        visited.insert(first_corner.neighbours[1]);
        first_corner.coordinates = Some((0, 0));
        first_corner.neighbours.clone()
    };

    {
        let first_neighbour = graph.get_mut(&first_corner_neighbours[0]).unwrap();
        first_neighbour.coordinates = Some((1, 0));
        queue.extend(first_neighbour.neighbours.clone());
    }
    {
        let second_neighbour = graph.get_mut(&first_corner_neighbours[1]).unwrap();
        second_neighbour.coordinates = Some((0, 1));
        queue.extend(second_neighbour.neighbours.clone());
    }

    while let Some(node_idx) = queue.pop_front() {
        if !visited.insert(node_idx) {
            continue;
        }

        let neighbours_with_coords = graph
            .get(&node_idx)
            .unwrap()
            .neighbours
            .clone()
            .into_iter()
            .filter(|n| graph.get(n).unwrap().coordinates.is_some())
            .collect::<Vec<_>>();

        let coords = match &neighbours_with_coords.as_slice() {
            [only_neighbour] => match graph.get(only_neighbour).unwrap().coordinates {
                Some((i, 0)) => (i + 1, 0),
                Some((0, j)) => (0, j + 1),
                _ => panic!("unexpected"),
            },
            [frst_neighbour, scnd_neighbour] => {
                let frst_coords = graph.get(frst_neighbour).unwrap().coordinates.unwrap();
                let scnd_coords = graph.get(scnd_neighbour).unwrap().coordinates.unwrap();

                (
                    max(frst_coords.0, scnd_coords.0),
                    max(frst_coords.1, scnd_coords.1),
                )
            }
            _ => panic!("unexpected"),
        };

        if coords == (size / 2, size / 2) {
            return node_idx;
        }

        let node = graph.get_mut(&node_idx).unwrap();
        node.coordinates = Some(coords);

        queue.extend(node.neighbours.clone());
    }

    panic!();
}

pub fn part2(input: &str) -> String {
    let mut graph = parse_graph(input);
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();

    let first_corner = graph
        .values_mut()
        .find_map(|n| (n.neighbours.len() == 2).then_some(n.id))
        .unwrap();

    let first_corner_neighbours = {
        visited.insert(first_corner);
        let first_corner = graph.get_mut(&first_corner).unwrap();
        visited.insert(first_corner.neighbours[0]);
        visited.insert(first_corner.neighbours[1]);
        first_corner.coordinates = Some((0, 0));
        first_corner.neighbours.clone()
    };

    {
        let first_neighbour = graph.get_mut(&first_corner_neighbours[0]).unwrap();
        first_neighbour.coordinates = Some((1, 0));
        queue.extend(first_neighbour.neighbours.clone());
    }
    {
        let second_neighbour = graph.get_mut(&first_corner_neighbours[1]).unwrap();
        second_neighbour.coordinates = Some((0, 1));
        queue.extend(second_neighbour.neighbours.clone());
    }

    while let Some(node_idx) = queue.pop_front() {
        if !visited.insert(node_idx) {
            continue;
        }

        let neighbours_with_coords = graph
            .get(&node_idx)
            .unwrap()
            .neighbours
            .clone()
            .into_iter()
            .filter(|n| graph.get(n).unwrap().coordinates.is_some())
            .collect::<Vec<_>>();

        let coords = match &neighbours_with_coords.as_slice() {
            [only_neighbour] => match graph.get(only_neighbour).unwrap().coordinates {
                Some((i, 0)) => (i + 1, 0),
                Some((0, j)) => (0, j + 1),
                _ => panic!("unexpected"),
            },
            [frst_neighbour, scnd_neighbour] => {
                let frst_coords = graph.get(frst_neighbour).unwrap().coordinates.unwrap();
                let scnd_coords = graph.get(scnd_neighbour).unwrap().coordinates.unwrap();

                (
                    max(frst_coords.0, scnd_coords.0),
                    max(frst_coords.1, scnd_coords.1),
                )
            }
            _ => panic!("unexpected"),
        };

        let node = graph.get_mut(&node_idx).unwrap();
        node.coordinates = Some(coords);

        queue.extend(node.neighbours.clone());
    }

    let p1 = graph.get(&1).unwrap().coordinates.unwrap();
    let p2 = graph.get(&2).unwrap().coordinates.unwrap();
    let p3 = graph.get(&3).unwrap().coordinates.unwrap();

    // Fixed points
    let new_p1 = (47, 30);
    let new_p2 = (29, 59);
    let new_p3 = (56, 35);

    // p' = A*p + t
    // A is the rotation matrix, one of eight since we assume the shape stays the same
    // t is the translation
    const CANDIDATES: [Mat; 8] = [
        // rotations (det +1)
        [[1, 0], [0, 1]],   // 0°
        [[0, -1], [1, 0]],  // 90°
        [[-1, 0], [0, -1]], // 180°
        [[0, 1], [-1, 0]],  // 270°
        // reflections (det -1)
        [[-1, 0], [0, 1]],  // flip x
        [[1, 0], [0, -1]],  // flip y
        [[0, 1], [1, 0]],   // swap x/y
        [[0, -1], [-1, 0]], // anti-diagonal
    ];

    let a = CANDIDATES
        .iter()
        .find(|a| {
            new_p2.sub(new_p1) == p2.sub(p1).apply(a) && new_p3.sub(new_p1) == p3.sub(p1).apply(a)
        })
        .unwrap();

    let t = new_p1.sub(p1.apply(a));

    let coords = graph.get(&2026).unwrap().coordinates.unwrap();
    let coords = (coords.0 as isize, coords.1 as isize);

    let new_coords = coords.apply(a).add(t);

    format!("{},{}", new_coords.0, new_coords.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), 6);
    }

    // Part 2's example is annoying to manage in the code, no test here
}
