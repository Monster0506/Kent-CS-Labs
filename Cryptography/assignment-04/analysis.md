# Assignment 4 Analysis

**Name:** TJ Raklovits

## Problem 1. Basic CBC-MAC

### 1a

$F$ is AES-128. A block has 128 bits.

- $\mathsf{Gen}$: pick the key $k$ at random from $\{0,1\}^{128}$.
- $\mathsf{Mac}_k(m)$: the message $m$ must have a positive whole number of blocks. Split it into $m_1 \| \cdots \| m_\ell$. Then compute:

$$
x_0 = 0^{128}, \qquad x_i = F_k(x_{i-1} \oplus m_i) \quad (1 \le i \le \ell), \qquad t = x_\ell .
$$

- $\mathsf{Vrfy}_k(m, t)$: output 0 if $m$ has a bad length or $t$ is not 128 bits. Otherwise output 1 if $t = \mathsf{Mac}_k(m)$, and 0 if not.

### 1b

1. CBC-MAC uses a fixed start value ($0^{128}$). CBC encryption uses a new random start value for each message. A random start value in a MAC would stop $\mathsf{Vrfy}$ from recomputing the tag.
2. CBC-MAC outputs only the last block $x_\ell$. CBC encryption outputs all blocks $c_1, \ldots, c_\ell$, because the receiver needs all of them to decrypt.

### 1c

Basic CBC-MAC is secure if $F$ is a secure PRF and $\mathsf{Mac}$ and $\mathsf{Vrfy}$ accept only one message length $\ell$, fixed in advance.

## Problem 2. Forgery on messages of different lengths

### 2a

Let $x_0, \ldots, x_\ell$ be the chain of $m$, so $x_\ell = t$. Let $x'_0, \ldots, x'_{\ell'}$ be the chain of $m'$, so $x'_{\ell'} = t'$.

The message $m^*$ has $\ell + \ell'$ blocks:

$$
m^*_i = m_i \ (1 \le i \le \ell), \quad m^*_{\ell+1} = m'_1 \oplus t, \quad m^*_{\ell+j} = m'_j \ (2 \le j \le \ell').
$$

Let $x^*_i$ be the chain values of $m^*$.

- **Blocks 1 to $\ell$.** These blocks equal those of $m$ and start from the same $x_0$. So $x^*_i = x_i$, and $x^*_\ell = t$.
- **Block $\ell+1$.** The input is $t \oplus m'_1 \oplus t = m'_1$. So
$$
x^*_{\ell+1} = F_k(m'_1) = F_k(x'_0 \oplus m'_1) = x'_1 .
$$
- **Blocks $\ell+j$ for $2 \le j \le \ell'$.** Assume $x^*_{\ell+j-1} = x'_{j-1}$. Then
$$
x^*_{\ell+j} = F_k(x'_{j-1} \oplus m'_j) = x'_j .
$$

By induction, $x^*_{\ell+j} = x'_j$ for $1 \le j \le \ell'$. For $j = \ell'$:

$$
\mathsf{Mac}_k(m^*) = x'_{\ell'} = t' .
$$

**Why $m^*$ is new.** The message $m^*$ has $\ell + \ell'$ blocks. Both $\ell$ and $\ell'$ are at least 1, so $\ell + \ell'$ is more than $\ell$ and more than $\ell'$. Hence $m^* \ne m$ and $m^* \ne m'$, and $(m^*, t')$ is a forgery.

### 2b

The target is $M = M_1 \| \cdots \| M_L$ with $L \ge 2$. Use 2a with $\ell = 1$ and $m = M_1$.

- **Query 1:** $q_1 = M_1$. The oracle returns $t$.
- **Query 2:** $q_2 = (M_2 \oplus t) \,\|\, M_3 \,\|\, \cdots \,\|\, M_L$, with $L - 1$ blocks. It depends on $t$, so it goes second. The oracle returns $t'$.

**Why this works.** Here $m = q_1$ and $m' = q_2$, so $m'_1 = M_2 \oplus t$ and $m'_j = M_{j+1}$ for $j \ge 2$. Then

$$
m^* = M_1 \,\|\, (m'_1 \oplus t) \,\|\, m'_2 \,\|\, \cdots = M_1 \,\|\, M_2 \,\|\, M_3 \,\|\, \cdots \,\|\, M_L = M .
$$

By 2a, $\mathsf{Mac}_k(M) = t'$. Output $t'$.

**Neither query is $M$.** Query $q_1$ has 1 block and $q_2$ has $L - 1$ blocks. Both are fewer than the $L$ blocks of $M$.

**Success probability: 1.** The proof holds for every key $k$ and every $F$.

### 2c

- **Part (a).** Both queries have $\ell$ blocks, so $m^*$ has $2\ell$ blocks. $\mathsf{Vrfy}$ rejects it for any tag.
- **Part (b).** The target must have $L = \ell$ blocks. Query 1 has 1 block and query 2 has $\ell - 1$ blocks. They cannot both equal $\ell$, so the oracle rejects them.

## Problem 3. Output

### 3b

Run 1 of 100 is shown. Queries are in hex.

```text
query 1: 66726f6d3d616c69636526746f3d6d61
tag 1: d191e95aea4609258f733fec46ccfdb0
query 2: bdfd862893606848e00651987bfdcd8030303030266e6f74653d72656e742121
tag 2: cb1fff65252a8fc633d9f38042b897cc
forged tag: cb1fff65252a8fc633d9f38042b897cc
oracle received target: false
verify(target, forged): true
successful forgeries: 100/100
```

A run succeeds if the oracle never received the target and accepts it with the forged tag. All 100 runs, each with a new key, succeeded.

### 3c

The oracle and verifier accept only 3-block messages.

```text
attack failed at query 1: InvalidLength
```

The oracle rejects the 1-block query 1 and returns no tag. Query 2 has 2 blocks, so the oracle would also reject it.
