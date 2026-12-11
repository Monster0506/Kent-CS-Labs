Assignment 5: Big Integers
TJ Raklovits

Language: Rust 1.93.0 (nightly), edition 2024
Python 3.15.2 is used to check the answers and to compare speed.

Files:

src/main.rs has BigInt, bigint_init, bigint_to_string, bigint_multiply (Karatsuba), the unit tests, and the command line program.

test_multiply.py is the random correctness test against Python's int.

benchmark.py is the speed comparison against Python's int.

report.md is the report.

Commands:

To build: cargo build --release

To run the unit tests: cargo test --release

To check 20,011 multiplications against Python: python test_multiply.py

To run the speed comparison: python benchmark.py

The program can also be run by hand. In multiply mode it reads two hex numbers per line from stdin and prints their product:

echo ab54a98ceb1f0ad2 2 | cargo run --release --quiet -- multiply

In bench mode it times the multiplications in a file of inputs:

cargo run --release --quiet -- bench benchmark_inputs.txt 10000
