//! Sines, cosines and powers for the decoders' tables, without a maths
//! library: series in `f64`, right to about 15 digits.

use core::f64::consts::PI;

pub fn sin(x: f64) -> f64 {
    // Into -PI..PI, then into -PI/2..PI/2.
    let turns = x / (2.0 * PI);
    let whole = (if turns >= 0.0 { turns + 0.5 } else { turns - 0.5 }) as i64 as f64;
    let mut r = x - whole * 2.0 * PI;
    if r > PI / 2.0 {
        r = PI - r;
    } else if r < -PI / 2.0 {
        r = -PI - r;
    }
    let q = r * r;
    let (mut term, mut sum, mut k) = (r, r, 1.0);
    while k < 13.0 {
        term *= -q / ((2.0 * k) * (2.0 * k + 1.0));
        sum += term;
        k += 1.0;
    }
    sum
}

pub fn cos(x: f64) -> f64 {
    sin(x + PI / 2.0)
}

/// Ten to the power `x` / 20: decibels to a factor.
pub fn db(x: f64) -> f64 {
    let y = x * core::f64::consts::LN_10 / 20.0;
    // Small steps, then squared back.
    let small = y / 64.0;
    let (mut term, mut sum, mut k) = (1.0, 1.0, 1.0);
    while k < 16.0 {
        term *= small / k;
        sum += term;
        k += 1.0;
    }
    for _ in 0..6 {
        sum *= sum;
    }
    sum
}

#[cfg(test)]
mod tests {
    #[test]
    fn as_the_library() {
        for k in -400..400 {
            let x = k as f64 * 0.0371;
            assert!((super::sin(x) - x.sin()).abs() < 1e-12, "{x}");
            assert!((super::cos(x) - x.cos()).abs() < 1e-12, "{x}");
            assert!((super::db(x * 10.0) / 10f64.powf(x / 2.0) - 1.0).abs() < 1e-12);
        }
    }
}
