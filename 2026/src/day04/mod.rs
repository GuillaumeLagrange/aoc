pub fn part1(input: &str) -> usize {
    let mut count = 0;

    input.lines().for_each(|line| {
        let barcode: Vec<_> = line.bytes().collect();
        let mut cycle_length = barcode.len();

        for c_length in 1..barcode.len() {
            let mut cycle = barcode[0..c_length].to_vec();
            let mut cycle_index = 0;
            let mut found_cycle = true;

            for c in barcode[c_length..].iter() {
                match cycle[cycle_index] {
                    cycle_c if cycle_c == *c || *c == b'?' => {}
                    b'?' => {
                        cycle[cycle_index] = *c;
                    }
                    _ => {
                        found_cycle = false;
                        break;
                    }
                }

                cycle_index += 1;
                if cycle_index == cycle.len() {
                    cycle_index = 0;
                }
            }

            if found_cycle {
                cycle_length = c_length;
                break;
            }
        }

        count += cycle_length;
    });

    count
}

pub fn part2(input: &str) -> usize {
    let barcode: Vec<u8> = input.lines().flat_map(|l| l.trim().bytes()).collect();

    let mut cycle_length = barcode.len();

    for c_length in 1..barcode.len() {
        let mut cycle = barcode[0..c_length].to_vec();
        let mut cycle_index = 0;
        let mut found_cycle = true;

        for c in barcode[c_length..].iter() {
            match cycle[cycle_index] {
                cycle_c if cycle_c == *c || *c == b'?' => {}
                b'?' => {
                    cycle[cycle_index] = *c;
                }
                _ => {
                    found_cycle = false;
                    break;
                }
            }

            cycle_index += 1;
            if cycle_index == cycle.len() {
                cycle_index = 0;
            }
        }

        if found_cycle {
            cycle_length = c_length;
            break;
        }
    }

    cycle_length
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example02.txt")), 7);
        assert_eq!(part1(&aoc::read!("example04.txt")), 7);
        assert_eq!(part1(&aoc::read!("example03.txt")), 3);
        assert_eq!(part1(&aoc::read!("example01.txt")), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example05.txt")), 16);
    }
}
