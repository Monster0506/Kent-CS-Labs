# Security Analysis

## Assumptions

I treat messages, keys, and ciphertexts as byte strings. The key length is $\ell>0$, and byte indexes start at zero. Each encryption begins at key position zero. The equations below use the XOR rule in the assignment.

## 1. Correctness

A useful fact about XOR is that a value cancels itself. Let $m$ have length $n$, and let $k$ have length $\ell$. Encryption gives

$$
c_i=m_i\oplus k_{i\bmod\ell}
$$

for each $i$ where $0\leq i<n$. Decryption uses the same key byte at that position:

$$
\begin{aligned}
\mathsf{Dec}_k(c)_i
&=c_i\oplus k_{i\bmod\ell}\\
&=(m_i\oplus k_{i\bmod\ell})\oplus k_{i\bmod\ell}\\
&=m_i\oplus(k_{i\bmod\ell}\oplus k_{i\bmod\ell})\\
&=m_i\oplus0\\
&=m_i.
\end{aligned}
$$

The middle step uses associativity. The next step uses $x\oplus x=0$. Each decrypted byte is therefore the original byte. The output length also stays $n$. If $n=0$, there are no bytes to process, so both operations return the empty byte string. This proves $\mathsf{Dec}_k(\mathsf{Enc}_k(m))=m$ for every allowed message.

## 2. Known plaintext

Suppose an attacker knows $m_i$ and $c_i$. The attacker can recover the matching key byte:

$$
c_i\oplus m_i=(m_i\oplus k_{i\bmod\ell})\oplus m_i=k_{i\bmod\ell}.
$$

So one known plaintext byte gives one key byte. That key byte appears again at every position $j$ where $j\bmod\ell=i\bmod\ell$. Another way to write those positions is $j=i+t\ell$, for any integer $t$ that keeps $j$ inside the message. The attacker can now decrypt or change every matching position.

## 3. Key reuse

Now take equal-length messages $m$ and $m'$ that use the same key and start at key position zero. Their ciphertexts satisfy

$$
\begin{aligned}
c_i\oplus c'_i
&=(m_i\oplus k_{i\bmod\ell})\oplus(m'_i\oplus k_{i\bmod\ell})\\
&=m_i\oplus m'_i.
\end{aligned}
$$

The key bytes cancel. What remains is the XOR relation between the two plaintext bytes. If the result is zero, the bytes are equal. If an attacker knows or guesses one byte, the attacker gets the other byte. This does not reveal either byte. Many byte pairs produce the same XOR value, so the attacker still needs a guess or another known byte.

## 4. One-time pad comparison

A one-time pad needs four things: a uniformly random key, a key at least as long as the message, secure key distribution, and one use only. Each message position also needs its own independent random key byte.

When $\ell<n$, repeating-key XOR breaks the length rule. It also repeats a key byte at positions separated by $\ell$, so those positions are not independent. Even if the original $\ell$ bytes are uniform, the repeated $n$-byte stream is not uniform over all possible $n$-byte pads. It has $256^\ell$ possible streams instead of $256^n$.

Key reuse breaks the one-use rule. The ciphertext XOR from Section 3 then exposes a plaintext relation. 

A random key is useless if an attacker gets a copy while the two parties share it.

## 5. Security limits

Known plaintext reveals a matching key byte. A good guess at one position can reveal another position that uses that byte. Repeating-key XOR does not give practical confidentiality when an attacker has enough ciphertext or plaintext information.

A uniformly random key that is at least as long as the message and never reused gives one-time-pad confidentiality. For a given ciphertext, every candidate plaintext of the right length has exactly one matching key, and all such keys have the same probability. As a result, the ciphertext gives no preference to one candidate plaintext over another.

That strong confidentiality does not give integrity or authenticity. An attacker can set

$$
c'_i=c_i\oplus m_i\oplus\widehat{m}_i.
$$

The receiver then gets $\widehat{m}_i$ at that position. Encryption alone cannot detect the change or identify the sender. The parties also need a secure channel to share the long random key before they communicate.
