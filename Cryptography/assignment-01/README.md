# Assignment 1: Repeating-Key XOR

## Author

TJ Raklovits

## Language and version

Python 3.14.0. The program uses only the Python standard library.

## Build

No build step is required.

## Run

Run these commands in this directory:

```powershell
uv run main.py keygen --length 16
uv run main.py encrypt --key 6b6579 --text cipher
uv run main.py decrypt --key 6b6579 --ciphertext 080c0903000b
```

These commands match the `xor_vigenere` interface.

## Test

Run the automated test suite:

```powershell
uv run -m unittest -v
```

## Assumptions and limitations

The program accepts plaintext as a Unicode command-line argument. It encodes plaintext as UTF-8 before encryption. The program uses UTF-8 decoding for decrypted bytes. Keys and ciphertexts use hexadecimal text. A key must contain at least one byte. An empty plaintext or ciphertext is valid. This cipher is insecure. A reused key does not keep data secret.

## Bonus

The optional ciphertext malleability extension is in `bonus_malleability.py`, with the explanation in `bonus.md`. Run it with:

```powershell
uv run bonus_malleability.py
```

## Assistance disclosure

GPT-5.6-terra assisted with LaTeX formatting in `analysis.md`. Its contribution was limited to formatting the equations. I verified the output by checking each rendered equation against the required XOR derivations in the assignment.