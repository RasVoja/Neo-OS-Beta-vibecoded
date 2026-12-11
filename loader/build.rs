//! Bakes the SHA-256 sums of Fortress and the boot image into the loader
//! (step 657). scripts/make-secureboot-image.sh sets NEO_FORTRESS_SHA256 and
//! NEO_BOOTFS_SHA256 before it builds and signs the loader, so the signature
//! over the loader also covers what it starts. Without them the loader
//! starts anything (and says so).
use std::{env, fs, path::Path};

fn hex32(name: &str) -> String {
    println!("cargo:rerun-if-env-changed={}", name);
    match env::var(name) {
        Ok(v) if v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()) => {
            let bytes: Vec<String> = (0..32).map(|i| format!("0x{}", &v[2 * i..2 * i + 2])).collect();
            format!("Some([{}])", bytes.join(", "))
        }
        _ => "None".into(),
    }
}

fn main() {
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("sums.rs");
    let text = format!(
        "/// SHA-256 of boot/fortress, from the build (step 657).\npub const FORTRESS: Option<[u8; 32]> = {};\n/// SHA-256 of boot/bootfs.tar, from the build (step 657).\npub const BOOTFS: Option<[u8; 32]> = {};\n",
        hex32("NEO_FORTRESS_SHA256"),
        hex32("NEO_BOOTFS_SHA256")
    );
    fs::write(out, text).unwrap();
}
