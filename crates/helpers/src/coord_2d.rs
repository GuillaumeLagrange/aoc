pub type Mat = [[isize; 2]; 2];

pub trait CoordExt {
    fn add(&self, other: Self) -> Self;
    fn sub(&self, other: Self) -> Self;
    fn scale(&self, scale: f64) -> Self;
    fn apply(&self, mat: &Mat) -> Self;
    fn to_string(&self) -> String;
}

pub type Coord = (isize, isize);

impl CoordExt for Coord {
    fn add(&self, other: Self) -> Self {
        (self.0 + other.0, self.1 + other.1)
    }

    fn sub(&self, other: Self) -> Self {
        (self.0 - other.0, self.1 - other.1)
    }

    fn scale(&self, scale: f64) -> Self {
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

pub const CANDIDATES: [Mat; 4] = [
    [[1, 0], [0, 1]],   // 0°
    [[0, -1], [1, 0]],  // 90°
    [[-1, 0], [0, -1]], // 180°
    [[0, 1], [-1, 0]],  // 270°
];
