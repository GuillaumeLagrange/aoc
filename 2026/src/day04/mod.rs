use itertools::Itertools;

const COLORS: [u8; 6] = *b"roygbv";

fn get_min_instructions(
    barcode: &[u8],
    mut instructions: Vec<u8>,
    mut instructions_idx: usize,
) -> usize {
    if barcode.is_empty() {
        return instructions.len();
    }

    let (first, barcode) = barcode.split_first().unwrap();
    match first {
        first if *first == instructions[instructions_idx] => {
            instructions_idx += 1;
            if instructions_idx == instructions.len() {
                instructions_idx = 0;
            }
            get_min_instructions(barcode, instructions, instructions_idx)
        }
        b'?' => COLORS
            .iter()
            .map(|c| {
                let mut potential_barcode = Vec::with_capacity(barcode.len() + 1);
                potential_barcode.push(*c);
                potential_barcode.extend_from_slice(barcode);
                get_min_instructions(&potential_barcode, instructions.clone(), instructions_idx)
            })
            .min()
            .unwrap(),
        _ => {
            instructions.push(*first);
            instructions_idx = 0;
            get_min_instructions(barcode, instructions, instructions_idx)
        }
    }
}

pub fn part1(input: &str) -> usize {
    let mut count = 0;

    input.lines().enumerate().for_each(|(i, line)| {
        let mut bytes = line.bytes();
        let instructions = [bytes.next().unwrap()].to_vec();
        let barcode = bytes.collect_vec();
        let instructions_idx = 0;

        let barcode_count = get_min_instructions(&barcode, instructions, instructions_idx);
        dbg!(i, barcode_count);
        count += barcode_count;
    });

    count
}

// pub fn part1(input: &str) -> usize {
//     let mut count = 0;
//
//     input.lines().enumerate().for_each(|(i, line)| {
//         let mut bytes = line.bytes();
//         let mut sequence = [bytes.next().unwrap()].to_vec();
//         let mut sequence_idx = 0;
//
//         line.bytes().for_each(|c| {
//             let seq_c = sequence[sequence_idx];
//
//             match c {
//                 c if seq_c == c => {
//                     sequence_idx += 1;
//                     if sequence_idx == sequence.len() {
//                         sequence_idx = 0;
//                     }
//                 }
//                 b'?' => {
//                     sequence[sequence_idx] = c;
//                     sequence_idx += 1;
//                     if sequence_idx == sequence.len() {
//                         sequence_idx = 0;
//                     }
//                 }
//                 _ => {
//                     sequence.push(c);
//                     sequence_idx = 0;
//                 }
//             }
//
//             if i == 2 {
//                 dbg!(
//                     c as char,
//                     &sequence.iter().map(|c| *c as char).collect_vec(),
//                     sequence.len()
//                 );
//             }
//         });
//
//         count += sequence.len();
//     });
//
//     count
// }

pub fn part2(_input: &str) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zz_probe() {
        for f in ["example02.txt","example03.txt"] {
            let s = std::fs::read_to_string(format!("src/day04/{f}")).unwrap();
            for l in s.lines() { eprintln!("{l} -> {}", part1(l)); }
            eprintln!("{f} total -> {}", part1(&s));
        }
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example01.txt")), 0);
    }
}
