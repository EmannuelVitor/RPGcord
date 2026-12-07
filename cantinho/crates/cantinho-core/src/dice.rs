//! Rolagem de dados.

use serde::{Deserialize, Serialize};

use crate::{env::Entropy, error::ErrorCode};

pub const DICE: [u16; 7] = [4, 6, 8, 10, 12, 20, 100];
const MAX_QUANTITY: u8 = 20;
const MAX_MODIFIER: i32 = 999;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollMode {
    Sum,
    Highest,
    Lowest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollSpec {
    pub sides: u16,
    pub quantity: u8,
    pub modifier: i32,
    pub mode: RollMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub results: Vec<u16>,
    pub value: u32,
    pub total: i64,
}

fn resolve(results: &[u16], mode: RollMode) -> u32 {
    let values = results.iter().map(|&r| u32::from(r));
    match mode {
        RollMode::Sum => values.sum(),
        RollMode::Highest => values.max().unwrap_or(0),
        RollMode::Lowest => values.min().unwrap_or(0),
    }
}

/// Um valor de 1 a `faces`. A cauda do intervalo é descartada para não enviesar o resto da divisão.
fn roll_one(faces: u16, entropy: &mut dyn Entropy) -> u16 {
    let faces = u64::from(faces);
    let limit = ((1u64 << 32) / faces) * faces;
    loop {
        let mut buf = [0; 4];
        entropy.fill(&mut buf);
        let value = u64::from(u32::from_le_bytes(buf));
        if value < limit {
            // o resto é menor que o número de faces, que veio de um u16
            return (value % faces) as u16 + 1;
        }
    }
}

/// Rola e devolve também a especificação já presa aos limites.
pub fn roll(spec: &RollSpec, entropy: &mut dyn Entropy) -> Result<(RollSpec, Outcome), ErrorCode> {
    if !DICE.contains(&spec.sides) {
        return Err(ErrorCode::Invalid);
    }
    let spec = RollSpec {
        quantity: spec.quantity.clamp(1, MAX_QUANTITY),
        modifier: spec.modifier.clamp(-MAX_MODIFIER, MAX_MODIFIER),
        ..*spec
    };
    let results: Vec<u16> = (0..spec.quantity)
        .map(|_| roll_one(spec.sides, entropy))
        .collect();
    let value = resolve(&results, spec.mode);
    let total = i64::from(value) + i64::from(spec.modifier);
    Ok((
        spec,
        Outcome {
            results,
            value,
            total,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::env::FixedEntropy;

    fn spec(sides: u16, quantity: u8, modifier: i32) -> RollSpec {
        RollSpec {
            sides,
            quantity,
            modifier,
            mode: RollMode::Sum,
        }
    }

    struct Scrambled(u64);
    impl Entropy for Scrambled {
        fn fill(&mut self, buf: &mut [u8]) {
            for byte in buf {
                self.0 ^= self.0 << 13;
                self.0 ^= self.0 >> 7;
                self.0 ^= self.0 << 17;
                *byte = (self.0 >> 24) as u8;
            }
        }
    }

    struct Words(Vec<u32>, usize);
    impl Entropy for Words {
        fn fill(&mut self, buf: &mut [u8]) {
            buf.copy_from_slice(&self.0[self.1].to_le_bytes());
            self.1 += 1;
        }
    }

    #[test]
    fn resolves_every_mode() {
        assert_eq!(resolve(&[2, 8, 5], RollMode::Sum), 15);
        assert_eq!(resolve(&[2, 8, 5], RollMode::Highest), 8);
        assert_eq!(resolve(&[2, 8, 5], RollMode::Lowest), 2);
    }

    #[test]
    fn rejects_unknown_die() {
        for sides in [0, 1, 2, 7, 1000] {
            assert_eq!(
                roll(&spec(sides, 1, 0), &mut FixedEntropy(0)).unwrap_err(),
                ErrorCode::Invalid
            );
        }
    }

    #[test]
    fn clamps_quantity_and_modifier() {
        let (s, o) = roll(&spec(6, 0, 5000), &mut FixedEntropy(0)).unwrap();
        assert_eq!((s.quantity, s.modifier, o.results.len()), (1, 999, 1));
        let (s, o) = roll(&spec(6, 200, -5000), &mut FixedEntropy(0)).unwrap();
        assert_eq!((s.quantity, s.modifier, o.results.len()), (20, -999, 20));
    }

    #[test]
    fn stays_inside_die() {
        let mut entropy = Scrambled(1);
        for sides in [20, 100] {
            let mut seen = std::collections::BTreeSet::new();
            for _ in 0..1000 {
                let (_, o) = roll(&spec(sides, 1, 0), &mut entropy).unwrap();
                assert!((1..=sides).contains(&o.results[0]));
                seen.insert(o.results[0]);
            }
            if sides == 20 {
                assert_eq!(seen.len(), 20);
            }
        }
    }

    #[test]
    fn rejection_sampling_skips_biased_tail() {
        let mut entropy = Words(vec![u32::MAX, 0], 0);
        let (_, o) = roll(&spec(6, 1, 0), &mut entropy).unwrap();
        assert_eq!((o.results[0], entropy.1), (1, 2));
    }

    #[test]
    fn total_adds_modifier() {
        let (_, o) = roll(&spec(8, 3, -3), &mut FixedEntropy(9)).unwrap();
        assert_eq!(o.total, i64::from(o.value) - 3);
        assert_eq!(
            o.value,
            o.results.iter().map(|&r| u32::from(r)).sum::<u32>()
        );
    }
}
