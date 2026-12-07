# Cantinho do RPG da Yoru: núcleo

Backend em Rust. Desenho em `docs/superpowers/specs/2026-11-30-cantinho-nucleo-design.md`.

| Crate | Papel |
|---|---|
| `cantinho-core` | Regras, permissões, visão de cada pessoa, protocolo, autoridade (mestre) e réplica (jogador). Sem disco, rede, relógio ou sorteio próprios |
| `cantinho-store` | Gravação atômica por chave |
| `cantinho-lan` | Jogo pela rede local: identidade, código de entrada, canal Noise, aceitação e reconexão |
| `cantinho-host` | A única porta das interfaces: grava antes de adotar o estado e de enviar |
| `cantinho-app` | Estado do aplicativo sobre o host e a rede, sem tela: nome, campanhas, mesa aberta |

O app de PC está em `apps/desktop` (veja o README de lá); a bancada de testes, em `apps/teste`.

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
6. A nota de cada pessoa passa por `save_note`: sem compartilhar, não sai do aparelho.
7. `Snapshot::secrets` (bestiário e NPCs) só vem preenchido no aparelho do mestre.
8. `export_backup` e `restore_backup` são do mestre. **O arquivo não é cifrado**, contém os segredos
   dele e não leva as notas dos jogadores: numa restauração em aparelho novo, cada um salva a sua de novo.

### O que o transporte precisa garantir

- **Autenticar** o par: o núcleo confia no `quem` recebido.
- Cifrar o canal.
- Chamar `peer_connected` a cada conexão ou reconexão, nos jogadores. Mensagem perdida só é
  reposta nesse momento (ou pela próxima que chegar, no caso da visão).

## Ainda não validado

O app Android (`apps/android`, ponte em `crates/cantinho-android`) só rodou no emulador: a rede entre
aparelhos de verdade, num Wi-Fi, ainda não foi testada.

### Android em segundo plano

Não há serviço em segundo plano. Fora da tela, o Android pode pausar ou encerrar o app, e a conexão cai:

- **Jogador:** o mestre o dá como fora depois de uns 45 s sem sinal. Ao voltar, o app reconecta sozinho
  (no emulador, em cerca de 15 s; até perceber a queda a tela ainda pode dizer "Na mesa").
- **Mestre:** os jogadores ficam sem conexão e tentando de novo enquanto o app está fora da tela. Se o
  sistema encerrar o app, a mesa precisa ser aberta de novo.

Para testar com o outro lado no PC: `cargo run -p cantinho-android --example mesa` (instruções no arquivo).
### Imagens

A interface reduz a imagem (WebP, até 4096 px e 3 MB) e a entrega a `add_image`, que devolve a
referência para usar na cena, no pino ou no cenário. O host do jogador pede sozinho o que falta na
visão dele e confere o conteúdo pelo SHA-256; `image(hash)` devolve os bytes.

Limites conhecidos: a cópia de segurança **não leva as imagens**; apagar uma campanha não apaga as
imagens guardadas; um pedido perdido só é repetido ao reconectar.

## Rede local

`Master::open` devolve um código; `Player::join` entra com ele e aguarda o mestre aceitar. Quem usa age no
`Host` compartilhado e chama `flush`. Só aceita endereços de rede local; a chave de cada aparelho fica em
um arquivo **sem cifra**. Testado no próprio computador; **entre dois PCs ainda não foi validado**, e a
branch ainda não passou por revisão independente de segurança.
