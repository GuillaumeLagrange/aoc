use std::fmt::Display;

pub type Mat = [[isize; 2]; 2];

/// Grid index: `(row, col)`.
pub type Pos = (usize, usize);
/// Signed plane coordinate or direction.
pub type Vec2 = (isize, isize);

pub const TOP: Vec2 = (-1, 0);
pub const RIGHT: Vec2 = (0, 1);
pub const BOTTOM: Vec2 = (1, 0);
pub const LEFT: Vec2 = (0, -1);

/// Top, right, bottom, left assuming indexing of (line, column)
pub const DIRS4: [Vec2; 4] = [TOP, RIGHT, BOTTOM, LEFT];
pub const DIRS8: [Vec2; 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

pub const ROTATIONS: [Mat; 4] = [
    [[1, 0], [0, 1]],   // 0°
    [[0, -1], [1, 0]],  // 90°
    [[-1, 0], [0, -1]], // 180°
    [[0, 1], [-1, 0]],  // 270°
];

pub trait PosExt: Copy {
    /// `None` when the step goes below zero.
    fn step(self, d: Vec2) -> Option<Self>;
    /// `None` when the step leaves `grid`.
    fn step_in<T, R: AsRef<[T]>>(self, d: Vec2, grid: &[R]) -> Option<Self>;

    fn neighbours4<T, R: AsRef<[T]>>(self, grid: &[R]) -> impl Iterator<Item = Self> {
        DIRS4.into_iter().filter_map(move |d| self.step_in(d, grid))
    }

    fn neighbours8<T, R: AsRef<[T]>>(self, grid: &[R]) -> impl Iterator<Item = Self> {
        DIRS8.into_iter().filter_map(move |d| self.step_in(d, grid))
    }
}

impl PosExt for Pos {
    fn step(self, (di, dj): Vec2) -> Option<Self> {
        Some((
            self.0.checked_add_signed(di)?,
            self.1.checked_add_signed(dj)?,
        ))
    }

    fn step_in<T, R: AsRef<[T]>>(self, (di, dj): Vec2, grid: &[R]) -> Option<Self> {
        // Underflow wraps past any slice length, so the `len` checks cover it.
        let i = self.0.wrapping_add_signed(di);
        let j = self.1.wrapping_add_signed(dj);
        (j < grid.get(i)?.as_ref().len()).then_some((i, j))
    }
}

pub trait Vec2Ext: Sized {
    fn add(&self, other: Self) -> Self;
    fn sub(&self, other: Self) -> Self;
    fn scale(&self, scale: isize) -> Self;
    /// Truncates toward zero.
    fn scale_f64(&self, scale: f64) -> Self;
    fn apply(&self, mat: &Mat) -> Self;
    fn to_string(&self) -> String;
}

impl Vec2Ext for Vec2 {
    fn add(&self, other: Self) -> Self {
        (self.0 + other.0, self.1 + other.1)
    }

    fn sub(&self, other: Self) -> Self {
        (self.0 - other.0, self.1 - other.1)
    }

    fn scale(&self, scale: isize) -> Self {
        (self.0 * scale, self.1 * scale)
    }

    fn scale_f64(&self, scale: f64) -> Self {
        (
            (self.0 as f64 * scale) as isize,
            (self.1 as f64 * scale) as isize,
        )
    }

    fn apply(&self, a: &Mat) -> Self {
        let (x, y) = self;
        (a[0][0] * x + a[0][1] * y, a[1][0] * x + a[1][1] * y)
    }

    fn to_string(&self) -> String {
        format!("{},{}", self.0, self.1)
    }
}

pub fn print_grid<R: AsRef<[u8]>>(grid: &[R]) {
    for row in grid {
        for c in row.as_ref() {
            print!("{}", *c as char);
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(it: impl Iterator<Item = Pos>) -> Vec<Pos> {
        let mut v: Vec<_> = it.collect();
        v.sort();
        v
    }

    #[test]
    fn step_below_zero() {
        assert_eq!((0, 1).step((-1, 0)), None);
        assert_eq!((1, 1).step((-1, 1)), Some((0, 2)));
    }

    #[test]
    fn neighbours4_clipped_at_edges() {
        let g = [[0u8; 3]; 3];
        assert_eq!(sorted((0, 0).neighbours4(&g)), [(0, 1), (1, 0)]);
        assert_eq!(sorted((2, 2).neighbours4(&g)), [(1, 2), (2, 1)]);
        assert_eq!(
            sorted((1, 1).neighbours4(&g)),
            [(0, 1), (1, 0), (1, 2), (2, 1)]
        );
    }

    #[test]
    fn neighbours8_clipped_at_edges() {
        let g = [[0u8; 3]; 3];
        assert_eq!(sorted((0, 0).neighbours8(&g)), [(0, 1), (1, 0), (1, 1)]);
        assert_eq!((1, 1).neighbours8(&g).count(), 8);
    }

    #[test]
    fn neighbours_respect_ragged_rows() {
        let g = vec![vec![0u8; 3], vec![0u8; 1]];
        assert_eq!(sorted((0, 1).neighbours4(&g)), [(0, 0), (0, 2)]);
    }

    #[test]
    fn rotations() {
        let got: Vec<Vec2> = ROTATIONS.iter().map(|m| (1, 0).apply(m)).collect();
        assert_eq!(got, [(1, 0), (0, 1), (-1, 0), (0, -1)]);
    }

    #[test]
    fn scale_truncates() {
        assert_eq!((3, -3).scale_f64(0.5), (1, -1));
        assert_eq!((3, -3).scale(2), (6, -6));
    }
}
