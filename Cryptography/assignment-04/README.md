# Assignment 4: Forging Basic CBC-MAC

**Name:** TJ

- Language: Zig 0.15.2
- AES library: `std.crypto.core.aes.Aes128` (standard library), one block per call

Code and tests are in `main.zig`. Run in this directory:

- `zig test main.zig`: unit tests
- `zig run main.zig`: forgery demo, 100 runs (3b)
- `zig run main.zig -- fixed`: attack on a 3-block-only oracle (3c)

With `anyzig`, write `zig 0.15.2` at the start of each command.
