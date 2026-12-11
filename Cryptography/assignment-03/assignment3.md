Name: TJ Raklovits


Problem 1. Key concepts

a. PRG (pseudorandom generator)

A PRG is a function G: {0,1}^n -> {0,1}^l(n) with l(n) > n.

The input is a short seed s. The seed is uniform and secret. The output is a longer string. G as no key. The seed does the job of a key.

A PRG has two properties. The first is stretch: the output is longer than the seed. The second is pseudorandomness: no fast adversary can tell G(s) from a uniform string of length l(n), except with negligible advantage.

b. PRF (pseudorandom function)

A PRF is a keyed family of functions F_k: {0,1}^a(n) -> {0,1}^b(n). The key k is in {0,1}^n.

The input is the key k and a value x. The output is F_k(x). The key is uniform and secret.

For a uniform key, F_k looks like a uniformly random function with the same domain and range. An adversary that can only ask for outputs cannot tell the two apart.

c. PRP (pseudorandom permutation)

A PRP is a keyed family of bijections F_k: {0,1}^m -> {0,1}^m. The key k is uniform and secret.

A computer can run both F_k(x) and the inverse F_k^{-1}(y) quickly when it has k. The input and the output have the same length.

For a uniform key, F_k looks like a uniformly random permutation on {0,1}^m. An adversary with oracle access cannot tell them apart.


Problem 2. Indistinguishability

a. Computational indistinguishability

Two distributions are computationally indistinguishable if no fast algorithm can tell samples of one from samples of the other. The adversary is a probabilistic polynomial-time (PPT) algorithm. This means that it uses random bits and its running time is bounded by a polynomial in n.

A distinguisher D gets one sample and outputs a bit. Its advantage is |Pr[D(X_n)=1] - Pr[D(Y_n)=1]|. The distributions are indistinguishable if this advantage is negligible in n for every PPT D. A function is negligible if it is smaller than 1/p(n) for every polynomial p and all large n.

b. PRG security

The real experiment: choose a uniform seed s in {0,1}^n. Compute y = G(s). Give y to the adversary D.

The ideal experiment: choose a uniform y in {0,1}^l(n). This string has the same length as the output of G. Give y to D.

D receives only the string y. D outputs a bit.

G is secure if, for every PPT D, |Pr[D(G(s))=1] - Pr[D(y)=1]| <= negl(n). Here s is uniform in {0,1}^n and y is uniform in {0,1}^l(n).

c. PRF security

The real experiment: choose a uniform key k. Give D an oracle that answers each query x with F_k(x).

The ideal experiment: choose a function f uniformly at random from all functions with the same domain and range as F. Give D an oracle that answers each query x with f(x). Repeated queries get the same answer, because f is one fixed function.

D can query the oracle adaptively. This means that D picks each query after it sees the earlier answers. D outputs a bit.

F is a secure PRF if, for every PPT D, |Pr[D^{F_k(.)}(1^n)=1] - Pr[D^{f(.)}(1^n)=1]| <= negl(n).

d. PRP security

The real experiment: choose a uniform key k. Give D an oracle that answers each query x with F_k(x).

The ideal experiment: choose a permutation pi uniformly at random from all permutations on {0,1}^m. Give D an oracle that answers each query x with pi(x). Repeated queries get the same answer. Different queries get different answers.

D has adaptive, forward-only access. D can query F_k or pi on inputs that it chooses. D has no inverse oracle. D outputs a bit.

F is a secure PRP if, for every PPT D, |Pr[D^{F_k(.)}(1^n)=1] - Pr[D^{pi(.)}(1^n)=1]| <= negl(n).


Problem 3. Chosen-plaintext attack security

a. The security experiment

The IND-CPA experiment for Pi = (Gen, Enc, Dec) and a PPT adversary A is written Exp_{A,Pi}^{CPA}(n). It has these steps:

1. Run Gen(1^n) to get a key k. A does not get k.
2. Give A the input 1^n and oracle access to Enc_k(.). A can ask for encryptions of any messages, adaptively, a polynomial number of times. This is the query phase before the challenge.
3. A outputs two messages m0 and m1 with |m0| = |m1|.
4. Choose a uniform bit b in {0,1}. Compute the challenge ciphertext c* = Enc_k(m_b) and give it to A.
5. A can keep querying the oracle Enc_k(.). This is the query phase after the challenge.
6. A outputs a guess bit b'. The experiment outputs 1 (A wins) if b' = b. Otherwise it outputs 0.

Pi is CPA-secure (IND-CPA) if, for every PPT A, there is a negligible function negl such that Pr[Exp_{A,Pi}^{CPA}(n) = 1] <= 1/2 + negl(n).

The messages must have equal length. A ciphertext normally shows the length of its message, so a scheme cannot hide the length. If m0 and m1 could differ in length, A could choose one short and one long message. Then A would win against any scheme by looking at the length of c*. The definition only requires that everything except the length stays hidden.

A is allowed to request encryptions of these messages. In real use, an attacker can often make the sender encrypt messages that the attacker chooses, under the same key. The oracle models this. It includes the case where A asks for encryptions of m0 and m1 themselves.

b. An explicit attack on Enc_k(m) = F_k(m)

Assume that F_k is a secure PRP on {0,1}^n and that Enc_k(m) = F_k(m).

The adversary A works in these steps:

1. Choose two distinct messages m0 != m1 in {0,1}^n.
2. Send m0 to the encryption oracle and get c0 = F_k(m0).
3. Output (m0, m1) as the challenge messages. Receive c* = F_k(m_b).
4. Use this decision rule: if c* = c0, output b' = 0. Otherwise, output b' = 1.

If b = 0, then c* = F_k(m0) = c0, because Enc is deterministic. A outputs 0 and is correct. If b = 1, then c* = F_k(m1). F_k is a permutation, so it is injective (different inputs give different outputs). Therefore F_k(m1) != c0, A outputs 1, and A is correct.

A is correct in both cases, so Pr[A wins] = 1. This is not within a negligible amount of 1/2, so the scheme is not CPA-secure.

PRP security does not imply CPA security here, for this reason. PRP security says that F_k looks like a random permutation to an adversary that sees outputs of F_k on inputs that it chooses. But a random permutation is also deterministic and injective. It gives the same output for the same input and different outputs for different inputs.

A uses exactly this behavior, so A does not distinguish F_k from a random permutation. The same attack works against a truly random permutation. CPA security requires that encrypting the same message again gives an unpredictable result, and that equal messages stay hidden.

c. Randomization and its limits

The scheme is Enc_k(m) = (r, H_k(r) xor m). Each encryption chooses a fresh r, uniform in {0,1}^n.

Decryption: on the ciphertext (r, c), output m = c xor H_k(r).

The attack in part (b) no longer succeeds with certainty, because Enc is now randomized. Two encryptions of m0 use independent uniform values r and r'. The two ciphertexts are equal only if r = r', and this has probability 2^-n.

If b = 0, the event c* = c0 has probability only 2^-n, so the test no longer works.

Revealing r is compatible with CPA security. The value r is uniform and independent of the key and the message, so it gives no information about m or k. Only H_k(r) hides the message, and it works as a one-time pad on m.

If H_k has never been evaluated at r before, then H_k(r) looks uniform and independent to the adversary, even when the adversary knows r. PRF security guarantees this. The adversary in the PRF experiment chooses and sees all inputs, and the outputs still look random. So r does not need to be secret.

Now suppose that an encryption of the known message 0^n and the challenge ciphertext use the same r. The oracle gives (r, c0) with c0 = H_k(r) xor 0^n = H_k(r). The challenge is (r, c*) with c* = H_k(r) xor m_b.

A computes c0 xor c* = H_k(r) xor H_k(r) xor m_b = m_b. A compares this value with m0 and m1, and outputs b' = b with certainty.

Next, bound the probability of reuse. Let r* be the challenge randomizer. A makes at most q(n) encryption-oracle queries in total, before and after the challenge. Each oracle encryption uses its own r_i, which is uniform in {0,1}^n and independent of r*. So Pr[r_i = r*] = 2^-n for each i. By the union bound, Pr[some queried encryption uses r*] <= q(n) / 2^n.

This bound is negligible when q(n) is a polynomial in n. The value 2^n grows faster than any polynomial, so q(n)/2^n is smaller than 1/p(n) for every polynomial p and all large n.

Here is how the bound and PRF security support the CPA-security claim. This is a sketch and not a full reduction. Replace H_k with a truly random function f. By PRF security, this changes the winning probability of A by at most a negligible amount. If it changed more, A would give a distinguisher for the PRF.

With a random function f, the value f(r*) is uniform and independent of everything else that A sees. This holds unless an oracle encryption used r*, and that has probability at most q(n)/2^n. When it holds, the second part of c* is f(r*) xor m_b. This is a uniform string that does not depend on b. So A guesses b with probability exactly 1/2.

Combine the cases: Pr[A wins] <= 1/2 + q(n)/2^n + negl(n). This is 1/2 plus a negligible function, so the scheme is CPA-secure.
