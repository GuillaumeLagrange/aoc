/// Transform into reduced row echelon form (RREF) in place
/// Expects augmented matrix `[A | b]`, the pivots tell how many solutions `A·x = b` has:
///
/// ```text
/// x +  y      = 1        [1  0 -1 | 0]
///      y +  z = 1   ──▶  [0  1  1 | 0]
/// x + 2y +  z = 3        [0  0  0 | 1]    pivot in b column: 0 = 1, no solution
///
/// x +  y +  z = 6        [1  0  0 | 1]
///      y +  z = 5   ──▶  [0  1  0 | 2]
///           z = 3        [0  0  1 | 3]    pivot for every unknown: x = 1, y = 2, z = 3
///
/// x +  y      = 3        [1  0 -1 | -2]
///      y +  z = 5   ──▶  [0  1  1 |  5]
/// x + 2y +  z = 8        [0  0  0 |  0]    z has no pivot: free, x = z - 2, y = 5 - z
/// ```
///
/// Returns the pivot column indices.
pub fn rref(m: &mut [Vec<f64>]) -> Vec<usize> {
    let rows = m.len();
    let cols = m[0].len();
    // Values below this are rounding noise, scaled to the matrix magnitude
    let max_abs = m.iter().flatten().fold(0.0_f64, |acc, x| acc.max(x.abs()));
    let tol = rows.max(cols) as f64 * f64::EPSILON * max_abs;

    let mut pivots = Vec::new();
    // Index below wich the rows have been pivoted
    let mut r = 0;

    for c in 0..cols {
        if r == rows {
            // All rows have a pivot
            break;
        }

        // 1. Pick the row with the largest ||m[i][c]|
        let p = (r..rows)
            .max_by(|&a, &b| m[a][c].abs().total_cmp(&m[b][c].abs()))
            .unwrap();
        if m[p][c].abs() <= tol {
            continue;
        }

        // 2. Move the row into place if needed
        m.swap(r, p);

        // 3. Scale the pivot down to 1
        let pv = m[r][c];
        // Small optimization: colomns before c are 0 by construction
        for x in &mut m[r][c..] {
            *x /= pv;
        }

        // 4. Clear the column c in rows other than the pivot
        let (above, rest) = m.split_at_mut(r);
        let (pivot, below) = rest.split_first_mut().unwrap();
        for row in above.iter_mut().chain(below) {
            let f = row[c];
            if f.abs() <= tol {
                continue;
            }
            for (x, p) in row[c..].iter_mut().zip(&pivot[c..]) {
                *x -= f * p;
            }
        }

        pivots.push(c);
        r += 1;
    }

    pivots
}

pub fn solve(mut a: Vec<Vec<f64>>, b: Vec<f64>) -> Option<Vec<f64>> {
    // 1. Sanity check
    let n = a.len();
    if n == 0 || b.len() != n {
        return None;
    }
    let unknowns = a[0].len();
    for row in a.iter() {
        if row.len() != unknowns {
            return None;
        }
    }

    // 2. Build [A|b] the augmented matrix
    for (row, b_i) in a.iter_mut().zip(b) {
        row.push(b_i);
    }

    // 3. Reduce the augmented matrix
    let pivots = rref(&mut a);

    // 4. Make sure the system is solvable
    if pivots.last() == Some(&unknowns) {
        // A pivot in the b column means a row [0 ... 0 | 1], i.e. 0 = 1
        return None;
    }
    if pivots.len() < unknowns {
        // Non unique solution
        return None;
    }

    // Row i is [0 ... i ... 0 | x_i]
    Some(a.iter().take(unknowns).map(|row| row[unknowns]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len(), "{actual:?} vs {expected:?}");
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-9, "{actual:?} vs {expected:?}");
        }
    }

    #[test]
    fn rref_rank_deficient() {
        // Read as augmented [A | b]:
        //    x + 2y = 3
        //   2x + 4y = 6   (2 × first equation, adds nothing)
        //    x      = 1
        // => x = 1, y = 1
        let mut m = vec![
            vec![1.0, 2.0, 3.0],
            vec![2.0, 4.0, 6.0],
            vec![1.0, 0.0, 1.0],
        ];
        assert_eq!(rref(&mut m), vec![0, 1]);
        assert_close(&m[0], &[1.0, 0.0, 1.0]);
        assert_close(&m[1], &[0.0, 1.0, 1.0]);
        assert_close(&m[2], &[0.0, 0.0, 0.0]);
    }

    #[test]
    fn rref_skips_free_column() {
        // Read as coefficients of a homogeneous system (= 0):
        //   x + 2y     = 0
        //            z = 0
        // y has no pivot: it's free, and x = -2y
        let mut m = vec![vec![1.0, 2.0, 0.0], vec![0.0, 0.0, 1.0]];
        assert_eq!(rref(&mut m), vec![0, 2]);
    }

    #[test]
    fn solve_unique() {
        //   x + y = 3
        //   x - y = 1
        // => x = 2, y = 1
        let x = solve(vec![vec![1.0, 1.0], vec![1.0, -1.0]], vec![3.0, 1.0]);
        assert_close(&x.unwrap(), &[2.0, 1.0]);
    }

    #[test]
    fn solve_needs_row_swap() {
        //       y = 2
        //   x     = 3
        // First pivot is 0, rows must be swapped
        // => x = 3, y = 2
        let x = solve(vec![vec![0.0, 1.0], vec![1.0, 0.0]], vec![2.0, 3.0]);
        assert_close(&x.unwrap(), &[3.0, 2.0]);
    }

    #[test]
    fn solve_inconsistent() {
        //   x + y = 1
        //   x + y = 2
        // Subtracting gives 0 = 1: no solution
        assert_eq!(
            solve(vec![vec![1.0, 1.0], vec![1.0, 1.0]], vec![1.0, 2.0]),
            None
        );
    }

    #[test]
    fn solve_underdetermined() {
        //    x +  y = 1
        //   2x + 2y = 2   (2 × first equation)
        // One equation, two unknowns: infinitely many solutions
        assert_eq!(
            solve(vec![vec![1.0, 1.0], vec![2.0, 2.0]], vec![1.0, 2.0]),
            None
        );
    }

    #[test]
    fn solve_overdetermined_consistent() {
        //   x     = 1
        //       y = 2
        //   x + y = 3     (sum of the first two, redundant)
        // => x = 1, y = 2
        let a = vec![vec![1.0, 0.0], vec![0.0, 1.0], vec![1.0, 1.0]];
        let x = solve(a, vec![1.0, 2.0, 3.0]);
        assert_close(&x.unwrap(), &[1.0, 2.0]);
    }
}
