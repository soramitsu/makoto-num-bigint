"""Check Makoto arithmetic against Iroha's vendored num-bigint 0.5.1 BigUint."""

import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
WIDTHS = [(0, 0), (0, 1), (1, 0), (1, 1), (2, 2), (16, 5),
          (9, 14), (64, 64), (76, 77), (128, 64), (257, 258)]
COUNT = 72


def rust_rlib(deps):
    for d in sorted(deps.glob("num_bigint-*.d")):
        rlib = deps / f"lib{d.stem}.rlib"
        if rlib.is_file() and "vendor/num-bigint-0.5.1/src/lib.rs" in d.read_text():
            return rlib
    raise ValueError(f"no warm library for vendor/num-bigint-0.5.1 in {deps}")


def driver():
    loops = []
    for lhs, rhs in WIDTHS:
        loops.append(f"""
    {{
        let mut a = [0u8; {lhs}];
        let mut b = [0u8; {rhs}];
        let mut scratch = a;
        let mut i: usize = 0;
        while i < {COUNT} decreases {COUNT} - i {{
            let ok = case(&mut a, &mut b, &mut scratch);
            if !ok {{ print_uint({lhs}); print_str(" x "); print_uint({rhs});
                print_str(" case "); print_uint(i as u64); println(); return 1; }}
            i += 1;
        }}
    }}
""")
    return (HERE / "driver.mkt.in").read_text().replace("CASES", "".join(loops))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kamotsu", type=Path, required=True)
    parser.add_argument("--deps", type=Path, required=True,
                        help="warm Iroha Cargo profile's deps directory")
    args = parser.parse_args()
    deps = args.deps.resolve()
    with tempfile.TemporaryDirectory(prefix="makoto-biguint-") as temp:
        root = Path(temp).resolve()
        oracle = root / "reference"
        subprocess.run(["rustc", "--edition=2024", HERE / "reference.rs",
                        "--extern", f"num_bigint={rust_rlib(deps)}",
                        "-L", f"dependency={deps}", "-o", oracle], check=True)
        stream = b"".join(subprocess.check_output([oracle, str(m), str(n), str(COUNT)])
                          for m, n in WIDTHS)
        (root / "src").mkdir()
        (root / "Kamotsu.toml").write_text(
            '[package]\nname = "biguint_compare"\nversion = "0.1.0"\nedition = "2027"\n'
            '[toolchain]\nmakoto = "0.1.0"\n[capabilities]\nio = true\n[dependencies]\n'
            f'num_bigint = {{ path = {json.dumps(os.path.relpath(HERE.parent, root))} }}\n'
        )
        (root / "src/main.mkt").write_text(driver())
        subprocess.run([args.kamotsu.resolve(), "build"], cwd=root, check=True)
        subprocess.run([root / "target/debug/biguint_compare"], input=stream, check=True)
    print(f"Signed encoding and seven BigUint operations matched vendored Rust on {COUNT * len(WIDTHS)} vectors.")


if __name__ == "__main__":
    main()
