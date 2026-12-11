use std::collections::BTreeMap;
use std::fmt;
use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;
use std::time::Instant;

const MAX_BITS: usize = 2048;
const LIMB_BITS: usize = u64::BITS as usize;
const LIMB_COUNT: usize = MAX_BITS / LIMB_BITS;
const HEX_DIGITS_PER_LIMB: usize = LIMB_BITS / 4;
const MAX_HEX_DIGITS: usize = MAX_BITS / 4;
const KARATSUBA_THRESHOLD_LIMBS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BigInt {
    limbs: [u64; LIMB_COUNT],
}

#[derive(Debug, PartialEq, Eq)]
pub enum BigIntError {
    EmptyString,
    InvalidDigit(char),
    TooLarge,
}

impl fmt::Display for BigIntError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BigIntError::EmptyString => write!(formatter, "empty hex string"),
            BigIntError::InvalidDigit(digit) => write!(formatter, "invalid hex digit {digit:?}"),
            BigIntError::TooLarge => write!(formatter, "integer exceeds {MAX_BITS} bits"),
        }
    }
}

impl std::error::Error for BigIntError {}

impl BigInt {
    fn significant_limbs(&self) -> &[u64] {
        without_leading_zeros(&self.limbs)
    }
}

fn without_leading_zeros(limbs: &[u64]) -> &[u64] {
    let length = limbs
        .iter()
        .rposition(|&limb| limb != 0)
        .map_or(0, |index| index + 1);
    &limbs[..length]
}

pub fn bigint_init(hex: &str) -> Result<BigInt, BigIntError> {
    if hex.is_empty() {
        return Err(BigIntError::EmptyString);
    }
    if let Some(invalid) = hex.chars().find(|character| !character.is_ascii_hexdigit()) {
        return Err(BigIntError::InvalidDigit(invalid));
    }
    let digits = hex.trim_start_matches('0');
    if digits.len() > MAX_HEX_DIGITS {
        return Err(BigIntError::TooLarge);
    }
    let mut limbs = [0; LIMB_COUNT];
    for (limb, chunk) in limbs
        .iter_mut()
        .zip(digits.as_bytes().rchunks(HEX_DIGITS_PER_LIMB))
    {
        let chunk_text = std::str::from_utf8(chunk).expect("hex digits are ASCII");
        *limb = u64::from_str_radix(chunk_text, 16).expect("hex digits were validated");
    }
    Ok(BigInt { limbs })
}

pub fn bigint_to_string(value: &BigInt) -> String {
    match value.significant_limbs().split_last() {
        None => "0".to_string(),
        Some((most_significant, lower_limbs)) => {
            let mut text = format!("{most_significant:x}");
            for limb in lower_limbs.iter().rev() {
                text.push_str(&format!("{limb:016x}"));
            }
            text
        }
    }
}

pub fn bigint_multiply(left: &BigInt, right: &BigInt) -> Result<BigInt, BigIntError> {
    let left_limbs = left.significant_limbs();
    let right_limbs = right.significant_limbs();
    let mut product_buffer = [0; 2 * LIMB_COUNT];
    let product = &mut product_buffer[..left_limbs.len() + right_limbs.len()];
    karatsuba_multiply(left_limbs, right_limbs, product);
    let (kept, overflow) = product.split_at(product.len().min(LIMB_COUNT));
    if overflow.iter().any(|&limb| limb != 0) {
        return Err(BigIntError::TooLarge);
    }
    let mut limbs = [0; LIMB_COUNT];
    limbs[..kept.len()].copy_from_slice(kept);
    Ok(BigInt { limbs })
}

fn karatsuba_multiply(left: &[u64], right: &[u64], product: &mut [u64]) {
    let shorter_length = left.len().min(right.len());
    if shorter_length <= KARATSUBA_THRESHOLD_LIMBS {
        schoolbook_multiply(left, right, product);
        return;
    }
    let half = shorter_length / 2;
    let (left_low, left_high) = left.split_at(half);
    let (right_low, right_high) = right.split_at(half);

    let (low_product, high_product) = product.split_at_mut(2 * half);
    karatsuba_multiply(left_low, right_low, low_product);
    karatsuba_multiply(left_high, right_high, high_product);

    let mut left_sum_buffer = [0; LIMB_COUNT + 1];
    let mut right_sum_buffer = [0; LIMB_COUNT + 1];
    let left_sum = add_into(left_low, left_high, &mut left_sum_buffer);
    let right_sum = add_into(right_low, right_high, &mut right_sum_buffer);

    let mut middle_buffer = [0; 2 * LIMB_COUNT + 2];
    let middle_product = &mut middle_buffer[..left_sum.len() + right_sum.len()];
    karatsuba_multiply(left_sum, right_sum, middle_product);
    subtract_in_place(middle_product, low_product);
    subtract_in_place(middle_product, high_product);

    add_at_offset(product, middle_product, half);
}

fn schoolbook_multiply(left: &[u64], right: &[u64], product: &mut [u64]) {
    product.fill(0);
    for (left_index, &left_limb) in left.iter().enumerate() {
        let mut carry = 0;
        for (right_index, &right_limb) in right.iter().enumerate() {
            let slot = &mut product[left_index + right_index];
            (*slot, carry) = left_limb.carrying_mul_add(right_limb, *slot, carry);
        }
        product[left_index + right.len()] = carry;
    }
}

fn add_into<'buffer>(
    left: &[u64],
    right: &[u64],
    sum_buffer: &'buffer mut [u64],
) -> &'buffer [u64] {
    let (longer, shorter) = if left.len() >= right.len() {
        (left, right)
    } else {
        (right, left)
    };
    let sum = &mut sum_buffer[..longer.len() + 1];
    sum[..longer.len()].copy_from_slice(longer);
    sum[longer.len()] = 0;
    add_at_offset(sum, shorter, 0);
    sum
}

fn add_at_offset(target: &mut [u64], addend: &[u64], offset: usize) {
    let addend = without_leading_zeros(addend);
    let (overlap, above) = target[offset..].split_at_mut(addend.len());
    let mut carry = false;
    for (target_limb, &addend_limb) in overlap.iter_mut().zip(addend) {
        (*target_limb, carry) = target_limb.carrying_add(addend_limb, carry);
    }
    for target_limb in above.iter_mut() {
        if !carry {
            break;
        }
        (*target_limb, carry) = target_limb.carrying_add(0, carry);
    }
}

fn subtract_in_place(minuend: &mut [u64], subtrahend: &[u64]) {
    let (overlap, above) = minuend.split_at_mut(subtrahend.len());
    let mut borrow = false;
    for (minuend_limb, &subtrahend_limb) in overlap.iter_mut().zip(subtrahend) {
        (*minuend_limb, borrow) = minuend_limb.borrowing_sub(subtrahend_limb, borrow);
    }
    for minuend_limb in above.iter_mut() {
        if !borrow {
            break;
        }
        (*minuend_limb, borrow) = minuend_limb.borrowing_sub(0, borrow);
    }
}

fn run_multiply_lines() -> io::Result<()> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let line = line?;
        let operands: Vec<&str> = line.split_whitespace().collect();
        let [left_hex, right_hex] = operands[..] else {
            writeln!(output, "error: expected two operands")?;
            continue;
        };
        let product = bigint_init(left_hex).and_then(|left| {
            bigint_init(right_hex).and_then(|right| bigint_multiply(&left, &right))
        });
        match product {
            Ok(value) => writeln!(output, "{}", bigint_to_string(&value))?,
            Err(error) => writeln!(output, "error: {error}")?,
        }
    }
    output.flush()
}

fn run_benchmark(input_path: &str, rounds: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut pairs_by_bits: BTreeMap<usize, Vec<(BigInt, BigInt)>> = BTreeMap::new();
    for line in std::fs::read_to_string(input_path)?.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [bits, left_hex, right_hex] = fields[..] else {
            return Err(format!("malformed benchmark line: {line:?}").into());
        };
        let pair = (bigint_init(left_hex)?, bigint_init(right_hex)?);
        pairs_by_bits.entry(bits.parse()?).or_default().push(pair);
    }

    for (bits, pairs) in &pairs_by_bits {
        for (left, right) in pairs {
            black_box(bigint_multiply(black_box(left), black_box(right))?);
        }
        let start = Instant::now();
        for _ in 0..rounds {
            for (left, right) in pairs {
                black_box(bigint_multiply(black_box(left), black_box(right))?);
            }
        }
        let elapsed = start.elapsed();
        let multiplications = rounds * pairs.len();
        let average_nanoseconds = elapsed.as_nanos() as f64 / multiplications as f64;
        println!("{bits} {multiplications} {average_nanoseconds:.2}");
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let argument_texts: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match argument_texts.as_slice() {
        ["multiply"] => run_multiply_lines().map_err(Into::into),
        ["bench", input_path, rounds] => match rounds.parse() {
            Ok(rounds) => run_benchmark(input_path, rounds),
            Err(error) => Err(error.into()),
        },
        _ => {
            eprintln!("usage: bigint multiply < pairs.txt");
            eprintln!("       bigint bench <inputs.txt> <rounds>");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{BuildHasher, BuildHasherDefault};

    fn pseudo_random_limbs(seed: u64, count: usize) -> Vec<u64> {
        let hasher = BuildHasherDefault::<DefaultHasher>::default();
        (0..count as u64)
            .map(|index| hasher.hash_one((seed, index)))
            .collect()
    }

    fn power_of_two(exponent: usize) -> BigInt {
        let mut limbs = [0; LIMB_COUNT];
        limbs[exponent / LIMB_BITS] = 1 << (exponent % LIMB_BITS);
        BigInt { limbs }
    }

    #[test]
    fn assignment_example_round_trips() {
        let value = bigint_init("AB54A98CEB1F0AD2").unwrap();
        let expected_bytes = [0xD2, 0x0A, 0x1F, 0xEB, 0x8C, 0xA9, 0x54, 0xAB];
        assert_eq!(value.limbs[0].to_le_bytes(), expected_bytes);
        assert_eq!(value.limbs[0], 12345678901234567890);
        assert_eq!(bigint_to_string(&value), "ab54a98ceb1f0ad2");
    }

    #[test]
    fn zero_and_leading_zeros() {
        assert_eq!(bigint_to_string(&bigint_init("0").unwrap()), "0");
        assert_eq!(bigint_to_string(&bigint_init("0000").unwrap()), "0");
        assert_eq!(
            bigint_to_string(&bigint_init("000000000000000000001F").unwrap()),
            "1f"
        );
        assert_eq!(
            bigint_to_string(&bigint_init("10000000000000000").unwrap()),
            "10000000000000000"
        );
    }

    #[test]
    fn init_rejects_bad_input() {
        assert_eq!(bigint_init(""), Err(BigIntError::EmptyString));
        assert_eq!(bigint_init("12g4"), Err(BigIntError::InvalidDigit('g')));
        assert_eq!(bigint_init("0x12"), Err(BigIntError::InvalidDigit('x')));
        assert_eq!(bigint_init("+1"), Err(BigIntError::InvalidDigit('+')));
        assert_eq!(bigint_init(" 1"), Err(BigIntError::InvalidDigit(' ')));
    }

    #[test]
    fn init_enforces_2048_bit_limit() {
        let largest = "f".repeat(MAX_HEX_DIGITS);
        assert_eq!(bigint_to_string(&bigint_init(&largest).unwrap()), largest);
        assert!(bigint_init(&format!("000{largest}")).is_ok());
        assert_eq!(
            bigint_init(&format!("1{largest}")),
            Err(BigIntError::TooLarge)
        );
    }

    #[test]
    fn multiply_enforces_2048_bit_limit() {
        let one = bigint_init("1").unwrap();
        let two = bigint_init("2").unwrap();
        let top_bit = power_of_two(MAX_BITS - 1);
        assert_eq!(bigint_multiply(&top_bit, &one), Ok(top_bit));
        assert_eq!(bigint_multiply(&top_bit, &two), Err(BigIntError::TooLarge));
        let half_width = power_of_two(MAX_BITS / 2);
        assert_eq!(
            bigint_multiply(&half_width, &half_width),
            Err(BigIntError::TooLarge)
        );
        let half_width_max = bigint_init(&"f".repeat(MAX_HEX_DIGITS / 2)).unwrap();
        let expected = format!(
            "{}e{}1",
            "f".repeat(MAX_HEX_DIGITS / 2 - 1),
            "0".repeat(MAX_HEX_DIGITS / 2 - 1)
        );
        assert_eq!(
            bigint_to_string(&bigint_multiply(&half_width_max, &half_width_max).unwrap()),
            expected
        );
    }

    #[test]
    fn multiply_by_zero_and_one() {
        let zero = bigint_init("0").unwrap();
        let one = bigint_init("1").unwrap();
        let value = bigint_init(&"9".repeat(300)).unwrap();
        assert_eq!(bigint_multiply(&value, &zero), Ok(zero));
        assert_eq!(bigint_multiply(&zero, &value), Ok(zero));
        assert_eq!(bigint_multiply(&value, &one), Ok(value));
    }

    #[test]
    fn karatsuba_matches_schoolbook() {
        for left_length in 0..=LIMB_COUNT {
            for right_length in 0..=LIMB_COUNT {
                let random_left = pseudo_random_limbs(left_length as u64, left_length);
                let random_right = pseudo_random_limbs(1000 + right_length as u64, right_length);
                let all_ones_left = vec![u64::MAX; left_length];
                let all_ones_right = vec![u64::MAX; right_length];
                for (left, right) in [
                    (&random_left, &random_right),
                    (&all_ones_left, &all_ones_right),
                ] {
                    let mut karatsuba_product = vec![u64::MAX; left_length + right_length];
                    let mut schoolbook_product = vec![0; left_length + right_length];
                    karatsuba_multiply(left, right, &mut karatsuba_product);
                    schoolbook_multiply(left, right, &mut schoolbook_product);
                    assert_eq!(
                        karatsuba_product, schoolbook_product,
                        "lengths {left_length} x {right_length}"
                    );
                }
            }
        }
    }
}
