# Big integers for Makoto

The Kamotsu package `num_bigint` implements the unsigned magnitude arithmetic used by Iroha's decimal quantities. Its [biguint module](src/biguint.spec.mkt) operates directly on caller-owned little-endian byte buffers. Each operand can have a different width. Leading zero bytes at the high end have no effect on the numeric value, and an empty buffer represents zero.

| Operation | Result |
| --- | --- |
| `significant_len`, `compare` | Significant byte count and numeric ordering |
| `checked_add_assign`, `checked_sub_assign` | Exact sum or nonnegative difference in the left operand |
| `checked_mul_add_small` | Exact product by a single byte plus a single byte |
| `rem_small`, `div_rem_small` | Remainder by a single byte, with optional in-place quotient |

Checked operations preserve every destination byte on overflow, underflow or division by zero. Destination capacity is its byte length. An empty destination can hold the exact result zero. The implementation uses constant auxiliary space.

The `signed_le` module writes the minimal little-endian two’s-complement representation of a signed magnitude, matching `num_bigint::BigInt::to_signed_bytes_le`. It accepts either sign and any operand width. Zero occupies one byte. The checked destination write preserves existing bytes on insufficient capacity.

## Use with Kamotsu

Clone this repository into a directory named `num_bigint` alongside the consuming package and add its path to the consumer manifest.

```toml
[dependencies]
num_bigint = { path = "../num_bigint" }
```

## Check against Rust

Run `kamotsu --package num_bigint test --native` from the sibling checkouts directory to compare interpreter and checked-native behavior.

The differential check uses `BigUint` from Iroha's vendored `num-bigint` 0.5.1 and the Rust compiler used for that checkout. Run the following from an Iroha checkout with a warm Cargo build, supplying the path to this repository and the matching Kamotsu executable.

```sh
python3 "$NUM_BIGINT/conformance/compare.py" --kamotsu "$KAMOTSU" --deps target/debug/deps
```

The check compares every operation and all destination bytes for 792 cases across eleven operand-width pairs, from zero through 258 bytes. It covers long carry and borrow chains, padded and unequal widths, division by zero, capacity failures and deterministically generated inputs.

## License

[Apache License 2.0](LICENSE).
