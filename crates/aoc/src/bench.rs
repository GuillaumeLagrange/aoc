pub use criterion;
use criterion::Criterion;

use crate::Day;

/// Benches both parts of every day whose input has been fetched.
pub fn bench_days(c: &mut Criterion, days: &[Day]) {
    for day in days {
        let Ok(input) = std::fs::read_to_string(day.input) else {
            continue;
        };
        let mut group = c.benchmark_group(format!("day{:02}", day.number));
        group.bench_function("part1", |b| b.iter(|| (day.bench_part1)(&input)));
        group.bench_function("part2", |b| b.iter(|| (day.bench_part2)(&input)));
        group.finish();
    }
}

/// Criterion `main` for a year crate: `aoc::bench_main!(aoc24::DAYS);` in `benches/days.rs`.
#[macro_export]
macro_rules! bench_main {
    ($days:expr) => {
        fn days(c: &mut $crate::bench::criterion::Criterion) {
            $crate::bench::bench_days(c, $days);
        }
        $crate::bench::criterion::criterion_group!(benches, days);
        $crate::bench::criterion::criterion_main!(benches);
    };
}
