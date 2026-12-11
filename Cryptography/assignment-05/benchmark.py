import platform
import random
import subprocess
import sys
import timeit

OPERAND_BITS = [256, 512, 1024]
PAIRS_PER_SIZE = 100
ROUNDS = 10000
SEED = 5
INPUT_PATH = "benchmark_inputs.txt"


def generate_pairs(rng):
    pairs_by_bits = {}
    for bits in OPERAND_BITS:
        top_bit = 1 << (bits - 1)
        pairs_by_bits[bits] = [
            (rng.getrandbits(bits) | top_bit, rng.getrandbits(bits) | top_bit)
            for _ in range(PAIRS_PER_SIZE)
        ]
    return pairs_by_bits


def write_inputs(pairs_by_bits):
    with open(INPUT_PATH, "w") as file:
        for bits, pairs in pairs_by_bits.items():
            for left, right in pairs:
                file.write(f"{bits} {left:x} {right:x}\n")


def rust_average_nanoseconds():
    completed = subprocess.run(
        ["cargo", "run", "--release", "--quiet", "--", "bench", INPUT_PATH, str(ROUNDS)],
        capture_output=True,
        text=True,
        check=True,
    )
    averages = {}
    for line in completed.stdout.splitlines():
        bits, _multiplications, average = line.split()
        averages[int(bits)] = float(average)
    return averages


def python_average_nanoseconds(pairs, statement):
    total_seconds = 0.0
    for left, right in pairs:
        timer = timeit.Timer(statement, globals={"left": left, "right": right})
        total_seconds += timer.timeit(number=ROUNDS)
    return total_seconds * 1e9 / (ROUNDS * len(pairs))


def main():
    pairs_by_bits = generate_pairs(random.Random(SEED))
    write_inputs(pairs_by_bits)
    rust_averages = rust_average_nanoseconds()

    print(f"Python {platform.python_version()} on {platform.machine()}, {sys.platform}")
    print(f"{PAIRS_PER_SIZE} pairs x {ROUNDS} rounds = {PAIRS_PER_SIZE * ROUNDS} multiplications per size")
    print()
    print(f"{'bits':>4}\t{'Rust (ns)':>9}\t{'Python a*b (ns)':>15}\t{'Python loop time (ns)':>21}\t{'Python multiply only (ns)':>25}")
    for bits, pairs in pairs_by_bits.items():
        python_multiply = python_average_nanoseconds(pairs, "left * right")
        python_loop_time = python_average_nanoseconds(pairs, "left; right")
        print(
            f"{bits:>4}\t{rust_averages[bits]:>9.1f}\t{python_multiply:>15.1f}\t"
            f"{python_loop_time:>21.1f}\t{python_multiply - python_loop_time:>25.1f}"
        )


if __name__ == "__main__":
    main()
