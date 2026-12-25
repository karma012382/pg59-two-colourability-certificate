//! Points and lines of PG(5,9) and the public cover of all lines by solids.
//!
//! GF(9) = GF(3)[i]/(i^2 + 1). A digit d in 0..9 stands for d % 3 + (d / 3) i.
//! A vector is written in base 9. A point is the vector whose highest nonzero
//! digit is 1.

use std::sync::LazyLock;

pub const POINTS: usize = 66_430;
pub const LINES: usize = 49_031_983;

/// Vector dimension of a block. The centre U of the cover has dimension D - 2.
pub const D: usize = 4;
/// Points and lines of one block, which is a copy of PG(3,9).
pub const WIDTH: usize = 820;
pub const LOCAL: usize = 7_462;
/// Blocks correspond to the lines of the quotient V/U, again of dimension 4.
pub const BLOCKS: usize = 7_462;
const CENTRE: usize = 81;

fn add(a: usize, b: usize) -> usize {
    (a % 3 + b % 3) % 3 + 3 * ((a / 3 + b / 3) % 3)
}

fn mul(a: usize, b: usize) -> usize {
    let (a0, a1, b0, b1) = (a % 3, a / 3, b % 3, b / 3);
    (a0 * b0 + 2 * a1 * b1) % 3 + 3 * ((a0 * b1 + a1 * b0) % 3)
}

/// The same operations on three digits at once.
struct Tables {
    add: Vec<u16>,
    mul: Vec<u16>,
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let digits = |x: usize| [x % 9, x / 9 % 9, x / 81];
    let join = |d: [usize; 3]| (d[0] + 9 * d[1] + 81 * d[2]) as u16;
    let each = |x: usize, y: usize, f: fn(usize, usize) -> usize| {
        let (a, b) = (digits(x), digits(y));
        join([f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])])
    };
    Tables {
        add: (0..729 * 729)
            .map(|k| each(k / 729, k % 729, add))
            .collect(),
        mul: (0..9 * 729)
            .map(|k| each(k / 729 * 91, k % 729, mul))
            .collect(),
    }
});

/// x + t y for vectors x, y of at most six digits and a scalar t.
pub fn axpy(x: usize, t: usize, y: usize) -> usize {
    let tab = &*TABLES;
    let part = |x: usize, y: usize| tab.add[x * 729 + tab.mul[t * 729 + y] as usize] as usize;
    729 * part(x / 729, y / 729) + part(x % 729, y % 729)
}

/// All points of the projective space of an n-dimensional vector space.
pub fn points(n: u32) -> impl Iterator<Item = usize> {
    (0..n).flat_map(|i| 9usize.pow(i)..2 * 9usize.pow(i))
}

/// All two-dimensional subspaces, each once, by the reduced basis (x, y): the
/// highest digit of x is at i, that of y at j < i, both are 1, and x is 0 at j.
pub fn bases(n: u32) -> impl Iterator<Item = (usize, usize)> {
    (1..n).flat_map(|i| {
        (0..i).flat_map(move |j| {
            let (u, v) = (9usize.pow(i), 9usize.pow(j));
            (u..2 * u)
                .filter(move |x| x / v % 9 == 0)
                .flat_map(move |x| (v..2 * v).map(move |y| (x, y)))
        })
    })
}

/// The ten points of a line: y and x + t y.
pub fn line(x: usize, y: usize) -> [usize; 10] {
    std::array::from_fn(|k| if k == 0 { y } else { axpy(x, k - 1, y) })
}

/// The lines of one block as positions in the list `points(4)`.
pub fn local_lines() -> Vec<[usize; 10]> {
    let mut position = vec![usize::MAX; 9usize.pow(D as u32)];
    for (k, p) in points(D as u32).enumerate() {
        position[p] = k;
    }
    let out: Vec<_> = bases(D as u32)
        .map(|(x, y)| line(x, y).map(|p| position[p]))
        .collect();
    assert_eq!(out.len(), LOCAL);
    out
}

/// The points of the block over the quotient line with basis (x, y), in the
/// order of `points(4)`. The local vector (s, t, u) goes to (s x + t y, u).
pub fn block(x: usize, y: usize) -> impl Iterator<Item = usize> {
    points(D as u32).map(move |p| {
        let (s, t, u) = (p / CENTRE / 9, p / CENTRE % 9, p % CENTRE);
        axpy(axpy(0, s, x), t, y) * CENTRE + u
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field() {
        for a in 0..9 {
            assert_eq!((add(a, 0), mul(a, 1), mul(a, 0)), (a, a, 0));
            assert_eq!((0..9).filter(|&b| add(a, b) == 0).count(), 1);
            assert_eq!(
                (0..9).filter(|&b| mul(a, b) == 1).count(),
                (a != 0) as usize
            );
            for b in 0..9 {
                assert_eq!((add(a, b), mul(a, b)), (add(b, a), mul(b, a)));
                for c in 0..9 {
                    assert_eq!(add(add(a, b), c), add(a, add(b, c)));
                    assert_eq!(mul(mul(a, b), c), mul(a, mul(b, c)));
                    assert_eq!(mul(a, add(b, c)), add(mul(a, b), mul(a, c)));
                }
            }
        }
        for (x, t, y) in [(0, 1, 531_440), (177_147, 5, 59_050), (1, 8, 402_137)] {
            let digit = |v: usize, k: u32| v / 9usize.pow(k) % 9;
            for k in 0..6 {
                assert_eq!(
                    digit(axpy(x, t, y), k),
                    add(digit(x, k), mul(t, digit(y, k)))
                );
            }
        }
    }

    /// Every unordered pair of points lies on exactly one listed line.
    #[test]
    fn pairs_once() {
        let mut index = vec![usize::MAX; 9usize.pow(6)];
        let mut total = 0;
        for (k, p) in points(6).enumerate() {
            index[p] = k;
            total += 1;
        }
        assert_eq!(total, POINTS);
        let row = |a: usize| a * a.saturating_sub(1) / 2;
        const PARTS: usize = 16;
        // Part k marks the pairs whose larger point lies in cut[k]..cut[k + 1].
        let mut cut: Vec<_> = (0..PARTS)
            .map(|k| {
                (0..=POINTS)
                    .find(|&a| row(a) * PARTS >= k * row(POINTS))
                    .unwrap()
            })
            .collect();
        cut.push(POINTS);
        let index = &index;
        let counts: Vec<(usize, usize)> = std::thread::scope(|s| {
            let jobs: Vec<_> = cut
                .windows(2)
                .map(|w| {
                    let (lo, hi) = (w[0], w[1]);
                    s.spawn(move || {
                        let base = row(lo);
                        let mut seen = vec![0u64; (row(hi) - base) / 64 + 1];
                        let (mut lines, mut pairs) = (0, 0);
                        for (x, y) in bases(6) {
                            lines += 1;
                            let p = line(x, y).map(|v| index[v]);
                            for &a in p.iter().filter(|&&a| lo <= a && a < hi) {
                                for &b in p.iter().filter(|&&b| b < a) {
                                    let k = row(a) + b - base;
                                    assert_eq!(seen[k / 64] >> (k % 64) & 1, 0);
                                    seen[k / 64] |= 1 << (k % 64);
                                    pairs += 1;
                                }
                            }
                        }
                        (lines, pairs)
                    })
                })
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        assert!(counts.iter().all(|c| c.0 == LINES));
        let pairs: usize = counts.iter().map(|c| c.1).sum();
        assert_eq!(pairs, POINTS * (POINTS - 1) / 2);
    }

    /// Every local line of every block is a line, and every line occurs.
    #[test]
    fn complete_cover() {
        // Position of a reduced basis in a list of all lines.
        let mut start = [[0usize; 6]; 6];
        let mut total = 0;
        for i in 1..6 {
            for j in 0..i {
                start[i][j] = total;
                total += 9usize.pow((i + j - 1) as u32);
            }
        }
        assert_eq!(total, LINES);
        let top = |v: usize| (0..6).rfind(|&i| v / 9usize.pow(i as u32) != 0).unwrap();
        let local = local_lines();
        let mut seen = vec![0u64; LINES / 64 + 1];
        let (mut blocks, mut distinct, mut multiple) = (0, 0, 0usize);
        for (qx, qy) in bases(4) {
            blocks += 1;
            let row: Vec<_> = block(qx, qy).collect();
            assert_eq!(row.len(), WIDTH);
            for l in &local {
                let p = l.map(|k| row[k]);
                // The least point is y. The other nine must be x + t y, t in GF(9).
                let y = *p.iter().min().unwrap();
                let j = top(y);
                let v = 9usize.pow(j as u32);
                let x = *p.iter().find(|&&z| z != y && z / v % 9 == 0).unwrap();
                let mut scalars = 0;
                for &z in p.iter().filter(|&&z| z != y) {
                    let t = z / v % 9;
                    assert_eq!(z, axpy(x, t, y));
                    scalars |= 1 << t;
                }
                assert_eq!(scalars, 511);
                let i = top(x);
                let u = 9usize.pow(i as u32);
                assert!(i > j && x / u == 1 && y / v == 1);
                let rest = x - u;
                let k = start[i][j] + (rest / (9 * v) * v + rest % v) * v + (y - v);
                if seen[k / 64] >> (k % 64) & 1 == 0 {
                    seen[k / 64] |= 1 << (k % 64);
                    distinct += 1;
                } else {
                    multiple += 1;
                }
            }
        }
        assert_eq!((blocks, distinct), (BLOCKS, LINES));
        assert_eq!(distinct + multiple, BLOCKS * LOCAL);
    }
}
