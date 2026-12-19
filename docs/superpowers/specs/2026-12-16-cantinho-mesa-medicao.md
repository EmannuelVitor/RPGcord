# Medição: a mesa pela internet cabe no plano gratuito do Supabase?

16/12/2026. **Cabe.**

## Como foi medido

Uma sessão simulada com os `Host` de verdade: mestre e 5 jogadores, mapa com fundo de 1,5 MB e 8 pinos com imagem de
150 KB, 600 movimentos, 300 rolagens, 100 edições de ficha e 2 reconexões de cada jogador. Contados os quadros do motor,
em pedaços de 160 KiB, com base64 no fio.

| Parte da sessão | Mensagens enviadas | Contadas pelo Supabase (envio + entrega) | No fio |
|---|---|---|---|
| Entrada dos 5, baixando as imagens | 210 | 420 | 24,1 MB |
| 600 movimentos | 3.000 | 6.000 | 3,5 MB |
| 300 rolagens | 2.100 | 4.200 | 1,7 MB |
| 100 edições de ficha | 700 | 1.400 | 0,5 MB |
| 2 reconexões de cada | 20 | 40 | 0,8 MB |
| Sinais de vida, 3 h, a cada 15 s, se ninguém fizesse nada (estimado) | 7.200 | 14.400 | ~1,5 MB |
| **Total** | **~13.200** | **~26.500** | **~32 MB** |

## Contra o plano gratuito

Números lidos em 16/12/2026 em <https://supabase.com/docs/guides/realtime/limits> e <https://supabase.com/pricing>.

| Limite | Gratuito | Uma sessão | Folga |
|---|---|---|---|
| Mensagens por mês | 2.000.000 | ~26.500 | ~75 sessões por mês |
| Tráfego por mês (projeto todo) | 5 GB | ~32 MB | ~150 sessões por mês |
| Conexões simultâneas | 200 | 6 | ~33 mesas ao mesmo tempo |
| Tamanho por mensagem | 256 KB | ~215 KB por pedaço | ok |
| Mensagens por segundo (projeto todo) | 100 | rajada na entrada | **precisa de cadência** |

## Decisões para a Task 5

- Pedaço de 160 KiB antes do base64.
- Cada aparelho envia no máximo 20 mensagens por segundo (rajada de 10). Acima de 100/s o Supabase derruba as conexões,
  e o limite é do projeto inteiro. Com isso, a primeira entrada de 5 jogadores com mapa leva uns 10 segundos para carregar.
- Várias mesas carregando mapa no mesmo segundo ainda podem bater nos 100/s: a conexão cai e reconecta. Se isso
  aparecer no uso, é o primeiro motivo para o plano pago.
