//! The public statement "PG(5,9) has a two-colouring without a monochromatic
//! line" as a Halo2 circuit, and the check of a proof of it.

use ff::Field;
use halo2_proofs::{
    circuit::{Layouter, SimpleFloorPlanner, Value},
    pasta::{EqAffine, Fp},
    plonk::{
        keygen_vk, verify_proof, Advice, Circuit, Column, ConstraintSystem, Error, Expression,
        Fixed, SingleVerifier, VerifyingKey,
    },
    poly::{commitment::Params, Rotation},
    transcript::{Blake2bRead, Challenge255},
};

pub mod geometry;
use geometry::{bases, block, local_lines, points, BLOCKS, LOCAL, POINTS, WIDTH};

/// The circuit has 2^K rows.
pub const K: u32 = 13;
/// Labels per row in the first part, where each point has its own cell.
pub const LEAD: usize = 130;
pub const LABEL_ROWS: usize = POINTS / LEAD;
/// Lines per certificate cell.
pub const GROUP: usize = 7;
pub const CERTIFICATES: usize = LOCAL / GROUP;

const _: () = assert!(LABEL_ROWS * LEAD == POINTS && CERTIFICATES * GROUP == LOCAL);

#[derive(Clone, Debug)]
pub struct Config {
    pub label: Vec<Column<Advice>>,
    pub certificate: Vec<Column<Advice>>,
    pub label_row: Column<Fixed>,
    pub block_row: Column<Fixed>,
}

/// The public statement. It carries no assignment of labels.
#[derive(Clone, Copy, Default)]
pub struct Statement;

impl Circuit<Fp> for Statement {
    type Config = Config;
    type FloorPlanner = SimpleFloorPlanner;

    fn without_witnesses(&self) -> Self {
        Self
    }

    fn configure(meta: &mut ConstraintSystem<Fp>) -> Config {
        let label: Vec<_> = (0..WIDTH).map(|_| meta.advice_column()).collect();
        for &column in &label {
            meta.enable_equality(column);
        }
        let certificate: Vec<_> = (0..CERTIFICATES).map(|_| meta.advice_column()).collect();
        let label_row = meta.fixed_column();
        let block_row = meta.fixed_column();
        let one = Expression::Constant(Fp::ONE);

        meta.create_gate("a label is 0 or 1", |m| {
            let on = m.query_fixed(label_row);
            label[..LEAD]
                .iter()
                .map(|&column| {
                    let c = m.query_advice(column, Rotation::cur());
                    on.clone() * c.clone() * (c - one.clone())
                })
                .collect::<Vec<_>>()
        });

        meta.create_gate("no line of the block has one colour", |m| {
            let on = m.query_fixed(block_row);
            let c: Vec<_> = label
                .iter()
                .map(|&column| m.query_advice(column, Rotation::cur()))
                .collect();
            local_lines()
                .chunks_exact(GROUP)
                .zip(&certificate)
                .map(|(group, &column)| {
                    let mut product = m.query_advice(column, Rotation::cur());
                    for l in group {
                        let others = l[2..]
                            .iter()
                            .fold(c[l[1]].clone(), |s, &k| s + c[k].clone());
                        product = product * (others - c[l[0]].clone() * Fp::from(9));
                    }
                    on.clone() * (product - one.clone())
                })
                .collect::<Vec<_>>()
        });

        Config {
            label,
            certificate,
            label_row,
            block_row,
        }
    }

    fn synthesize(&self, config: Config, mut layouter: impl Layouter<Fp>) -> Result<(), Error> {
        layouter.assign_region(
            || "labels and blocks",
            |mut region| {
                let on = || Value::known(Fp::ONE);
                let mut cell = vec![None; 9usize.pow(6)];
                for (n, p) in points(6).enumerate() {
                    let (row, k) = (n / LEAD, n % LEAD);
                    if k == 0 {
                        region.assign_fixed(|| "label row", config.label_row, row, on)?;
                    }
                    let label = Value::<Fp>::unknown;
                    let a = region.assign_advice(|| "label", config.label[k], row, label)?;
                    cell[p] = Some(a.cell());
                }
                let mut row = LABEL_ROWS;
                for (x, y) in bases(4) {
                    region.assign_fixed(|| "block row", config.block_row, row, on)?;
                    for (&column, p) in config.label.iter().zip(block(x, y)) {
                        let label = Value::<Fp>::unknown;
                        let a = region.assign_advice(|| "copy", column, row, label)?;
                        region.constrain_equal(cell[p].unwrap(), a.cell())?;
                    }
                    row += 1;
                }
                assert_eq!(row, LABEL_ROWS + BLOCKS);
                Ok(())
            },
        )
    }
}

/// Commitment parameters and verification key, both recomputed from public data.
pub fn setup() -> (Params<EqAffine>, VerifyingKey<EqAffine>) {
    let params = Params::new(K);
    let vk = keygen_vk(&params, &Statement).expect("the statement fits the domain");
    (params, vk)
}

/// Accepts exactly the byte strings that are a complete valid proof.
pub fn check(params: &Params<EqAffine>, vk: &VerifyingKey<EqAffine>, proof: &[u8]) -> bool {
    let mut rest = proof;
    let mut transcript = Blake2bRead::<_, _, Challenge255<_>>::init(&mut rest);
    let strategy = SingleVerifier::new(params);
    verify_proof(params, vk, strategy, &[&[]], &mut transcript).is_ok() && rest.is_empty()
}

/// Altered copies of a proof. None of them may be accepted.
pub fn altered(proof: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    let n = proof.len();
    let flip = |k: usize| {
        let mut p = proof.to_vec();
        p[k] ^= 1;
        p
    };
    let mut swapped = proof.to_vec();
    swapped[..64].rotate_left(32);
    vec![
        ("first byte changed", flip(0)),
        ("byte at one quarter changed", flip(n / 4)),
        ("middle byte changed", flip(n / 2)),
        ("byte at three quarters changed", flip(n / 4 * 3)),
        ("last byte changed", flip(n - 1)),
        ("first two elements exchanged", swapped),
        ("last byte removed", proof[..n - 1].to_vec()),
        ("last element removed", proof[..n - 32].to_vec()),
        ("one byte appended", [proof, &[0]].concat()),
        ("empty", vec![]),
    ]
}

#[cfg(test)]
mod tests {
    /// The difference in the block gate vanishes exactly for one-colour lines.
    #[test]
    fn difference() {
        for word in 0u32..1 << 10 {
            let c: [i32; 10] = std::array::from_fn(|k| (word >> k & 1) as i32);
            let d = c[1..].iter().sum::<i32>() - 9 * c[0];
            assert!(d.abs() <= 9);
            assert_eq!(d == 0, word == 0 || word == 1023);
        }
    }
}
