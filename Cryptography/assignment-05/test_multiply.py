import random
import subprocess
import sys

MAX_BITS = 2048
CASE_COUNT = 20000
SEED = 20261112


def hex_text(value, rng):
    text = format(value, "x")
    if rng.random() < 0.25:
        text = text.upper()
    if rng.random() < 0.25:
        text = "0" * rng.randint(1, 8) + text
    return text


def random_operand(rng):
    choice = rng.random()
    if choice < 0.05:
        return rng.choice([0, 1, 2])
    bits = rng.randint(1, MAX_BITS)
    if choice < 0.15:
        return (1 << bits) - 1
    if choice < 0.25:
        return 1 << (bits - 1)
    if choice < 0.55:
        bits = rng.choice([256, 512, 1024])
    return rng.getrandbits(bits) | (1 << (bits - 1))


def build_cases(rng):
    cases = [
        (12345678901234567890, 1),
        ((1 << 1024) - 1, (1 << 1024) - 1),
        (1 << 1024, 1 << 1024),
        (1 << 2047, 1),
        (1 << 2047, 2),
        ((1 << 2048) - 1, 1),
        ((1 << 2048) - 1, 0),
    ]
    cases += [(random_operand(rng), random_operand(rng)) for _ in range(CASE_COUNT)]
    return cases


def expected_output(left, right):
    product = left * right
    if product.bit_length() > MAX_BITS:
        return "error: integer exceeds 2048 bits"
    return format(product, "x")


def run_rust(lines):
    completed = subprocess.run(
        ["cargo", "run", "--release", "--quiet", "--", "multiply"],
        input="\n".join(lines) + "\n",
        capture_output=True,
        text=True,
        check=True,
    )
    return completed.stdout.splitlines()


def main():
    rng = random.Random(SEED)
    cases = build_cases(rng)
    input_lines = [f"{hex_text(left, rng)} {hex_text(right, rng)}" for left, right in cases]
    expected_lines = [expected_output(left, right) for left, right in cases]

    invalid_lines = ["xyz 1", "1 0x10", "1" + "0" * 512 + " 1", "00" + "f" * 512 + " 1"]
    input_lines += invalid_lines
    expected_lines += [
        "error: invalid hex digit 'x'",
        "error: invalid hex digit 'x'",
        "error: integer exceeds 2048 bits",
        "f" * 512,
    ]

    actual_lines = run_rust(input_lines)
    failures = [
        (input_line, expected, actual)
        for input_line, expected, actual in zip(input_lines, expected_lines, actual_lines)
        if expected != actual
    ]
    if len(actual_lines) != len(expected_lines):
        print(f"expected {len(expected_lines)} output lines, got {len(actual_lines)}")
        sys.exit(1)

    overflow_count = sum(line.startswith("error: integer exceeds") for line in expected_lines)
    print(f"cases: {len(input_lines)}  (products over 2048 bits: {overflow_count})")
    print(f"failures: {len(failures)}")
    for input_line, expected, actual in failures[:5]:
        print(f"input:    {input_line}\nexpected: {expected}\nactual:   {actual}\n")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
