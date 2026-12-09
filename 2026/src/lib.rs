#![cfg_attr(rustfmt, rustfmt_skip)]

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;

pub const DAYS: &[aoc::Day] = &[
    aoc::day!(1, day01),
    aoc::day!(2, day02),
    aoc::day!(3, day03),
    aoc::day!(4, day04),
    aoc::day!(5, day05),
    aoc::day!(6, day06),
    aoc::day!(7, day07),
    aoc::day!(8, day08),
    aoc::day!(9, day09),
];
