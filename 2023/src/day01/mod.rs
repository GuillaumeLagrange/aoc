pub fn part1(input: &str) -> u32 {
    input.lines().fold(0, |sum, line| {
        let mut first = None;
        let mut second = None;
        for character in line.chars() {
            if let Some(digit) = character.to_digit(10) {
                if first.is_none() {
                    first = Some(digit)
                } else {
                    second = Some(digit)
                }
            }
        }

        sum + match second {
            Some(digit) => first.unwrap() * 10 + digit,
            None => first.unwrap() * 10 + first.unwrap(),
        }
    })
}

pub fn part2(input: &str) -> u32 {
    let numbers = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ];

    input.lines().fold(0, |sum, line| {
        let first = (0..line.len())
            .find_map(|i| {
                let substring = &line[i..];

                if let Some(digit) = substring.chars().next().unwrap().to_digit(10) {
                    return Some(digit);
                }

                numbers.iter().enumerate().find_map(|(index, number)| {
                    if substring.starts_with(number) {
                        Some(index as u32 + 1)
                    } else {
                        None
                    }
                })
            })
            .unwrap();

        let second = (0..line.len())
            .find_map(|i| {
                let substring = &line[0..line.len() - i];

                if let Some(digit) = substring.chars().next_back().unwrap().to_digit(10) {
                    return Some(digit);
                }

                numbers.iter().enumerate().find_map(|(index, number)| {
                    if substring.ends_with(number) {
                        Some(index as u32 + 1)
                    } else {
                        None
                    }
                })
            })
            .unwrap();

        sum + first * 10 + second
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example1.txt")), 142);
    }

    #[test]
    fn part2_example2() {
        assert_eq!(part2(&aoc::read!("example2.txt")), 281);
    }
}
