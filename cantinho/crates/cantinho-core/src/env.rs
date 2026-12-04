//! O que vem de fora: horário e bytes aleatórios.

/// Fonte de bytes aleatórios fornecida por quem chama.
pub trait Entropy {
    fn fill(&mut self, buf: &mut [u8]);
}

pub struct Env<'a> {
    pub now_ms: u64,
    pub entropy: &'a mut dyn Entropy,
}

/// Bytes em sequência, para testes.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Default)]
pub struct FixedEntropy(pub u8);

#[cfg(any(test, feature = "test-support"))]
impl Entropy for FixedEntropy {
    fn fill(&mut self, buf: &mut [u8]) {
        for byte in buf {
            *byte = self.0;
            self.0 = self.0.wrapping_add(1);
        }
    }
}
