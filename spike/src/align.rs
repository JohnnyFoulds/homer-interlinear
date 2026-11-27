//! Needleman-Wunsch over folded Greek word sequences, used for both projection hops (A2).
use crate::greek;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Exact,
    Near,
}

/// One aligned pair (index into a, index into b) with its confidence.
#[derive(Debug, Clone, Copy)]
pub struct Pair {
    pub a: usize,
    pub b: usize,
    pub kind: Kind,
    pub conf: f64,
}

fn near(x: &str, y: &str) -> bool {
    let d = greek::edit_distance(x, y);
    let l = x.chars().count().max(y.chars().count());
    d <= 1 || (l >= 6 && d * 4 <= l)
}

/// Align two sequences of folded forms. Exact matches score 3, near matches 1,
/// gaps -1, other substitutions are not allowed (they become two gaps).
pub fn align(a: &[String], b: &[String]) -> Vec<Pair> {
    let (n, m) = (a.len(), b.len());
    let mut s = vec![vec![0i32; m + 1]; n + 1];
    let mut bt = vec![vec![0u8; m + 1]; n + 1]; // 1 diag, 2 up (gap in b), 3 left
    for i in 1..=n {
        s[i][0] = -(i as i32);
        bt[i][0] = 2;
    }
    for j in 1..=m {
        s[0][j] = -(j as i32);
        bt[0][j] = 3;
    }
    for i in 1..=n {
        for j in 1..=m {
            let diag = if a[i - 1] == b[j - 1] {
                Some(3)
            } else if near(&a[i - 1], &b[j - 1]) {
                Some(1)
            } else {
                None
            };
            let mut best = s[i - 1][j] - 1;
            let mut dir = 2;
            if s[i][j - 1] - 1 > best {
                best = s[i][j - 1] - 1;
                dir = 3;
            }
            if let Some(d) = diag {
                if s[i - 1][j - 1] + d >= best {
                    best = s[i - 1][j - 1] + d;
                    dir = 1;
                }
            }
            s[i][j] = best;
            bt[i][j] = dir;
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        match bt[i][j] {
            1 => {
                let exact = a[i - 1] == b[j - 1];
                out.push(Pair {
                    a: i - 1,
                    b: j - 1,
                    kind: if exact { Kind::Exact } else { Kind::Near },
                    conf: if exact { 1.0 } else { 0.8 },
                });
                i -= 1;
                j -= 1;
            }
            2 => i -= 1,
            _ => j -= 1,
        }
    }
    out.reverse();
    out
}
