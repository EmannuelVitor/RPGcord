# Cantinho do RPG para PC

O aplicativo reúne o seu perfil, as campanhas, a mesa na rede local, os participantes, a cópia
de segurança (que ainda não leva imagens), o mapa (imagem, cenários, pinos, névoa, luzes, limites e quem
está fora da cena), fichas e modelos, dados, iniciativa, diário e notas. Só o mestre tem NPCs e preparar
mesa (modelo de ficha e bestiário); ele revela aos poucos a ficha de cada pino de criatura, e os jogadores
a veem na iniciativa. A conta usa Google ou Discord. O convite de acesso libera uma conta. O código
da mesa é enviado pelo mestre para entrar na campanha. Há modo claro, trilha do YouTube para a mesa, sincronização de campanhas na nuvem,
mesa pela internet e chat com imagens e sussurros.

Na aba **Chat**, abra a paleta **Minha cor no chat**. Cada participante escolhe uma cor disponível
por campanha, com prévia antes de salvar. O dourado é reservado ao mestre. A cor aparece também
na lista de participantes. O mestre precisa ter a versão com suporte a cores para aceitar a mudança.
O rascunho de cada sussurro fica separado do chat geral enquanto o painel estiver aberto.

## Biblioteca e mesa

Pressione **Ctrl + K** na biblioteca para buscar pelo nome da campanha. Os filtros separam
as mesas por papel e a vista alterna entre grade e lista. Selecione uma das quatro capas
ao criar a campanha ou use **Trocar capa**. A preferência visual fica neste PC.

Arraste a borda esquerda do painel lateral da mesa ou use as setas do teclado com a borda
em foco. Um clique duplo restaura a largura padrão. Para liberar o mapa, clique novamente
na ferramenta ativa ou feche o painel pelo botão no canto direito.

## Desenhos vetoriais

As ilustrações e o ícone do aplicativo têm fontes SVG. Consulte o [mapa dos arquivos](capturas/artes.md).
A página de convite precisa de `convite/lua.svg` junto de `convite/index.html`.

## Galeria de PC

Depois de instalar as dependências, rode `npm run capturas` em `cantinho/apps/desktop`. O comando
gera os PNGs de 1280 × 820 e a galeria portátil `dist-capturas/index.html`. Use as setas para mudar
de tela e clique na imagem para ampliá-la. Para refazer apenas um PNG, use, por exemplo,
`npm run capturas -- chat`. A galeria é remontada na execução completa.

O comando usa Edge no Windows ou Chrome nos demais sistemas. Para escolher um dos dois,
defina `CANTINHO_NAVEGADOR` como `msedge` ou `chrome`. A demonstração usa o React do app, uma
campanha fictícia e respostas simuladas do Tauri, sem precisar de conta ou dados do Supabase.
Ela verifica o seletor de cores, a troca de conversa, a ampliação de imagem, a cópia de códigos
e os painéis estreitos. O link de convite usa a página de `cantinho/convite/` com `?previa`,
que mantém o botão de abrir o app e evita o redirecionamento automático.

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

Novas instalações usam `%APPDATA%\app.cantinho.rpg`. Se o perfil só existe na pasta
anterior do Cantinho, o app continua usando essa pasta e o mesmo registro de conta, sem
copiar nem mover arquivos. Em compilação de desenvolvimento, a variável
`CANTINHO_DADOS` escolhe outra pasta, para abrir duas janelas no mesmo PC.

## Onde está cada coisa

| Parte | Lugar |
|---|---|
| Estado do aplicativo, sem tela, com testes | `cantinho/crates/cantinho-app` |
| A janela Tauri | `src-tauri/` (workspace próprio) |
| Ponte com o Rust, tipos e tradução de erros | `src/core/` |
| Telas | `src/home/`, `src/table/`, peças em `src/ui/` |
| O mapa | `src/map/` (as contas, com testes, em `geometry.ts`) |
| Fichas, dados, iniciativa e chat | `src/game/` |
| Conta e convites de acesso | `src/account/` |
| Cenários de demonstração e galeria | `capturas/` |
| Diário, notas, NPCs, bestiário e inimigos | `src/prep/` |
| Cores e fontes do tema Noite | `src/theme.css` |
