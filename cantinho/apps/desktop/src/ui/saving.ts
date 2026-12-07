// As gravações dos campos em andamento, para a janela não fechar no meio delas.
const pending = new Set<Promise<unknown>>();

/** Grava e diz se deu certo; `false` é o que `run` devolve quando a ação falha. */
export async function save(write: () => unknown): Promise<boolean> {
  const writing = Promise.resolve(write());
  pending.add(writing);
  try {
    return (await writing) !== false;
  } finally {
    pending.delete(writing);
  }
}

/** Espera o que está sendo gravado, mas nunca além do limite. */
export const flush = (limit = 3000) => Promise.race([Promise.allSettled(pending), new Promise((done) => setTimeout(done, limit))]);
