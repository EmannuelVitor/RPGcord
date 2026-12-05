# Ambiente de testes do Cantinho do RPG da Yoru

App à parte, só para experimentar o núcleo. **Não é o app final** e não toca no Yoru.

Uma janela com três pessoas (mestre, Ana e Beto) no mesmo processo, ligadas por uma rede de mentira. Dá para:

- tirar qualquer um da rede e ver a fila e a volta;
- criar e editar fichas, rolar dados, mexer na iniciativa e no diário;
- criar criaturas e NPCs (só aparecem no mestre) e compartilhar notas;
- usar o mapa: enviar imagem, arrastar pinos, cobrir com névoa e revelar clicando, esconder pinos e
  cenários, travar, limitar o movimento, pôr luzes (arraste o ☼) e tirar jogadores da cena;
- remover e readicionar jogadores;
- fazer cópia de segurança e restaurar num "aparelho novo" do mestre.

A mesa é salva em `%APPDATA%app.yoru.cantinho.teste` e volta ao reabrir (todos voltam na rede; a cópia
de segurança feita pelo botão não é guardada). **Recomeçar** apaga a mesa salva.

## Jogar pela rede

1. No PC do mestre: escreva um nome, clique em **Abrir mesa na rede** e copie o código.
2. No outro PC (ou em outra janela do app): escreva um nome, cole o código e **Entrar com código**.
3. O mestre confere o número e clica em **Aceitar**.

Os dois PCs precisam estar na mesma rede. Na primeira vez, o Windows pode perguntar se o app pode
receber conexões: sem permitir em redes privadas, outro PC não alcança o mestre. Se o endereço do mestre
mudar, é preciso um código novo. Testado com duas janelas no mesmo PC; **entre dois PCs ainda não**.

## Abrir (Windows)

Na raiz do repositório:

```powershell
cargo run --manifest-path cantinho/apps/teste/src-tauri/Cargo.toml
```

A primeira compilação baixa e compila o Tauri e leva alguns minutos. É preciso ter Rust e o WebView2.

## Onde está cada coisa

| Parte | Lugar |
|---|---|
| A bancada (três aparelhos e a rede), com testes | `cantinho/crates/cantinho-lab` |
| A janela Tauri | `src-tauri/` (workspace próprio, fora do `cargo test` do núcleo) |
| A tela | `ui/` (HTML e JavaScript simples, sem etapa de build) |

Android não é testado aqui.
