# A two-colourability certificate for PG(5,9)

This package verifies a Halo2 zero-knowledge proof that the points of the projective space PG(5,9) can be coloured with two colours such that no line has only one colour. It follows that χ₉(6) = 2. The result holds under the correctness and soundness assumptions of the specified Halo2 implementation. The privacy of the colouring rests on the zero-knowledge property of the same proof system.

The package contains the proof, the verifier source and pinned dependencies. It does not contain a colouring, a description of one, a search routine, a proving key or a proof generator. The constraints are fixed by the public geometry.

Priority claim: subject to the proof-system assumptions above, this is to our knowledge, as of 25 December 2026, the first determination of χ₉(6). The bounds implied by the published results we consulted were 2 ≤ χ₉(6) ≤ 3. The consequence below improves the leading coefficient of the published bound χ₉(n) ≤ 2n/9+O(1) from 2/9 to 1/5. Released by KΛRMA Research. First public release: 25 December 2026 (UTC), [doi:10.5281/zenodo.25627299](https://doi.org/10.5281/zenodo.25627299).

## Independent check

Use a 64-bit system, Rust 1.88 or later, and Cargo. The package pins dependencies in Cargo.lock. Cargo fetches public crates unless cached. From this directory run

```
cargo test --locked --release
cargo run --locked --release --bin verify -- pg59.proof --test
```

Both commands must exit successfully. The second prints `ACCEPT PG(5,9) two-colourability` and `10 negative checks passed`. These checks change, exchange, remove or append parts of the proof and require a rejection each time.

The verifier exits with 0 for an accepted proof, with 1 and the word `REJECT` for a rejected or unreadable file, and with 2 for wrong arguments. It recreates the commitment parameters and the verification key locally from the source. No key or claimed result is read from a file. There is no trusted setup.

A local run of the compiled verifier took about 12 seconds on a 12-core desktop (about 120 seconds of processor time) and 0.5 GiB of memory. The geometry tests need about 0.3 GiB. Compilation has different requirements. `SHA256SUMS` lists the other files of the package.

The proof is randomized and was generated with fresh randomness from the operating system. It is not bound to a date or an author.

## Statement

Let V be the six-dimensional vector space over GF(9). A point is a one-dimensional subspace of V and a line is a two-dimensional subspace. PG(5,9) has 66,430 points and 49,031,983 lines, with ten points on each line. The claim is that a map from the points to {0,1} exists that is constant on no line.

Write GF(9) = GF(3)[i]/(i²+1) and let the digit a+3b stand for a+bi. Vectors are written in base 9. Each point is represented by its vector whose highest nonzero digit is 1. A line has a unique reduced basis (x,y): the highest digits of x and y are 1 at positions i > j, and x has digit 0 at position j. Its points are y and x+ty for t in GF(9).

The unit test `pairs_once` lists all lines and confirms that every one of the 2,206,439,235 unordered pairs of points lies on exactly one of them.

## Public cover

Let U be the subspace spanned by the two lowest coordinate vectors. This choice does not depend on any colouring. The quotient V/U has dimension four and therefore 7,462 two-dimensional subspaces B. The inverse image of B in V has dimension four. Its projective space, called a block, is a copy of PG(3,9) with 820 points and 7,462 lines.

Every line of PG(5,9) lies in a block: its image in V/U has dimension at most two and is contained in some B. Conversely, every line of a block is a line of PG(5,9). So a colouring has no one-colour line exactly when no block has one.

The counts agree. A line whose image has dimension two lies in one block, and there are 7,462·9⁴ = 48,958,182 of them. A line that meets U in one point lies in 91 blocks, and there are 820·90 = 73,800 of them. The line U itself lies in all 7,462 blocks. The sum of the three numbers of lines is 49,031,983, and with multiplicity it is 7,462². The unit test `complete_cover` builds all blocks and confirms that they contain every line and nothing else.

## Circuit

The constraint field is the Pasta field Fp. GF(9) is used only to index points and lines.

1. The first 511 rows hold one private label c for each of the 66,430 points, 130 in each row. The constraint c(c−1) = 0 forces c to be 0 or 1.
2. Each of the next 7,462 rows holds the 820 labels of one block. A copy constraint ties every such cell to the label of the same point in the first part, 6,118,840 constraints in total. All blocks therefore speak about one global colouring.
3. For a line with labels c₀,…,c₉ put δ = c₁+…+c₉−9c₀. If c₀ = 0, then δ = 0 only when all labels are 0. If c₀ = 1, then δ = 0 only when all labels are 1. Since |δ| ≤ 9, there is no wraparound in Fp. So δ vanishes exactly for a one-colour line. The unit test `difference` checks all 1,024 words.
4. The 7,462 lines of a block are divided into 1,066 groups of seven. Each group has a private cell z with zδ₁δ₂⋯δ₇ = 1. Such a z exists exactly when none of the seven lines has one colour.

Fixed selectors enable these constraints on the intended rows only. The circuit uses 7,973 of 8,192 rows, 1,886 private columns and constraints of degree nine. All lines are checked by this single proof. There is no public input, because the whole statement is part of the circuit.

An assignment that satisfies the circuit gives a colouring without a one-colour line, by steps 1 to 4 and the cover. The converse holds as well.

## Consequence

One colour is not enough, because PG(5,9) contains a line. With the certificate this gives χ₉(6) = 2. Here χ_q(n) is the least number of colours for the points of PG(n−1,q) without a one-colour line, and R_q(2;k) is the least n such that every k-colouring of the points of PG(n−1,q) has a one-colour line.

[Bishnoi, Cames van Batenburg and Ravi, The chromatic number of finite projective spaces, Lemma 2](https://arxiv.org/pdf/2512.01760v3#page=7) states χ_q(n) ≤ χ_q(d)+χ_q(n+1−d)−1 for 1 ≤ d ≤ n−1. With q = 9 and d = 6 this gives χ₉(n) ≤ χ₉(n−5)+1 for n ≥ 7. Restriction to subspaces gives χ₉(n) = 2 for 2 ≤ n ≤ 6. By induction

- χ₉(n) ≤ ⌈(n+4)/5⌉ for all n ≥ 2, and
- R₉(2;k) ≥ 5k−3 for all k ≥ 2, because χ₉(5k−4) ≤ k.

For comparison, [T. S. Tomar, New small values and recursive bounds for colourings of finite projective spaces, Hexagon, Theorem 1.1](https://hexagonmath.org/2612.06318v1) gives χ₉(5) = 2 and χ₉(n) ≤ ⌈(n+3)/4⌉. For n = 6 this and the trivial lower bound leave 2 ≤ χ₉(6) ≤ 3. Theorem 3 of Bishnoi, Cames van Batenburg and Ravi gives χ₉(n) ≤ 2n/9+O(1). The literature was last consulted on 25 December 2026. No optimality of the coefficient 1/5 is asserted.

[Halo2 project](https://github.com/zcash/halo2)
