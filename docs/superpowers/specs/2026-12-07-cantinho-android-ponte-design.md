# Cantinho Android: a ponte Kotlin <-> Rust

Objetivo: app Android (Kotlin + Compose) que usa o MESMO núcleo Rust (`cantinho-app`), sem regra nem protocolo em Kotlin. A tela do PC já mostra o modelo: o Rust guarda tudo e a tela só pede `state` e envia comandos como JSON.

## 1. Como ligar Kotlin ao Rust

| Opção | Prós | Contras |
|---|---|---|
| UniFFI | tipos gerados | `Value`/`Id`/`Error` exigem mapeamento (UDL/derives) em todo o tipo; mais uma ferramenta e um gerador no build |
| JNI à mão | sem dependência extra | `unsafe`, nomes `Java_...`, ciclo de vida de referências; frágil |
| **JNI mínimo (crate `jni`) + JSON** | uma só forma de cruzar: `String` JSON (e `ByteArray` p/ imagens); espelha os comandos do Tauri | escrever ~20 wrappers finos |

**Recomendação: cargo-ndk + crate `jni` + JSON.** A fachada já fala `serde_json::Value` e `Serialize` (`AppState`, `Catalog`, `Error`); a tela do PC já recebe JSON. Em Kotlin basta `org.json`/kotlinx.serialization para ler. Nenhum tipo novo a manter em dois lugares. UniFFI só compensaria se a fronteira tivesse dezenas de tipos próprios, o que não é o caso.

Forma única: toda função nativa recebe/retorna `String` JSON ou `ByteArray`. Retorno de comando: `{"ok": ...}` ou `{"err": <Error serializado>}` (o `Error` do núcleo já é `Serialize`). Nenhum panic cruza: `catch_unwind` em um único helper `call()`.

## 2. Funções expostas (espelham os `#[tauri::command]`)

Handle: `open(dir: String): Long` guarda `Mutex<App>` num `static` (um app por processo, como o `State<Shared>` do Tauri); sem ponteiros no Kotlin. Funções (todas `external fun` num `object Core`):

- `state(selected: String?): String` (AppState), `catalog(): String`
- `setName`, `createCampaign(name, desc): String(Id)`, `execute(campaign, commandJson)`, `saveNote(campaign, noteJson)`, `delete`, `leave`
- Rede: `openNetwork(campaign)`, `forgetPort`, `join(code)`, `reconnect`, `disconnect`, `accept(playerId)`, `reject(playerId)`
- Imagens: `addImage(bytes, w, h): String(ImageRef)`, `image(hash): ByteArray`
- Cópias: `backup(campaign): String`, `templateFile(campaign): String` (em `ok`, o texto JSON do arquivo, como os outros comandos; o Kotlin grava em UTF-8), `restore(bytes, replace): String`

Cruzam a fronteira: `Id`/`PlayerId` como string (mesmo formato JSON do Tauri), comandos/notas como JSON opaco (Kotlin só repassa o que a UI monta, validação fica no Rust), bytes (imagens e a cópia a restaurar) como `ByteArray`. Diálogos de arquivo ficam no Kotlin (Storage Access Framework: `CreateDocument`/`OpenDocument` gravam/leem o arquivo; o Rust não sabe de caminhos externos). A confirmação de `restore` (`Error::Exists`) é guardada no ViewModel, não no Rust.

## 3. Imagens e eventos

- Eventos: `open(dir, listener)` recebe um objeto Kotlin com `fun changed()`. O `Notify` Rust guarda um `GlobalRef` + `JavaVM` e, a cada chamada (de qualquer thread), faz `attach_current_thread` e chama `changed()`. Em Kotlin: `MutableSharedFlow<Unit>` (`tryEmit`). O ViewModel coleta o fluxo e chama `state(selected)` fora da thread principal (`Dispatchers.IO`), publicando num `StateFlow<AppState>`. Igual ao `emit("changed")` + `invoke("state")` do desktop: o evento não carrega dados.
- Imagens: `image(hash)` devolve bytes (vazio se ainda não chegou). Um `ImageCache` (LruCache de `ImageBitmap` decodificado com `BitmapFactory`) por hash; o Compose usa `produceState(hash)` e recarrega quando o `changed()` chega e o hash ainda está vazio. `addImage`: o Kotlin lê a imagem escolhida (Photo Picker), mede largura/altura via `BitmapFactory.Options.inJustDecodeBounds` e passa os bytes crus.

## 4. Estrutura

```
cantinho/crates/cantinho-android/   # cdylib; deps: cantinho-app, cantinho-lan, jni, serde_json
  src/lib.rs                         # open + wrappers + call() + Notify via JNI
cantinho/apps/android/              # projeto Gradle (fora do workspace Rust, como apps/desktop)
  settings.gradle.kts, build.gradle.kts
  app/src/main/kotlin/.../Core.kt          # object Core: external funs + System.loadLibrary("cantinho_android")
  app/src/main/kotlin/.../Model.kt         # parse de AppState (data classes finas)
  app/src/main/kotlin/.../CantinhoViewModel.kt
  app/src/main/kotlin/.../ui/              # telas Compose
  app/src/main/jniLibs/                    # saída do cargo-ndk (fica no .gitignore)
```

`crates/cantinho-android` entra em `members` do workspace (o `exclude = ["apps"]` continua). Build: `cargo ndk -t arm64-v8a -t x86_64 -o apps/android/app/src/main/jniLibs build --release`, chamado por uma task Gradle `buildRust` ligada ao `preBuild`, para `gradlew installDebug` bastar. `cantinho-app` tem `#![forbid(unsafe_code)]`; o `unsafe` do JNI fica só no crate novo.

## 5. Entregas pequenas

1. **Olá núcleo**: crate com `open(dir)` + `state` + `createCampaign`; Gradle com uma tela Compose que abre a mesa em `filesDir` e lista as campanhas (botão "Nova campanha"). Roda no emulador x86_64. Prova toda a cadeia (NDK, JNI, JSON, armazenamento).
2. `Notify` -> `changed()` -> StateFlow (lista atualiza sozinha); tratamento de erros em `call()`.
3. Abrir campanha: mapa/visão (`state(selected)`), imagens (`image`/cache).
4. `execute`/`saveNote`: mover fichas, anotações.
5. Rede: `openNetwork`/`join`/`accept`/`reject`/`reconnect` (código de convite, QR depois).
6. Cópia/restauração/modelo via SAF; `addImage` com Photo Picker.
7. Tablet (layout adaptativo) e polimento; testes instrumentados do ponto 1 em diante.

## 6. Riscos

- **LAN**: Android 14+ pede `INTERNET`, `ACCESS_WIFI_STATE`, `CHANGE_WIFI_MULTICAST_STATE` se houver descoberta; `local_address()` precisa funcionar sem `getifaddrs` privilegiado (pode falhar em API 30+; fallback: UDP connect sem enviar, ou IP vindo do Kotlin via `ConnectivityManager`). O emulador fica atrás de NAT (10.0.2.x): testar mestre-jogador com `adb forward`/`reverse` ou dois emuladores com redirecionamento; teste real só em aparelho.
- **Noise/TCP**: sem problema de portar (Rust puro); atenção a Doze/segundo plano, que mata sockets: manter a mesa em primeiro plano ou usar foreground service só se for pedido. Mestre no celular: porta aberta em Wi-Fi com isolamento de clientes (AP isolation) não funciona; mensagem de erro clara.
- **Armazenamento**: `dir` = `context.filesDir` (privado, sem permissão); backup automático do Android pode copiar `identity`; excluir no `backup_rules.xml` (a chave de identidade não deve migrar de aparelho).
- **Threads/ciclo de vida**: `Notify` roda em thread do Rust após o Activity morrer; o `GlobalRef` deve ser solto em `close()`/`onCleared`, e a mutex do `App` nunca fica presa durante a chamada ao Kotlin.
- **Tamanho/tempo de build**: duas ABIs dobram o build; em dev usar só x86_64 (emulador) ou só arm64.
