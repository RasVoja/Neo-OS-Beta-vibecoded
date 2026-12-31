//! The P-256 curve for LE Secure Connections: a public key of our own and
//! the secret shared with a device. Numbers are four 64-bit words, the
//! lowest first, in Montgomery form modulo the curve's prime. The ladder
//! does the same work whatever the secret is.

type F = [u64; 4];

/// p = 2^256 - 2^224 + 2^192 + 2^96 - 1. (Its lowest word is all ones, so
/// Montgomery's constant is simply 1.)
const P: F = [0xFFFF_FFFF_FFFF_FFFF, 0x0000_0000_FFFF_FFFF, 0, 0xFFFF_FFFF_0000_0001];
/// 2^512 mod p.
const RR: F = [0x0000_0000_0000_0003, 0xFFFF_FFFB_FFFF_FFFF, 0xFFFF_FFFF_FFFF_FFFE, 0x0000_0004_FFFF_FFFD];
const B: F = [0x3BCE_3C3E_27D2_604B, 0x651D_06B0_CC53_B0F6, 0xB3EB_BD55_7698_86BC, 0x5AC6_35D8_AA3A_93E7];
const GX: F = [0xF4A1_3945_D898_C296, 0x7703_7D81_2DEB_33A0, 0xF8BC_E6E5_63A4_40F2, 0x6B17_D1F2_E12C_4247];
const GY: F = [0xCBB6_4068_37BF_51F5, 0x2BCE_3357_6B31_5ECE, 0x8EE7_EB4A_7C0F_9E16, 0x4FE3_42E2_FE1A_7F9B];
/// The order of the group.
const N: F = [0xF3B9_CAC2_FC63_2551, 0xBCE6_FAAD_A717_9E84, 0xFFFF_FFFF_FFFF_FFFF, 0xFFFF_FFFF_0000_0000];

fn sub_raw(a: &F, b: &F) -> (F, u64) {
    let (mut r, mut borrow) = ([0; 4], 0u64);
    for i in 0..4 {
        let t = (a[i] as u128).wrapping_sub(b[i] as u128 + borrow as u128);
        r[i] = t as u64;
        borrow = (t >> 64) as u64 & 1;
    }
    (r, borrow)
}

/// `a` if `pick` is 0, `b` if it is 1, without a branch.
fn choose(a: &F, b: &F, pick: u64) -> F {
    let m = pick.wrapping_neg();
    core::array::from_fn(|i| a[i] ^ (m & (a[i] ^ b[i])))
}

fn add(a: &F, b: &F) -> F {
    let (mut r, mut carry) = ([0; 4], 0u128);
    for i in 0..4 {
        let t = a[i] as u128 + b[i] as u128 + carry;
        r[i] = t as u64;
        carry = t >> 64;
    }
    let (less, borrow) = sub_raw(&r, &P);
    // Take p off if it carried out, or if r was at least p.
    choose(&less, &r, borrow & (1 - carry as u64))
}

fn sub(a: &F, b: &F) -> F {
    let (r, borrow) = sub_raw(a, b);
    let (mut more, mut carry) = ([0; 4], 0u128);
    for i in 0..4 {
        let t = r[i] as u128 + P[i] as u128 + carry;
        more[i] = t as u64;
        carry = t >> 64;
    }
    choose(&r, &more, borrow)
}

fn mul(a: &F, b: &F) -> F {
    let mut t = [0u64; 6];
    for &x in a {
        let mut c = 0u128;
        for j in 0..4 {
            let v = t[j] as u128 + x as u128 * b[j] as u128 + c;
            t[j] = v as u64;
            c = v >> 64;
        }
        let v = t[4] as u128 + c;
        t[4] = v as u64;
        t[5] = (v >> 64) as u64;
        // p's lowest word is -1: the factor that clears t[0] is t[0].
        let m = t[0];
        let mut c = (t[0] as u128 + m as u128 * P[0] as u128) >> 64;
        for j in 1..4 {
            let v = t[j] as u128 + m as u128 * P[j] as u128 + c;
            t[j - 1] = v as u64;
            c = v >> 64;
        }
        let v = t[4] as u128 + c;
        t[3] = v as u64;
        t[4] = t[5] + (v >> 64) as u64;
    }
    let r = [t[0], t[1], t[2], t[3]];
    let (less, borrow) = sub_raw(&r, &P);
    choose(&less, &r, borrow & (1 - t[4]))
}

fn into(a: &F) -> F {
    mul(a, &RR)
}

fn out(a: &F) -> F {
    mul(a, &[1, 0, 0, 0])
}

/// 1/a, as a^(p-2).
fn invert(a: &F) -> F {
    let e = [P[0] - 2, P[1], P[2], P[3]];
    let mut r = into(&[1, 0, 0, 0]);
    for i in (0..256).rev() {
        r = mul(&r, &r);
        if e[i / 64] >> (i % 64) & 1 != 0 {
            r = mul(&r, a);
        }
    }
    r
}

/// A point, X/Z and Y/Z (homogeneous); (0, 1, 0) is infinity.
#[derive(Clone, Copy)]
struct Point {
    x: F,
    y: F,
    z: F,
}

/// Adds two points, whichever they are: the complete formulas for a = -3
/// (Renes, Costello and Batina, 2015, algorithm 4). Doubling, infinity and
/// opposite points need no case of their own.
fn plus(p: &Point, q: &Point, b: &F) -> Point {
    let (mut t0, mut t1, mut t2) = (mul(&p.x, &q.x), mul(&p.y, &q.y), mul(&p.z, &q.z));
    let mut t3 = mul(&add(&p.x, &p.y), &add(&q.x, &q.y));
    t3 = sub(&t3, &add(&t0, &t1));
    let mut t4 = mul(&add(&p.y, &p.z), &add(&q.y, &q.z));
    t4 = sub(&t4, &add(&t1, &t2));
    let mut y3 = mul(&add(&p.x, &p.z), &add(&q.x, &q.z));
    y3 = sub(&y3, &add(&t0, &t2));
    let mut z3 = mul(b, &t2);
    let mut x3 = sub(&y3, &z3);
    x3 = add(&x3, &add(&x3, &x3));
    z3 = sub(&t1, &x3);
    x3 = add(&t1, &x3);
    y3 = mul(b, &y3);
    t2 = add(&t2, &add(&t2, &t2));
    y3 = sub(&sub(&y3, &t2), &t0);
    y3 = add(&y3, &add(&y3, &y3));
    t0 = sub(&add(&t0, &add(&t0, &t0)), &t2);
    t1 = mul(&t4, &y3);
    t2 = mul(&t0, &y3);
    y3 = add(&mul(&x3, &z3), &t2);
    x3 = sub(&mul(&t3, &x3), &t1);
    z3 = add(&mul(&t4, &z3), &mul(&t3, &t0));
    Point { x: x3, y: y3, z: z3 }
}

fn from_bytes(b: &[u8; 32]) -> F {
    core::array::from_fn(|i| {
        let at = 24 - 8 * i;
        let mut w = [0; 8];
        w.copy_from_slice(&b[at..at + 8]);
        u64::from_be_bytes(w)
    })
}

fn to_bytes(f: &F) -> [u8; 32] {
    let mut b = [0; 32];
    for i in 0..4 {
        b[24 - 8 * i..32 - 8 * i].copy_from_slice(&f[i].to_be_bytes());
    }
    b
}

fn less(a: &F, b: &F) -> bool {
    sub_raw(a, b).1 == 1
}

fn times(k: &F, x: &F, y: &F) -> Option<([u8; 32], [u8; 32])> {
    let (one, b) = (into(&[1, 0, 0, 0]), into(&B));
    let p = Point { x: into(x), y: into(y), z: one };
    let mut r = Point { x: [0; 4], y: one, z: [0; 4] };
    for i in (0..256).rev() {
        r = plus(&r, &r, &b);
        let with = plus(&r, &p, &b);
        let bit = k[i / 64] >> (i % 64) & 1;
        r = Point { x: choose(&r.x, &with.x, bit), y: choose(&r.y, &with.y, bit), z: choose(&r.z, &with.z, bit) };
    }
    if out(&r.z) == [0; 4] {
        return None;
    }
    let z = invert(&r.z);
    Some((to_bytes(&out(&mul(&r.x, &z))), to_bytes(&out(&mul(&r.y, &z)))))
}

/// Whether 32 random bytes will do as a secret key: 1 to the order - 1.
pub fn good_secret(k: &[u8; 32]) -> bool {
    let k = from_bytes(k);
    k != [0; 4] && less(&k, &N)
}

/// The public key of a secret, x and y, the most significant byte first.
pub fn public(k: &[u8; 32]) -> Option<([u8; 32], [u8; 32])> {
    times(&from_bytes(k), &GX, &GY)
}

/// The secret shared with the owner of a public key. `None` when the key
/// is not a point of the curve: a device (or somebody between) that sends
/// such a key is after our secret (CVE-2018-5383).
pub fn shared(k: &[u8; 32], x: &[u8; 32], y: &[u8; 32]) -> Option<[u8; 32]> {
    let (x, y) = (from_bytes(x), from_bytes(y));
    if !less(&x, &P) || !less(&y, &P) {
        return None;
    }
    let (mx, my) = (into(&x), into(&y));
    // y^2 = x^3 - 3x + b
    let three = add(&mx, &add(&mx, &mx));
    let right = add(&sub(&mul(&mul(&mx, &mx), &mx), &three), &into(&B));
    if mul(&my, &my) != right {
        return None;
    }
    times(&from_bytes(k), &x, &y).map(|p| p.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> [u8; 32] {
        let b = s.as_bytes();
        let d = |c: u8| (c as char).to_digit(16).unwrap() as u8;
        core::array::from_fn(|i| d(b[2 * i]) << 4 | d(b[2 * i + 1]))
    }

    /// The Core specification's own keys (volume 2, part G, 7.1.2, the
    /// first set) and debug key (volume 3, part H, 2.3.5.6.1).
    #[test]
    fn the_specifications_keys() {
        let a = hex("3f49f6d4a3c55f3874c9b3e3d2103f504aff607beb40b7995899b8a6cd3c1abd");
        let b = hex("55188b3d32f6bb9a900afcfbeed4e72a59cb9ac2f19d7cfb6b4fdd49f47fc5fd");
        let (ax, ay) = public(&a).unwrap();
        let (bx, by) = public(&b).unwrap();
        assert_eq!(ax, hex("20b003d2f297be2c5e2c83a7e9f9a5b9eff49111acf4fddbcc0301480e359de6"));
        assert_eq!(ay, hex("dc809c49652aeb6d63329abf5a52155c766345c28fed3024741c8ed01589d28b"));
        assert_eq!(bx, hex("1ea1f0f01faf1d9609592284f19e4c0047b58afd8615a69f559077b22faaa190"));
        let w = hex("ec0234a357c8ad05341010a60a397d9b99796b13b4f866f1868d34f373bfa698");
        assert_eq!(shared(&a, &bx, &by), Some(w));
        assert_eq!(shared(&b, &ax, &ay), Some(w));
    }

    #[test]
    fn bad_points_are_refused() {
        let (x, mut y) = public(&hex("3f49f6d4a3c55f3874c9b3e3d2103f504aff607beb40b7995899b8a6cd3c1abd")).unwrap();
        y[31] ^= 1;
        assert_eq!(shared(&[7; 32], &x, &y), None);
        assert_eq!(shared(&[7; 32], &x, &[0; 32]), None);
        assert!(!good_secret(&[0; 32]) && !good_secret(&[0xFF; 32]) && good_secret(&[7; 32]));
    }
}
