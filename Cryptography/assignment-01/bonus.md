# Bonus: Ciphertext Malleability

## Attack

The attacker knows the plaintext byte $m_i$ and the ciphertext byte $c_i=m_i\oplus k_{i\bmod\ell}$ at position $i$. The attacker wants the receiver to recover a different byte, $\widehat{m}_i$, at that position.

The attacker computes a forged ciphertext byte:

$$
c_i'=c_i\oplus m_i\oplus\widehat{m}_i
$$

The attacker replaces $c_i$ with $c_i'$ in the ciphertext.

The program `bonus_malleability.py` encrypts the text `abc` with a random key. The program changes the ciphertext byte at position 0, the letter `a`. After the change, the byte decrypts as the letter `c`, so the result is `cbc`.

The program checks two facts:

- Exactly one ciphertext byte differs from the original.
- Decryption with the real key gives the changed byte at that position and the original bytes at every other position.

The attacker needs three facts:

- the plaintext byte $m_i$ at position $i$ (known, or guessed correctly)
- the ciphertext byte $c_i$ at position $i$ (visible on the network)
- the target byte $\widehat{m}_i$ that the attacker wants the receiver to see

The attacker does not need the key byte $k_{i\bmod\ell}$. The attacker does not need any other byte of the key.

The receiver decrypts the forged byte with this equation:

$$
\mathsf{Dec}_k(c')_i=c_i'\oplus k_{i\bmod\ell}=(c_i\oplus m_i\oplus\widehat{m}_i)\oplus k_{i\bmod\ell}
$$

The term $c_i\oplus k_{i\bmod\ell}$ equals $m_i$. The equation then reduces to $m_i\oplus m_i\oplus\widehat{m}_i$, which equals $\widehat{m}_i$. The key byte cancels out of the computation. The forged byte decrypts as the target byte, for any key value.

XOR encryption checks nothing about the integrity of the ciphertext. As a result, decryption does not detect the change. Decryption produces the attacker-chosen byte at the modified position, with no warning to the receiver.

The key stays secret through this attack. The attack breaks integrity and authenticity. The attack does not break confidentiality of the key.
