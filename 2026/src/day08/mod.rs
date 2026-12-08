struct Input {
    seed: Vec<u8>,
    start: usize,
    length: usize,
}

fn parse(input: &str) -> Input {
    let mut lines = input.trim().lines();
    let seed: Vec<_> = lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .bytes()
        .collect();
    let start: usize = lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse()
        .unwrap();
    let length: usize = lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse()
        .unwrap();

    Input {
        seed,
        start,
        length,
    }
}

fn solve(input: Input, start_offset: usize) -> String {
    let Input {
        seed,
        start,
        length,
    } = input;

    let start = start + start_offset;
    let mut password = Vec::with_capacity(length);

    for password_index in 0..length {
        let mut index = start + password_index;

        while index > seed.len() {
            // Find the first n that respects
            // index <= len(S_0) + n(n+1)/2
            let mut n = 1;
            while index > seed.len() + n * (n + 1) / 2 {
                n += 1;
            }

            // We have found n that enforces
            //
            // current_index = seed.len() + i + (n-1)*n/2
            //   => i = index - seed.len() - (n-1)*n/2
            //
            // new_index = 2n - i
            //   => new_index = 2n + seed.len() + (n-1)*n/2 - prev_index

            index = 2 * n + seed.len() + (n - 1) * n / 2 - index;
        }

        password.push(seed[index - 1]);
    }

    password.iter().map(|c| *c as char).collect()
}

pub fn part1(input: &str) -> String {
    solve(parse(input), 0)
}

/// If S_n is the string after N iteration
/// len(S_n) = len(S_0) + n(n+1)/2
/// S_n(i) is
/// - if i <= len(S_n-1), S_n-1[i] <- skip this branch by lowering n, then do it again, until we
///   reach s0 through the second branch
/// - else: S_n-1[2n - i] <- this lowers the n rank much faster than first branch
///
/// Only compute the x characters of the password through all the iterations instead of carrying over the entire, by lowering n enough to only go through the second branch until we reach s_0
/// string
pub fn part2(input: &str) -> String {
    const START_OFFSET: usize = 100000000000000;

    solve(parse(input), START_OFFSET)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example01.txt")), "edebcaac");
    }
}
