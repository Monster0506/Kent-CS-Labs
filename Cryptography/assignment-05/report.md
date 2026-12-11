Assignment 5: Big Integers
TJ Raklovits
Rust 1.93.0 (stable), standard library only


Problem 1: Representation

pub struct BigInt { limbs: [u64; 32] }

A big integer is stored as an array of 32 numbers. Each number is a 64-bit unsigned integer (u64). I call each one a "limb". The lowest limb comes first: limbs[0] holds bits 0 to 63, and limbs[31] holds bits 1984 to 2047.

Why I chose this:

The size limit is fixed. 32 x 64 = 2048, so the array holds exactly the largest allowed number. The array always has the same size, so the program never needs to ask for more memory while it runs. BigInt can also be copied like a normal number.

It matches the byte array in the assignment. Limb i holds bytes 8i to 8i+7, lowest byte first. For example, for 12345678901234567890, the bytes of limbs[0] are exactly [0xD2, 0x0A, 0x1F, 0xEB, 0x8C, 0xA9, 0x54, 0xAB]. A unit test checks this.

64-bit limbs are faster than bytes. The CPU can multiply two 64-bit numbers and get the full 128-bit answer in one step. Rust gives this as u64::carrying_mul_add, which computes a*b + c + d and returns the answer as two 64-bit halves. The answer always fits, because the largest possible value is (2^64 - 1)^2 + 2(2^64 - 1) = 2^128 - 1. If I used bytes instead, the simple multiplication method would need 64 times more small multiplications.

There is only one way to store each number. Limbs above the top of the number are always zero. When the code needs the real length of a number, it finds the highest limb that is not zero (with rposition). Because no separate length is stored, it can never be wrong. It also means two equal numbers always have equal arrays, so == works correctly.

bigint_init turns a hex string into a BigInt. It gives an error in three cases:
EmptyString if the string is empty.
InvalidDigit if a character is not 0-9, a-f or A-F.
TooLarge if the number needs more than 2048 bits.
First, every character is checked with is_ascii_hexdigit. This is needed because u64::from_str_radix would accept a + sign at the start. Then leading zeros are removed. If more than 512 hex digits are left, the number is too large. Last, the digits are cut into groups of 16, starting from the right end (rchunks(16)). Each group of 16 hex digits is exactly one limb, and is read with u64::from_str_radix.

bigint_to_string turns a BigInt into a hex string. It writes the highest non-zero limb normally ({:x}). It writes every lower limb as exactly 16 digits, with zeros in front if needed ({:016x}). So the result is lowercase and has no leading zeros. Zero is written as 0.


Problem 2: Multiplication

bigint_multiply uses the Karatsuba method. For small numbers it uses the normal "schoolbook" method, the one taught in school.

How Karatsuba works: let B = 2^64 (the size of one limb). Let a have na limbs and b have nb limbs. Choose h = floor(min(na, nb) / 2). Cut each number into a low part with h limbs and a high part with the rest:

    a = a1 * B^h + a0
    b = b1 * B^h + b0

Then compute three products:

    z0 = a0 * b0
    z2 = a1 * b1
    z1 = (a0 + a1) * (b0 + b1) - z0 - z2

and put them together:

    a * b = z2 * B^(2h) + z1 * B^h + z0

The normal method would need four half-size products (a0*b0, a0*b1, a1*b0, a1*b1). Karatsuba needs only three. Each of the three is done with Karatsuba again. Because of this, the work grows like n^1.585 instead of n^2, where n is the number of limbs.

How the code does it:

karatsuba_multiply(left, right, product) writes its answer into product, which has room for na + nb limbs. z0 is written into the low 2h limbs of product, and z2 into the rest. These two areas do not overlap, so after this step product already holds z2 * B^(2h) + z0.

The sums a0 + a1 and b0 + b1, and the product z1, are kept in fixed-size arrays on the stack ([u64; 33] and [u64; 66]). So the multiplication never asks for new memory.

To get z1, the code multiplies the two sums. Then it subtracts z0 and z2 (with u64::borrowing_sub). z1 can never be negative, so this is always safe. Last, z1 is added into product starting at limb h (with u64::carrying_add).

When to stop: if the shorter number has 12 limbs or fewer (768 bits or less), the code uses the schoolbook method. For each limb of left, it multiplies that limb by every limb of right with carrying_mul_add and adds the results in. If the shorter number has more than 12 limbs, every Karatsuba step makes the shorter number smaller, so the code always reaches the schoolbook case and stops.

Too-large results: the full product is first written into an array of 64 limbs. If any limb from position 32 upward is not zero, the answer needs more than 2048 bits, and bigint_multiply returns the TooLarge error. If not, the lower 32 limbs are the answer.


Problem 3: Testing and Performance

Correctness

cargo test --release runs 7 unit tests. All of them pass.

assignment_example_round_trips checks the example from the assignment: the bytes, the decimal value, and the lowercase output.

zero_and_leading_zeros checks 0, 0000, leading zeros, uppercase input, and 2^64 (the edge between two limbs).

init_rejects_bad_input checks that an empty string, 12g4, 0x12, +1, and a space at the start all give an error.

init_enforces_2048_bit_limit checks that 512 f digits are accepted, also with leading zeros, and that 513 real digits are rejected.

multiply_enforces_2048_bit_limit checks that 2^2047 * 1 works, that 2^2047 * 2 and 2^1024 * 2^1024 give an error, and that (2^1024 - 1)^2 is correct.

multiply_by_zero_and_one checks multiplying by 0 and by 1, in both orders.

karatsuba_matches_schoolbook checks that Karatsuba and schoolbook give the same answer for every pair of lengths from 0 to 32 limbs, with random limbs and with all limbs set to the max value.

python test_multiply.py checks the Rust code against Python's own big integers. It makes 20,011 pairs of numbers from a fixed random seed. They include random numbers of 1 to 2048 bits, numbers of exactly 256, 512 and 1024 bits, numbers like 2^k and 2^k - 1, the numbers 0, 1 and 2, and numbers right at the 2048-bit limit.

Some of the hex strings are made uppercase, and some get extra zeros at the front. All pairs are sent to the Rust program in one run, one pair per line. For each line, Python computes a * b itself and compares. If a * b needs more than 2048 bits, the Rust program must print the TooLarge error instead. The test also sends some bad input: xyz, 0x10, a 2049-bit number, and a number that only fits after its leading zeros are removed. Result:

    cases: 20011  (products over 2048 bits: 6541)
    failures: 0

Performance

How I measured: benchmark.py makes 100 random pairs of numbers for each size: 256, 512 and 1024 bits. The top bit of each number is set, so each number has exactly that many bits. The numbers are saved in benchmark_inputs.txt, and both Rust and Python use this same file.

Rust (cargo run --release -- bench benchmark_inputs.txt 10000): first it reads all the numbers. Then, for each size, it does one warm-up round. Then it measures the time for 10,000 rounds of the 100 pairs, which is 1,000,000 multiplications. It uses std::time::Instant for the timer. It uses std::hint::black_box so the compiler cannot skip the work.

Python: for each pair, timeit runs "left * right" 10,000 times. This is also 1,000,000 multiplications per size. Python always adds some time for running its own loop. To remove this, I also time "left; right", which does the same loop but no multiplication. The difference between the two is the time of the multiplication alone.

All times are the average time for one multiplication. Reading the input, printing and starting the program are not counted. Computer: Intel Core Ultra 7 265U, 32 GB memory, Windows 11, Python 3.14.2, Rust 1.93.0.

Results (ns = nanoseconds, the average time for one multiplication):

At 256 bits, Rust took 31.8 ns. Python took 77.4 ns for a * b, of which 12.3 ns was loop time, so the multiplication alone took 65.1 ns. Python was 2.0 times slower than Rust.

At 512 bits, Rust took 63.9 ns. Python took 223.5 ns for a * b, of which 12.3 ns was loop time, so the multiplication alone took 211.2 ns. Python was 3.3 times slower than Rust.

At 1024 bits, Rust took 232.2 ns. Python took 801.7 ns for a * b, of which 12.3 ns was loop time, so the multiplication alone took 789.4 ns. Python was 3.4 times slower than Rust.

I also tested other cut-off points for Karatsuba. I changed KARATSUBA_THRESHOLD_LIMBS and built one program for each value. Then I ran the Rust timing 15 times for each program, taking turns between the four programs. The numbers below are the median result.

With a cut-off of 4 limbs, Rust took 34 ns at 256 bits, 171 ns at 512 bits, and 594 ns at 1024 bits.

With a cut-off of 8 limbs, Rust took 34 ns at 256 bits, 67 ns at 512 bits, and 293 ns at 1024 bits.

With a cut-off of 12 limbs (the one I use), Rust took 34 ns at 256 bits, 68 ns at 512 bits, and 239 ns at 1024 bits.

With a cut-off of 32 limbs, Rust took 33 ns at 256 bits, 67 ns at 512 bits, and 207 ns at 1024 bits.

What the results mean:

Rust is 2.0 to 3.4 times faster than Python, and the difference gets bigger for bigger numbers. One reason is the size of the pieces. Rust uses 64-bit limbs, but Python stores big integers in 30-bit pieces. A 1024-bit number is 16 limbs in Rust but 35 pieces in Python. So the schoolbook method needs 16 x 16 = 256 small multiplications in Rust, but 35 x 35 = 1225 in Python. That is about 4.8 times more. The other reason is that Python does extra work for every operation: it makes a new int object for the answer, keeps count of who uses each object, and runs everything through its interpreter. This extra cost is about the same for every size, so it matters most for small numbers. That is why the difference is smallest at 256 bits.

At 1024 bits Python is only 3.4 times slower, not 4.8 times. Part of the reason is that my code uses one Karatsuba step at 1024 bits, which is slower than schoolbook at this size (see below). With schoolbook only, Rust took 207 ns, and Python would be 3.8 times slower.

For small numbers, much of Rust's time is fixed cost, not math. At 256 bits (4 limbs), the math is only 16 calls to carrying_mul_add. The rest of the 32 ns goes to clearing the 512-byte answer array to zero, finding the real length of both numbers, and copying the 256-byte answer. This is why the time only doubles from 256 to 512 bits, even though the number of small multiplications grows 4 times.

For these sizes, schoolbook is faster than Karatsuba. Karatsuba saves one of four half-size products. But each Karatsuba step adds extra work: two additions, two subtractions, one more addition into the answer, and clearing about 1 KB of temporary arrays. At 1024 bits, one Karatsuba step needs 8 x 8 + 8 x 8 + 9 x 9 = 209 small multiplications instead of 256. That is 18% fewer, but the extra work costs more than it saves. A smaller cut-off means more Karatsuba steps, and it is slower: with a cut-off of 4, the code is 2.5 times slower than schoolbook at 512 bits and 2.9 times slower at 1024 bits. For my code, Karatsuba would only start to be faster for numbers bigger than the 2048-bit limit allows. Python makes the same choice: it only starts using Karatsuba at 70 pieces (2100 bits). So all the Python times above use the schoolbook method.

Why I chose a cut-off of 12 limbs: with a cut-off of 16 or more, Karatsuba would never run for any answer that fits in 2048 bits. This is because two numbers of 17 limbs each always give an answer of at least 2^2048. A cut-off of 12 still does one Karatsuba step for 1024-bit numbers. (Every cut-off from 9 to 15 splits 16 limbs the same way.) Of the cut-offs I measured that still use Karatsuba, 12 was the fastest. It is 16% slower than schoolbook only at 1024 bits. At 256 and 512 bits (4 and 8 limbs) a cut-off of 12 uses schoolbook, so the times are the same as schoolbook only.

How time grows with size: from 512 to 1024 bits, the Rust time grows 3.6 times. This is close to 4 times, which is what the schoolbook method would give when the size doubles. With one Karatsuba step, the number of small multiplications grows only 209 / 64 = 3.3 times, but each Karatsuba step also adds the extra work described above. Python has 9, 18 and 35 pieces at 256, 512 and 1024 bits, so its number of small multiplications grows 4 times and then 3.8 times. Python's time grows 3.2 times from 256 to 512 bits, which is less than 4 because of the fixed cost per operation. It grows 3.7 times from 512 to 1024 bits, close to the 3.8 times growth in small multiplications.
