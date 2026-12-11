from main import xor_repeating, keygen


def flip_ciphertext_byte(ciphertext: bytes, index: int, known_plaintext_byte: int, target_byte: int) -> bytes:
    modified = bytearray(ciphertext)
    modified[index] = ciphertext[index] ^ known_plaintext_byte ^ target_byte
    return bytes(modified)


def demonstrate() -> None:
    key = bytes.fromhex(keygen(8))
    message = b"abc"
    ciphertext = xor_repeating(message, key)

    index = 0
    target_byte = ord("c")

    forged_ciphertext = flip_ciphertext_byte(ciphertext, index, message[index], target_byte)
    assert forged_ciphertext != ciphertext
    assert sum(a != b for a, b in zip(forged_ciphertext, ciphertext)) == 1

    recovered = xor_repeating(forged_ciphertext, key)
    expected = bytearray(message)
    expected[index] = target_byte
    assert recovered == bytes(expected)

    print(f"{'key:':<26}{key.hex()}")
    print(f"{'plaintext:':<26}{message!r}")
    print(f"{'ciphertext:':<26}{ciphertext.hex()}")
    print(f"{'ciphertext:':<26}{forged_ciphertext.hex()}")
    print(f"{'decrypted plaintext:':<26}{recovered!r}")


if __name__ == "__main__":
    demonstrate()
