"""Writes fortress/src/logo64.rs from assets/logo/C-piksel-64.svg: the
64 x 64 pixel logo (variant C) as palette indices for the boot screen.
Index 0 is the backdrop (not drawn). Run: python3 -I assets/logo/tools/make_logo_rs.py"""
import pathlib, re
root = pathlib.Path(__file__).resolve().parents[3]
svg = (root / "assets/logo/C-piksel-64.svg").read_text()
pal = ["#060b17"]
grid = [[0] * 64 for _ in range(64)]
for x, y, w, c in re.findall(r'<rect x="(\d+)" y="(\d+)" width="(\d+)" height="1" fill="(#[0-9a-f]{6})"/>', svg):
    if c not in pal:
        pal.append(c)
    for i in range(int(w)):
        grid[int(y)][int(x) + i] = pal.index(c)
out = ["//! The boot screen's logo (variant C of assets/logo/, 64 x 64 pixels),",
       "//! made by assets/logo/tools/make_logo_rs.py: do not edit by hand.", "",
       "pub const W: usize = 64;", "pub const H: usize = 64;",
       "/// Colours (0x00RRGGBB); index 0 is the backdrop and is not drawn.",
       "pub const PALETTE: [u32; %d] = [%s];" % (len(pal), ", ".join("0x" + c[1:].upper() for c in pal)),
       "#[rustfmt::skip]", "pub const PIXELS: [u8; W * H] = ["]
for row in grid:
    out.append("    " + ",".join(str(v) for v in row) + ",")
out.append("];")
(root / "fortress/src/logo64.rs").write_text("\n".join(out) + "\n")
print(len(pal), "colours")
