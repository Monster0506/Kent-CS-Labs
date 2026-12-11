import re
import subprocess
import sys
import unittest
from pathlib import Path

from main import xor_repeating


PROGRAM = Path(__file__).with_name("main.py")


def run_program(*arguments: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(PROGRAM), *arguments],
        capture_output=True,
        check=False,
        text=True,
    )


class XorRepeatingTests(unittest.TestCase):
    def test_xor_repeating_known_answer_1_returns_expected_ciphertext(self) -> None:
        self.assertEqual(
            xor_repeating(bytes.fromhex("41747461636b206174206461776e21"), bytes.fromhex("494345")),
            bytes.fromhex("08373128202e6922316927243e2d64"),
        )

    def test_xor_repeating_known_answer_2_returns_expected_ciphertext(self) -> None:
        self.assertEqual(
            xor_repeating(bytes.fromhex("68656c6c6f"), bytes.fromhex("6b6579")),
            bytes.fromhex("030015070a"),
        )

    def test_xor_repeating_known_answer_3_returns_expected_ciphertext(self) -> None:
        self.assertEqual(
            xor_repeating(bytes.fromhex("00010203feff"), bytes.fromhex("a55a")),
            bytes.fromhex("a55ba7595ba5"),
        )

    def test_xor_repeating_cipher_repeated_returns_original_message(self) -> None:
        key = b"key"
        message = b"cipher" * 3
        self.assertEqual(xor_repeating(xor_repeating(message, key), key), message)

    def test_cli_empty_input_returns_blank_output(self) -> None:
        self.assertEqual(xor_repeating(b"", b"key"), b"")
        result = run_program("encrypt", "--key", "6b6579", "--text", "")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\n")
        result = run_program("decrypt", "--key", "6b6579", "--ciphertext", "")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, "\n")

    def test_xor_repeating_message_longer_than_key_returns_expected_ciphertext(self) -> None:
        self.assertEqual(xor_repeating(b"cipher", b"key"), bytes.fromhex("080c0903000b"))

    def test_xor_repeating_key_longer_than_message_returns_expected_ciphertext(self) -> None:
        self.assertEqual(xor_repeating(b"cipher", b"keykeykey"), bytes.fromhex("080c0903000b"))

    def test_cli_multibyte_utf8_round_trip_returns_original_text(self) -> None:
        encrypted = run_program("encrypt", "--key", "6b6579", "--text", "cipheré")
        self.assertEqual(encrypted.returncode, 0, encrypted.stderr)
        self.assertEqual(encrypted.stdout, "080c0903000ba8cc\n")

        decrypted = run_program("decrypt", "--key", "6b6579", "--ciphertext", "080c0903000ba8cc")
        self.assertEqual(decrypted.returncode, 0, decrypted.stderr)
        self.assertEqual(decrypted.stdout, "cipheré\n")

    def test_xor_repeating_non_text_bytes_returns_expected_bytes(self) -> None:
        self.assertEqual(xor_repeating(b"\x80\xff", b"key"), b"\xeb\x9a")


class InputValidationTests(unittest.TestCase):
    def assert_rejected(self, *arguments: str) -> None:
        result = run_program(*arguments)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(result.stdout, "")
        self.assertTrue(result.stderr.strip())
        self.assertNotIn("Traceback", result.stderr)

    def test_cli_empty_key_rejects_input(self) -> None:
        self.assert_rejected("encrypt", "--key", "", "--text", "cipher")

    def test_cli_odd_length_key_rejects_input(self) -> None:
        self.assert_rejected("encrypt", "--key", "a", "--text", "cipher")

    def test_cli_odd_length_ciphertext_rejects_input(self) -> None:
        self.assert_rejected("decrypt", "--key", "6b", "--ciphertext", "a")

    def test_cli_non_hexadecimal_key_rejects_input(self) -> None:
        self.assert_rejected("encrypt", "--key", "zz", "--text", "cipher")

    def test_cli_non_hexadecimal_ciphertext_rejects_input(self) -> None:
        self.assert_rejected("decrypt", "--key", "6b", "--ciphertext", "zz")

    def test_cli_whitespace_in_key_rejects_input(self) -> None:
        self.assert_rejected("encrypt", "--key", " 6b", "--text", "cipher")

    def test_cli_whitespace_in_ciphertext_rejects_input(self) -> None:
        self.assert_rejected("decrypt", "--key", "6b", "--ciphertext", "6b ")

    def test_cli_zero_key_length_rejects_input(self) -> None:
        self.assert_rejected("keygen", "--length", "0")

    def test_cli_negative_key_length_rejects_input(self) -> None:
        self.assert_rejected("keygen", "--length", "-1")

    def test_cli_non_integer_key_length_rejects_input(self) -> None:
        self.assert_rejected("keygen", "--length", "one")

    def test_cli_missing_key_length_rejects_input(self) -> None:
        self.assert_rejected("keygen")

    def test_cli_invalid_utf8_decryption_rejects_input(self) -> None:
        self.assert_rejected("decrypt", "--key", "6b", "--ciphertext", "94")


class KeyGenerationTests(unittest.TestCase):
    def test_keygen_positive_length_returns_lowercase_hex(self) -> None:
        result = run_program("keygen", "--length", "16")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertRegex(result.stdout, re.compile(r"^[0-9a-f]{32}\n$"))


if __name__ == "__main__":
    unittest.main()
