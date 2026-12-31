//! AES-128 and what Bluetooth pairing makes of it (Core 5.4, volume 3,
//! part H, 2.2). Keys and values go in as the specification writes them:
//! the most significant byte first.

pub type Block = [u8; 16];

const fn xtime(b: u8) -> u8 {
    (b << 1) ^ (if b & 0x80 != 0 { 0x1B } else { 0 })
}

const fn gmul(mut a: u8, mut b: u8) -> u8 {
    let mut r = 0;
    while b != 0 {
        if b & 1 != 0 {
            r ^= a;
        }
        a = xtime(a);
        b >>= 1;
    }
    r
}

/// The S-box, worked out from its definition (FIPS 197, 5.1.1).
const SBOX: [u8; 256] = {
    let mut s = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        // The inverse in GF(2^8) is x^254.
        let x = i as u8;
        let (mut inv, mut p, mut e) = (1u8, x, 254u8);
        while e != 0 {
            if e & 1 != 0 {
                inv = gmul(inv, p);
            }
            p = gmul(p, p);
            e >>= 1;
        }
        s[i] = inv ^ inv.rotate_left(1) ^ inv.rotate_left(2) ^ inv.rotate_left(3) ^ inv.rotate_left(4) ^ 0x63;
        i += 1;
    }
    s
};

/// Encrypts one block.
pub fn aes(key: &Block, block: &Block) -> Block {
    let mut k = *key;
    let mut s = *block;
    let mut rcon = 1u8;
    for i in 0..16 {
        s[i] ^= k[i];
    }
    for round in 1..=10 {
        // SubBytes and ShiftRows in one go.
        let mut t = [0u8; 16];
        for (i, b) in t.iter_mut().enumerate() {
            *b = SBOX[s[(i + 4 * (i % 4)) % 16] as usize];
        }
        if round < 10 {
            for c in t.chunks_mut(4) {
                let all = c[0] ^ c[1] ^ c[2] ^ c[3];
                let first = c[0];
                for i in 0..4 {
                    let next = if i == 3 { first } else { c[i + 1] };
                    c[i] ^= all ^ xtime(c[i] ^ next);
                }
            }
        }
        // The next round key.
        let last = [SBOX[k[13] as usize] ^ rcon, SBOX[k[14] as usize], SBOX[k[15] as usize], SBOX[k[12] as usize]];
        rcon = xtime(rcon);
        for i in 0..4 {
            k[i] ^= last[i];
        }
        for i in 4..16 {
            k[i] ^= k[i - 4];
        }
        for i in 0..16 {
            s[i] = t[i] ^ k[i];
        }
    }
    s
}

/// AES-CMAC (RFC 4493) over the parts of `m` one after another.
pub fn cmac(key: &Block, m: &[&[u8]]) -> Block {
    let double = |b: &Block| {
        let mut r = [0u8; 16];
        for i in 0..16 {
            r[i] = b[i] << 1 | if i < 15 { b[i + 1] >> 7 } else { 0 };
        }
        if b[0] & 0x80 != 0 {
            r[15] ^= 0x87;
        }
        r
    };
    let k1 = double(&aes(key, &[0; 16]));
    let k2 = double(&k1);
    let total: usize = m.iter().map(|p| p.len()).sum();
    let (mut x, mut at, mut seen) = ([0u8; 16], 0, 0);
    for &b in m.iter().flat_map(|p| p.iter()) {
        x[at] ^= b;
        at += 1;
        seen += 1;
        if at == 16 && seen < total {
            x = aes(key, &x);
            at = 0;
        }
    }
    let last = if at == 16 {
        k1
    } else {
        x[at] ^= 0x80;
        k2
    };
    for i in 0..16 {
        x[i] ^= last[i];
    }
    aes(key, &x)
}

fn xor(a: &Block, b: &Block) -> Block {
    core::array::from_fn(|i| a[i] ^ b[i])
}

/// Legacy pairing's confirm value: `preq` and `pres` are the pairing
/// request and response, most significant byte first (the opcode last).
#[allow(clippy::too_many_arguments)]
pub fn c1(k: &Block, r: &Block, pres: &[u8; 7], preq: &[u8; 7], iat: u8, ia: &[u8; 6], rat: u8, ra: &[u8; 6]) -> Block {
    let (mut p1, mut p2) = ([0u8; 16], [0u8; 16]);
    p1[..7].copy_from_slice(pres);
    p1[7..14].copy_from_slice(preq);
    p1[14] = rat;
    p1[15] = iat;
    p2[4..10].copy_from_slice(ia);
    p2[10..].copy_from_slice(ra);
    aes(k, &xor(&aes(k, &xor(r, &p1)), &p2))
}

/// Legacy pairing's short term key.
pub fn s1(k: &Block, r1: &Block, r2: &Block) -> Block {
    let mut r = [0u8; 16];
    r[..8].copy_from_slice(&r1[8..]);
    r[8..].copy_from_slice(&r2[8..]);
    aes(k, &r)
}

/// A resolvable private address's hash of its random part.
pub fn ah(irk: &Block, r: &[u8; 3]) -> [u8; 3] {
    let mut b = [0u8; 16];
    b[13..].copy_from_slice(r);
    let e = aes(irk, &b);
    [e[13], e[14], e[15]]
}

/// Secure Connections' confirm value.
pub fn f4(u: &[u8; 32], v: &[u8; 32], x: &Block, z: u8) -> Block {
    cmac(x, &[u, v, &[z]])
}

/// Secure Connections' keys out of the shared secret: (MacKey, LTK).
/// `a1` and `a2` are the address type and the address.
pub fn f5(w: &[u8; 32], n1: &Block, n2: &Block, a1: &[u8; 7], a2: &[u8; 7]) -> (Block, Block) {
    const SALT: Block =
        [0x6C, 0x88, 0x83, 0x91, 0xAA, 0xF5, 0xA5, 0x38, 0x60, 0x37, 0x0B, 0xDB, 0x5A, 0x60, 0x83, 0xBE];
    let t = cmac(&SALT, &[w]);
    let one = |n: u8| cmac(&t, &[&[n], b"btle", n1, n2, a1, a2, &[1, 0]]);
    (one(0), one(1))
}

/// Secure Connections' check value.
pub fn f6(w: &Block, n1: &Block, n2: &Block, r: &Block, io: &[u8; 3], a1: &[u8; 7], a2: &[u8; 7]) -> Block {
    cmac(w, &[n1, n2, r, io, a1, a2])
}

/// The six digits both sides show in a numeric comparison.
pub fn g2(u: &[u8; 32], v: &[u8; 32], x: &Block, y: &Block) -> u32 {
    let b = cmac(x, &[u, v, y]);
    u32::from_be_bytes([b[12], b[13], b[14], b[15]]) % 1_000_000
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex<const N: usize>(s: &str) -> [u8; N] {
        let b = s.as_bytes();
        let d = |c: u8| (c as char).to_digit(16).unwrap() as u8;
        core::array::from_fn(|i| d(b[2 * i]) << 4 | d(b[2 * i + 1]))
    }

    #[test]
    fn fips_197_and_rfc_4493() {
        let k = hex("000102030405060708090a0b0c0d0e0f");
        assert_eq!(aes(&k, &hex("00112233445566778899aabbccddeeff")), hex("69c4e0d86a7b0430d8cdb78070b4c55a"));
        let k = hex("2b7e151628aed2a6abf7158809cf4f3c");
        assert_eq!(cmac(&k, &[]), hex("bb1d6929e95937287fa37d129b756746"));
        let m: [u8; 40] = hex("6bc1bee22e409f96e93d7e117393172aae2d8a571e03ac9c9eb76fac45af8e5130c81c46a35ce411");
        assert_eq!(cmac(&k, &[&m[..16]]), hex("070a16b46b4d4144f79bdd9dd04a287c"));
        assert_eq!(cmac(&k, &[&m[..7], &m[7..]]), hex("dfa66747de9ae63030ca32611497c827"));
    }

    /// The samples the Core specification prints (volume 3, part H, 2.2
    /// and appendix D).
    #[test]
    fn the_specifications_samples() {
        assert_eq!(
            c1(
                &[0; 16],
                &hex("5783D52156AD6F0E6388274EC6702EE0"),
                &hex("05000800000302"),
                &hex("07071000000101"),
                1,
                &hex("A1A2A3A4A5A6"),
                0,
                &hex("B1B2B3B4B5B6"),
            ),
            hex("1e1e3fef878988ead2a74dc5bef13b86")
        );
        assert_eq!(
            s1(&[0; 16], &hex("000F0E0D0C0B0A091122334455667788"), &hex("010203040506070899AABBCCDDEEFF00")),
            hex("9a1fe1f0e8b0f49b5b4216ae796da062")
        );
        assert_eq!(ah(&hex("ec0234a357c8ad05341010a60a397d9b"), &hex("708194")), hex::<3>("0dfbaa"));
        let u = hex("20b003d2f297be2c5e2c83a7e9f9a5b9eff49111acf4fddbcc0301480e359de6");
        let v = hex("55188b3d32f6bb9a900afcfbeed4e72a59cb9ac2f19d7cfb6b4fdd49f47fc5fd");
        let x = hex("d5cb8454d177733effffb2ec712baeab");
        let y = hex("a6e8e7cc25a75f6e216583f7ff3dc4cf");
        assert_eq!(f4(&u, &v, &x, 0), hex("f2c916f107a9bd1cf1eda1bea974872d"));
        let w = hex("ec0234a357c8ad05341010a60a397d9b99796b13b4f866f1868d34f373bfa698");
        let (a1, a2) = (hex("0056123737bfce"), hex("00a713702dcfc1"));
        let (mac, ltk) = f5(&w, &x, &y, &a1, &a2);
        assert_eq!(ltk, hex("6986791169d7cd23980522b594750a38"));
        assert_eq!(mac, hex("2965f176a1084a02fd3f6a20ce636e20"));
        let r = hex("12a3343bb453bb5408da42d20c2d0fc8");
        assert_eq!(f6(&mac, &x, &y, &r, &hex("010102"), &a1, &a2), hex("e3c473989cd0e8c5d26c0b09da958f61"));
        assert_eq!(g2(&u, &v, &x, &y), 0x2f9ed5ba % 1_000_000);
    }
}
