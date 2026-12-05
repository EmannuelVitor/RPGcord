# Cantinho do RPG da Yoru: núcleo

Backend em Rust. Desenho em `docs/superpowers/specs/2026-11-30-cantinho-nucleo-design.md`.

| Crate | Papel |
|---|---|
| `cantinho-core` | Regras, permissões, visão de cada pessoa, protocolo, autoridade (mestre) e réplica (jogador). Sem disco, rede, relógio ou sorteio próprios |
| `cantinho-store` | Gravação atômica por chave |
| `cantinho-host` | A única porta das interfaces: grava antes de adotar o estado e de enviar |

## Verificação

Nesta pasta:

```powershell
cargo fmt --check
```

```powershell
cargo clippy --all-targets -- -D warnings
```

```powershell
cargo test
```

## Contrato do host

1. `Host::open(identidade, armazenamento, relógio, sorteio)`.
2. `create_campaign` (mestre) ou `join_campaign(campanha, mestre)` (jogador).
3. `execute(campanha, comando)` devolve o ID do comando.
4. O transporte esvazia `take_outbox`, entrega o que chega em `receive(quem, bytes)` e avisa
   `peer_connected(quem)` quando um par fica alcançável.
5. A interface lê `snapshot` e `take_events`. Erros são códigos (`ErrorCode`); o texto é dela.

### O que o transporte precisa garantir

- **Autenticar** o par: o núcleo confia no `quem` recebido.
- Cifrar o canal.
- Chamar `peer_connected` a cada conexão ou reconexão, nos jogadores. Mensagem perdida só é
  reposta nesse momento (ou pela próxima que chegar, no caso da visão).

## Ainda não validado

Android (nada foi compilado nem executado nele), rede (não há transporte) e telas (não existem).
Iniciativa, bestiário, NPCs, diário, notas, cópia de segurança, mapa e imagens são das próximas fases.
