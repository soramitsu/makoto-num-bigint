//! Stream binary test inputs and results from the Iroha-pinned Rust BigUint.
use std::cmp::Ordering;
use std::io::{self, Write};

use num_bigint::{BigInt, BigUint, Sign};

fn bytes(state: &mut u64, width: usize) -> Vec<u8> {
    (0..width)
        .map(|_| {
            *state ^= *state << 13;
            *state ^= *state >> 7;
            *state ^= *state << 17;
            *state as u8
        })
        .collect()
}

fn assign(stream: &mut Vec<u8>, value: Option<BigUint>, original: &[u8]) {
    let value = value.filter(|n| n.bits() <= original.len() as u64 * 8);
    stream.push(u8::from(value.is_some()));
    if let Some(n) = value {
        let mut result = n.to_bytes_le();
        result.resize(original.len(), 0);
        stream.extend(result);
    } else {
        stream.extend(original);
    }
}

fn main() {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let [lhs_width, rhs_width, count] = args[..] else {
        panic!("expected two widths and a count")
    };
    let mut rng = 20261204 + (lhs_width * 65536 + rhs_width) as u64;
    let mut stream = Vec::new();
    for i in 0..count {
        let mut lhs = bytes(&mut rng, lhs_width);
        let mut rhs = bytes(&mut rng, rhs_width);
        let small = bytes(&mut rng, 3);
        let (mut factor, mut addend, mut divisor) = (small[0], small[1], small[2]);
        match i % 12 {
            0 => {
                lhs.fill(0);
                rhs.fill(0);
                divisor = 0;
            }
            1 => {
                lhs.fill(255);
                rhs.fill(255);
                factor = 255;
                addend = 255;
            }
            2 => {
                lhs.fill(255);
                rhs.fill(0);
                if let Some(b) = rhs.first_mut() {
                    *b = 1;
                }
            }
            3 => {
                lhs.fill(0);
                factor = 0;
            }
            4 => {
                rhs.fill(0);
                divisor = 1;
            }
            5 => {
                lhs[lhs_width / 2..].fill(0);
                rhs[rhs_width / 2..].fill(0);
            }
            6 => {
                rhs.fill(0);
                let n = lhs_width.min(rhs_width);
                rhs[..n].copy_from_slice(&lhs[..n]);
                lhs[n..].fill(0);
            }
            7 => {
                factor = 10;
                addend %= 10;
                divisor = 10;
            }
            8 => {
                factor = 1;
                addend = 0;
                divisor = 255;
            }
            9 => {
                lhs.fill(255);
                if let Some(b) = lhs.last_mut() {
                    *b = 0;
                }
            }
            _ => {}
        }
        // A signed magnitude can have a minimal two's complement one byte wider than its input.
        let signed = BigInt::from_bytes_le(if i % 2 == 0 { Sign::Minus } else { Sign::Plus }, &lhs);
        let wire = signed.to_signed_bytes_le();
        stream.push(u8::from(i % 2 == 0));
        stream.extend((wire.len() as u16).to_le_bytes());
        stream.extend(wire);
        let a = BigUint::from_bytes_le(&lhs);
        let b = BigUint::from_bytes_le(&rhs);
        let order = a.cmp(&b);
        stream.extend(&lhs);
        stream.extend(&rhs);
        stream.extend([factor, addend, divisor]);
        stream.extend((a.bits().div_ceil(8) as u16).to_le_bytes());
        stream.push(match order {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        });
        assign(&mut stream, Some(&a + &b), &lhs);
        assign(&mut stream, (a >= b).then(|| &a - &b), &lhs);
        assign(&mut stream, Some(&a * factor + addend), &lhs);
        // 256 encodes None, distinct from every u8 remainder.
        let rem = if divisor == 0 {
            256
        } else {
            (&a % divisor).to_u32_digits().first().copied().unwrap_or(0) as u16
        };
        stream.extend(rem.to_le_bytes());
        assign(&mut stream, (divisor != 0).then(|| &a / divisor), &lhs);
    }
    io::stdout().lock().write_all(&stream).unwrap();
}
