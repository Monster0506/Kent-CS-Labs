# Assignment 2: Correctness of the von Neumann Extractor

Name: TJ Raklovits

## Notation and assumptions

Pair $i$ is defined as $P_i=(X_{2i},X_{2i+1})$ for $0\le i<N$. The acceptance indicator is $A_i=[X_{2i}\ne X_{2i+1}]$, and the candidate output bit is $B_i=X_{2i}$. Pair $i$ produces $B_i$ if $A_i=1$. $Z$ is the list of $B_i$ values where $A_i=1$, ordered by increasing $i$, and $L=\sum_i A_i$. The empty string is represented by $\varepsilon$. Unless stated otherwise, $p\in(0,1)$, which means $2p(1-p)>0$.

## 1. Mechanics

Input 0010110110001011101 has 19 bits, so the last bit is removed. The pairs, in order, are 00, 10, 11, 01, 10, 00, 10, 11, 10, with one bit dropped at the end. They map to $\varepsilon$, 1, $\varepsilon$, 0, 1, $\varepsilon$, 1, $\varepsilon$, 1. The output is 10111.

Input 1010101010 splits into the pairs 10, 10, 10, 10, 10, each mapping to 1.

The output is 11111. Although the input contains five zeros and five ones, the output consists only of ones and is not balanced. The guarantee provided in Problem 2 concerns the output distribution according to a source model. It does not apply to a single fixed input string. The balance of the input does not matter in this case because every pair has the same orientation.

## 2. Correctness

### a. One pair

The two bits in a pair are independent. Each bit has a probability $p$ of being 1, so

$$
\Pr[P_i=01]=(1-p)\,p,\qquad \Pr[P_i=10]=p\,(1-p).
$$

The pair is accepted if and only if it is $01$ or $10$. These events are disjoint, so $\Pr[A_i=1]=2p(1-p)>0$. An accepted pair emits 1 if and only if it is $10$. Therefore:

$$
\Pr[B_i=1\mid A_i=1]=\frac{p(1-p)}{2p(1-p)}=\frac12 .
$$

Both probabilities consist of the same product in a different order. Therefore, $p$ cancels, and the result is valid for every $p\in(0,1)$.

### b. Independence and uniformity given the pattern

The pairs $P_0,\ldots,P_{N-1}$ are independent because they depend on disjoint sets of independent bits. Each pair $(A_i,B_i)$ is a function of $P_i$ only. Therefore, the pairs $(A_0,B_0),\ldots,(A_{N-1},B_{N-1})$ are also independent.

Select a pattern $a\in\{0,1\}^N$. Let $S=\{i:a_i=1\}$ and $k=|S|$. Every factor of $\Pr[A=a]=\prod_i\Pr[A_i=a_i]$ is greater than zero, which means the pattern has a positive probability. Based on the results from 2a, for every $i$ and every $b\in\{0,1\}$,

$$
\Pr[B_i=b,\ A_i=1]=p(1-p).
$$

Select any $b=(b_i)_{i\in S}$. Because the pairs are independent, it follows that

$$
\Pr[B_S=b,\ A=a]=\prod_{i\in S}\Pr[B_i=b_i,A_i=1]\prod_{i\notin S}\Pr[A_i=0]
=\bigl(p(1-p)\bigr)^k\prod_{i\notin S}\Pr[A_i=0].
$$

Divide by $\Pr[A=a]=\bigl(2p(1-p)\bigr)^k\prod_{i\notin S}\Pr[A_i=0]$:

$$
\Pr[B_S=b\mid A=a]=\prod_{i\in S}\frac{p(1-p)}{2p(1-p)}=2^{-k}.
$$

This applies to every $b$, and there are $\tfrac12$ factors in the product. Therefore, when $A=a$, the emitted bits are independent and each is uniform. When $A=a$, $Z$ consists of $B_S$ in index order. This means $\Pr[Z=z\mid A=a]=2^{-k}$ for every $z\in\{0,1\}^k$.

Calculate the average. $L\sim\mathrm{Bin}(N,2p(1-p))$, which means $\Pr[L=k]>0$ for every $0\le k\le N$. The event $\{L=k\}$ consists of the disjoint union of $\{A=a\}$ for all patterns $a$ with a weight of $k$. According to the law of total probability,

$$
\Pr[Z=z\mid L=k]=\sum_{|a|=k}\Pr[A=a\mid L=k]\,\Pr[Z=z\mid A=a]
=2^{-k}\sum_{|a|=k}\Pr[A=a\mid L=k]=2^{-k}.
$$

When $k=0$, the only string is $\varepsilon$. The calculation $2^{0}=1$ is correct.

### c. Why condition on $L$

$Z$ has a length that varies. No single uniform distribution exists on $\{0,1\}^{\le N}$ for $Z$ to follow. The length $L$ is a random variable that is not uniform and depends on $p$. Unconditionally,

$$
\Pr[Z=z]=\Pr[L=|z|]\cdot 2^{-|z|},
$$

Strings with different lengths have different probabilities. The accurate description is that the content of $Z$ is uniform when the length is known. This means the content is independent of $L$. A user who reads $L$ and then uses the $L$ bits receives uniform bits.

When $p=\tfrac12$ and $N=2$, the probability $\Pr[A_i=1]$ equals $\tfrac12$. This means $\Pr[L=0]=\tfrac14$, $\Pr[L=1]=\tfrac12$, and $\Pr[L=2]=\tfrac14$. Therefore:

$$
\Pr[Z=0]=\Pr[L=1]\cdot\tfrac12=\tfrac14,\qquad
\Pr[Z=00]=\Pr[L=2]\cdot\tfrac14=\tfrac1{16}.
$$

Counting the 16 equally likely inputs produces the same result. $Z=0$ occurs for $0100$, $0111$, $0001$, and $1101$, which is 4 out of 16 cases. $Z=00$ occurs only for $0101$, which is 1 out of 16 cases. The one-bit string is four times more likely than the two-bit string. Both strings are uniform within their respective lengths.

## 3. Unequal biases within a pair

The bits are independent, where $\Pr[X_{2i}=1]=p$ and $\Pr[X_{2i+1}=1]=q$. Therefore

$$
\Pr[P_i=10]=p(1-q),\qquad \Pr[P_i=01]=(1-p)q,
$$

The probability of acceptance is $p(1-q)+(1-p)q>0$ based on the hypothesis. An accepted pair results in a 1 only if the pair is $10$:

$$
\Pr[B_i=1\mid A_i=1]=\frac{p(1-q)}{p(1-q)+(1-p)q}.
$$

This value equals $\tfrac12$ if and only if $p(1-q)=(1-p)q$. This equation simplifies to $p-pq=q-pq$, which means $p=q$.

When $p=\tfrac12$ and $q=\tfrac14$, the values are $p(1-q)=\tfrac38$ and $(1-p)q=\tfrac18$. Therefore:

$$
\Pr[B_i=1\mid A_i=1]=\frac{3/8}{1/2}=\frac34 .
$$

Constant output: let $(p,q)=(1,\tfrac12)$. In this case, $\Pr[P_i=01]=0$ and $\Pr[P_i=10]=\tfrac12$. Half of the pairs are accepted. Because every accepted pair is $10$, every emitted bit is 1. The setting $(p,q)=(1,0)$ also results in every pair being $10$.

## 4. Unbiased output can still be dependent

The source is defined as follows: $X_0$ is a uniform random variable. For each subsequent step, $X_{i+1}$ equals $X_i$ with a probability of $\tfrac34$. In all other cases, $X_{i+1}$ equals $1-X_i$. Every transition is independent of all preceding states.

### a. Marginals

Base case: $\Pr[X_0=1]=\tfrac12$.

Step: assume that $\Pr[X_i=1]=\tfrac12$. Use $X_i$ as the conditioning variable:

$$
\Pr[X_{i+1}=1]=\tfrac34\Pr[X_i=1]+\tfrac14\Pr[X_i=0]=\tfrac34\cdot\tfrac12+\tfrac14\cdot\tfrac12=\tfrac12 .
$$

Therefore, $\Pr[X_i=1]=\tfrac12$ for every $i$.

For a pair, $\Pr[P_i=01]=\Pr[X_{2i}=0]\cdot\Pr[\text{flip}]=\tfrac12\cdot\tfrac14=\tfrac18$. Similarly, $\Pr[P_i=10]=\tfrac18$. Therefore $\Pr[A_i=1]=\tfrac14$ and $\Pr[B_i=1\mid A_i=1]=\tfrac12$. The source bits and all output bits are unbiased.

### b. Two adjacent accepted pairs

Consider the pairs $(X_0,X_1)$ and $(X_2,X_3)$. To calculate the probability of a string, multiply $1/2$ by a specific factor for each of the three transitions, using $3/4$ for a repeating value and $1/4$ for a changing value.

The string 0101 has transitions flip, flip, flip, probability $\tfrac12\cdot\tfrac14\cdot\tfrac14\cdot\tfrac14=\tfrac1{128}$, and emitted bits 0, 0, which agree. The string 0110 has transitions flip, repeat, flip, probability $\tfrac12\cdot\tfrac14\cdot\tfrac34\cdot\tfrac14=\tfrac3{128}$, and emitted bits 0, 1, which do not agree. The string 1001 has transitions flip, repeat, flip, probability $\tfrac3{128}$, and emitted bits 1, 0, which do not agree. The string 1010 has transitions flip, flip, flip, probability $\tfrac1{128}$, and emitted bits 1, 1, which agree.

The total is $\tfrac8{128}=\tfrac1{16}$. Therefore:

$$
\Pr[\text{emitted bits agree}\mid A_0=A_1=1]=\frac{2/128}{8/128}=\frac14\ne\frac12 .
$$

The reason is that acceptance requires $X_1=1-X_0$. $X_2$ then repeats the value of $X_1$ with a probability of $\tfrac34$, which means the next emitted bit is typically the complement of the previous one. Because $L=2$ when $N=2$, the output distribution is $00:\tfrac18$, $01:\tfrac38$, $10:\tfrac38$, and $11:\tfrac18$. Each individual bit remains uniform because $\tfrac18+\tfrac38=\tfrac12$.

### c. What fails

This fails because the emitted bits are not independent. The joint statement $\Pr[Z=z\mid L=k]=2^{-k}$ for $k\ge2$ is incorrect. When $k=2$, the most likely outputs have a probability of $\tfrac38$. This results in a min-entropy of $\log_2\tfrac83\approx1.42$ bits rather than 2. The proof in 2b required independent pairs, but the dependence between $X_{2i+1}$ and $X_{2i+2}$ eliminates that independence.

The per-bit guarantee $\Pr[B_i=1\mid A_i=1]=\tfrac12$ remains valid. This requires only that $\Pr[P_i=01]=\Pr[P_i=10]$ within each pair, which is still the case. Complementing every bit also does not change the distribution of this source. Because that operation maintains the acceptance pattern while complementing every output bit, each output bit remains uniform for any given pattern. The acceptance events remain independent because $A_i$ represents the flip at transition $2i\to2i+1$, and these flips are independent. The failure results only from the content of the bits.

A test that only checks individual output bits for bias would pass this source. This is because the probability $\Pr[B_i=1\mid A_i=1]=\tfrac12$ remains true. However, the output does not meet the joint-uniformity guarantee required by Problem 2. A passed bias test does not prove that the output of an extractor is safe to use. Such a test only verifies the marginal guarantee and fails to check the independence guarantee.

## 5. Yield

A pair is accepted when it is $01$ or $10$: $\Pr[A_i=1]=(1-p)p+p(1-p)=2p(1-p)$. By linearity, $\mathbb E[L]=2Np(1-p)$ from $2N$ input bits, so the yield is $p(1-p)$ output bits per input bit.

At $p=0.50$, the yield $p(1-p)$ is 0.2500 against $H(p)=1.0000$, a ratio of 25.0 percent. At $p=0.75$, the yield is 0.1875 against $H(p)=0.8113$, a ratio of 23.1 percent. At $p=0.99$, the yield is 0.0099 against $H(p)=0.0808$, a ratio of 12.3 percent. At its best, VN keeps a quarter of the entropy, and the fraction drops as the bias increases.

VN keeps only the output bit of accepted pairs and throws away two other things: whether a pair was accepted at all, and, for a rejected pair, whether it was $00$ or $11$. Both discarded quantities depend on $p$ and therefore carry leftover entropy that $H(p)$ counts but the output does not. This loss grows with the bias, because rejection becomes both more likely and more informative about $p$ as $p$ moves away from $\tfrac12$, which is why the yield-to-entropy ratio falls from 25.0 percent at $p=0.50$ to 12.3 percent at $p=0.99$.

What a rejected $00$ reveals: $\Pr[00\mid\text{rejected}]=\dfrac{(1-p)^2}{(1-p)^2+p^2}$, which depends on $p$. The ratio of $00$ to $11$ counts estimates $\bigl((1-p)/p\bigr)^2$. Rejected pairs provide information about the bias, and a $00$ result is evidence that $p<\tfrac12$. Accepted pairs do not provide information about $p$ in their content, because $01$ and $10$ are equally likely for every $p$. This is why the output is uniform. VN discards every part of the input whose distribution depends on the unknown $p$. This removes the bias, and it also removes the entropy in those parts.

## 6. Scope of the guarantee

Construction: the sets $f^{-1}(0)$ and $f^{-1}(1)$ divide $\{0,1\}^n$ into two parts. One of these parts, which we will call $f^{-1}(b)$, contains at least $2^{n-1}$ elements. We select a subset $S$ of $f^{-1}(b)$ such that $|S|=2^{n-1}$. Let $X$ be a random variable distributed uniformly over $S$. The maximum probability $\max_x\Pr[X=x]$ is $2^{-(n-1)}$, which means $H_\infty(X)=n-1$. Under these conditions, $f(X)=b$ occurs with a probability of 1. The statistical distance from a uniform bit is $\tfrac12$, which is the maximum possible value for a single bit. Because $f$ was chosen arbitrarily, every deterministic function fails to produce a uniform result on at least one source with min-entropy $n-1$. No deterministic function can extract a single nearly uniform bit from every source in this class. This conclusion also applies to any lower entropy threshold, as those classes include this specific source.

Reconciling with Problem 2: VN is not intended to work for every high-min-entropy source. It works for a specific class of sources consisting of independent pairs where each pair has equal bias. The adversarial $X$ mentioned previously does not belong to this class. VN relies on the symmetry $\Pr[01]=\Pr[10]$ found within its class rather than relying on entropy levels. The membership in this class is the relevant factor instead of the total min-entropy. For example, an i.i.d. source with $p=0.99$ has low min-entropy, yet VN still produces a uniform output. Problems 3 and 4 demonstrate that VN fails when sources fall outside this class. Deterministic extraction can only be performed for specific classes such as i.i.d., independent-bit, bit-fixing, or multiple independent sources. It is never possible for all sources with min-entropy $k$.

Seeded extractors: a seeded extractor $\mathrm{Ext}:\{0,1\}^n\times\{0,1\}^d\to\{0,1\}^m$ uses a short uniform seed $S$ that is independent of $X$, and guarantees that for every $X$ with $H_\infty(X)\ge k$, $\mathrm{Ext}(X,S)$ is close to uniform. The seed defeats the argument above: that argument chose the bad source after $f$ was fixed, but with an independent seed the source must be fixed before the seed is drawn, so it cannot be built to fool that particular seed. What the seed adds is exactly what VN and every deterministic $f$ lack: a fresh, independent random string that lets one function work for every source of a given min-entropy, at the cost of consuming some genuinely random bits to produce it.