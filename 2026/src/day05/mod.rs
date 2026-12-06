use std::collections::HashSet;

enum Button {
    Append(u32),
    Mult(u32),
    Div(u32),
    Replace { from: u32, to: u32 },
    Oct,
    Bksp,
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .trim()
        .split(" ")
        .map(|button_str| {
            match button_str.len() {
                // [A]
                3 => Button::Append(button_str[1..2].parse().unwrap()),
                // [*A] [/A]
                4 => {
                    if button_str.starts_with("[*") {
                        Button::Mult(button_str[2..3].parse().unwrap())
                    } else {
                        Button::Div(button_str[2..3].parse().unwrap())
                    }
                }
                // [oct]
                5 => Button::Oct,
                // [bksp] [A->B]
                _ => {
                    if button_str.starts_with("[b") {
                        Button::Bksp
                    } else {
                        Button::Replace {
                            from: button_str[1..2].parse().unwrap(),
                            to: button_str[4..5].parse().unwrap(),
                        }
                    }
                }
            }
        })
        .collect()
}

impl Button {
    fn apply(&self, mut screen: u32) -> u32 {
        match self {
            Self::Append(a) => screen * 10 + a,
            Self::Mult(a) => screen * a,
            Self::Div(a) => screen / a,
            Self::Bksp => screen / 10,
            Self::Oct => {
                let mut new_screen = 0;
                let mut pow = 1;

                while screen > 0 {
                    let digit = screen % 8;

                    new_screen += digit * pow;
                    pow *= 10;
                    screen /= 8;
                }

                new_screen
            }
            Self::Replace { from, to } => {
                let mut new_screen = 0;
                let mut pow = 1;

                if screen == *from {
                    return *to;
                }

                while screen > 0 {
                    let mut digit = screen % 10;
                    if digit == *from {
                        digit = *to
                    }
                    new_screen += digit * pow;
                    pow *= 10;
                    screen /= 10;
                }
                new_screen
            }
        }
    }
}

pub fn part1(input: &str) -> u32 {
    let buttons = parse_buttons(input);

    let mut reachable = HashSet::new();

    for i in 0..buttons.len() {
        let mut screen = 0;
        screen = buttons[i].apply(screen);
        reachable.insert(screen);

        for j in 0..buttons.len() {
            let mut screen = 0;
            screen = buttons[i].apply(screen);
            screen = buttons[j].apply(screen);
            reachable.insert(screen);

            for k in 0..buttons.len() {
                let mut screen = 0;
                screen = buttons[i].apply(screen);
                screen = buttons[j].apply(screen);
                screen = buttons[k].apply(screen);
                reachable.insert(screen);
            }
        }
    }

    reachable.into_iter().sum()
}

pub fn part2(input: &str) -> u32 {
    let buttons = parse_buttons(input);

    let mut reachable = HashSet::new();

    let mut queue: Vec<_> = Vec::new();

    for i in 0..buttons.len() {
        queue.push((0, i));
    }

    while let Some((screen, i)) = queue.pop() {
        let new_screen = buttons[i].apply(screen);

        if new_screen >= 10_000 {
            continue;
        }

        if !reachable.insert(new_screen) {
            continue;
        }

        for i in 0..buttons.len() {
            queue.push((new_screen, i));
        }
    }

    reachable.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons() {
        assert_eq!(Button::Oct.apply(9), 11);
        assert_eq!(Button::Oct.apply(16), 20);
        assert_eq!(Button::Oct.apply(3), 3);
        assert_eq!(Button::Oct.apply(64), 100);
        assert_eq!(Button::Oct.apply(65), 101);
        assert_eq!(Button::Oct.apply(72), 110);
        assert_eq!(Button::Oct.apply(75), 113);
        assert_eq!(Button::Replace { from: 0, to: 5 }.apply(0), 5);
        assert_eq!(Button::Replace { from: 0, to: 5 }.apply(50), 55);
        assert_eq!(Button::Replace { from: 0, to: 5 }.apply(6), 6);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example01.txt")), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example01.txt")), 35332647);
    }
}
