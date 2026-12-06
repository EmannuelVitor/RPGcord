# Cantinho do RPG da Yoru: app de PC

A tela de verdade, ainda em construção. Já tem o seu nome, as campanhas, a mesa na rede local, os
participantes, a cópia de segurança (que ainda não leva imagens) e o mapa: imagem, cenários, pinos, névoa,
luzes, limites e quem está fora da cena. Fichas, dados, iniciativa e o resto vêm nas próximas.

## Abrir (Windows)

É preciso ter Rust, Node.js e o WebView2. Na raiz do repositório:

```powershell
npm --prefix cantinho/apps/desktop install
```

```powershell
npm --prefix cantinho/apps/desktop run build
```

```powershell
cargo run --manifest-path cantinho/apps/desktop/src-tauri/Cargo.toml
```

A janela usa o que o `build` gerou: depois de mudar a tela, rode-o de novo.

Os dados ficam em `%APPDATA%\app.yoru.cantinho`. Em compilação de desenvolvimento, a variável
`CANTINHO_DADOS` escolhe outra pasta, para abrir duas janelas no mesmo PC.

## Onde está cada coisa

| Parte | Lugar |
|---|---|
| Estado do aplicativo, sem tela, com testes | `cantinho/crates/cantinho-app` |
| A janela Tauri | `src-tauri/` (workspace próprio) |
| Ponte com o Rust, tipos e tradução de erros | `src/core/` |
| Telas | `src/home/`, `src/table/`, peças em `src/ui/` |
| O mapa | `src/map/` (as contas, com testes, em `geometry.ts`) |
| Cores e fontes copiadas do Yoru | `src/theme.css` |
