import argparse
from sys import stderr
from secrets import token_bytes
from string import hexdigits


class InputError(ValueError):
    pass


def keygen(length: int) -> str:
    return token_bytes(length).hex()


def xor_repeating(data: bytes, key: bytes) -> bytes:
    key_length = len(key)
    accum = []
    for i in range(len(data)):
        byte = data[i]
        key_byte = key[i % key_length]
        accum.append(byte ^ key_byte)
    return bytes(accum)


def parse_hex(value: str | None, name: str, allow_empty: bool = False) -> bytes:
    if value is None:
        raise InputError(f"{name} is required")
    if value != value.strip():
        raise InputError(f"{name} must not have leading or trailing whitespace")
    if not value and not allow_empty:
        raise InputError(f"{name} must not be empty")
    if len(value) % 2:
        raise InputError(
            f"{name} must contain an even number of hexadecimal characters"
        )
    if not all(character in hexdigits for character in value):
        raise InputError(f"{name} must contain only hexadecimal characters")
    return bytes.fromhex(value)


def parse_length(value: str | None) -> int:
    if value is None:
        raise InputError("key length is required")
    try:
        length = int(value)
    except ValueError as error:
        raise InputError("key length must be a positive integer") from error
    if length <= 0:
        raise InputError("key length must be a positive integer")
    return length


def main() -> int:
    parser = argparse.ArgumentParser(prog="xor_vigenere")
    parser.add_argument("subcommand", choices=["keygen", "encrypt", "decrypt"])
    parser.add_argument("--length")
    parser.add_argument("--key")
    parser.add_argument("--text")
    parser.add_argument("--ciphertext")
    args = parser.parse_args()

    try:
        match args.subcommand:
            case "keygen":
                print(keygen(parse_length(args.length)))
            case "encrypt":
                key = parse_hex(args.key, "key")
                if args.text is None:
                    raise InputError("text is required")
                print(xor_repeating(args.text.encode("utf-8"), key).hex())
            case "decrypt":
                key = parse_hex(args.key, "key")
                ciphertext = parse_hex(args.ciphertext, "ciphertext", allow_empty=True)
                plaintext = xor_repeating(ciphertext, key)
                try:
                    recovered_text = plaintext.decode("utf-8")
                except UnicodeDecodeError as error:
                    raise InputError("decrypted bytes are not valid UTF-8") from error
                print(recovered_text)
    except InputError as error:
        print(f"error: {error}", file=stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
