# Cantinho do RPG da Yoru: desenho do núcleo em Rust

Data: 30/11/2026. Estado: **aprovado** pelo responsável em 30/11/2026, inclusive as propostas.

Itens marcados com **(proposta)** não foram decididos pelo responsável; podem ser vetados.

## 1. Intenção

Reescrever o RPGcord como **Cantinho do RPG da Yoru**, preparado para o Yoru suportar, antes de levá-lo
para dentro do Yoru. A primeira entrega é o **núcleo em Rust** (o backend). As telas vêm depois.

### Decidido

- Nome: Cantinho do RPG da Yoru.
- Núcleo primeiro: Rust com Tauri 2 no PC; **Android (celular e tablet) em Kotlin + Jetpack Compose**,
  consumindo o mesmo núcleo.
- No Yoru será uma função nativa, sempre instalada.
- O repositório do Yoru não muda agora.
- Rede e identidade são peças trocáveis: o Yoru fornecerá as dele.

## 2. Objetivos, fora do escopo e fracassos

**Objetivos**

1. Uma só implementação das regras, permissões e dados, usada por PC e Android.
2. Funcionar sem Firebase, Vercel, Google Drive ou Discord.
3. O que é segredo do mestre nunca chega ao aparelho de quem não pode ver.
4. Trocar rede, identidade e armazenamento sem mexer nas regras.

**Fora do escopo**

- Telas (React no PC, Compose no Android): desenho próprio depois do núcleo.
- Chat, sussurros, presença, "digitando", chamada e convites: são do Yoru.
- Música do YouTube.
- Importar campanhas do Firestore.
- iOS e Web. Linux: o núcleo não deve impedir, mas não é validado **(proposta)**.
- Proteger os pixels do mapa sob a névoa: quem recebe a imagem tem a imagem inteira.

**Fracassa se** alguma regra precisar ser reescrita em Kotlin ou TypeScript, se um jogador receber dado
oculto, ou se levar ao Yoru exigir trocar o modelo de dados.

## 3. Restrições

- Chaves privadas e sementes nunca cruzam a fronteira do núcleo para a interface.
- Uma identidade é a chave pública Ed25519 (32 bytes), como no Yoru.
- Até 16 participantes por campanha, o teto de um grupo do Yoru.
- Dependências poucas e sem código C no núcleo e no armazenamento, para compilar no Android sem surpresas.

## 4. Caminhos considerados

| Caminho | Custo | Escolha |
|---|---|---|
| Núcleo primeiro, rede e identidade trocáveis | Antes do Yoru, jogo em grupo só na rede local | **Escolhido pelo responsável** |
| App completo com P2P próprio | Muito maior; a rede é descartada na integração | Não |
| Tauri mantendo o Firebase | A camada de dados é descartada; contraria o Yoru | Não |

Quem manda nos dados:

| Modelo | Custo | Escolha |
|---|---|---|
| **Aparelho do mestre é a autoridade** | Com o mestre fora, nada compartilhado muda | **(proposta)** |
| Todos mesclam células, "vale a mais nova", como nos quadros do Yoru | Segredos, remoção de membro e relógios errados ficam difíceis | Não |

A autoridade no mestre torna os segredos simples (ele só envia o que cada um pode ver), dispensa confiar
no relógio dos outros e faz os dados rolarem num só lugar. Uma sessão de RPG já depende do mestre.

## 5. Como funciona

### 5.1 Peças

Tudo em `cantinho/`, um workspace Cargo na raiz do repositório. O app Next.js atual fica intocado.

| Crate | Papel | Fase |
|---|---|---|
| `cantinho-core` | Tipos, regras, permissões, visão de cada pessoa, protocolo. Sem disco, rede, relógio ou sorteio próprios | 1 |
| `cantinho-store` | Gravação atômica em arquivo e imagens por hash | 1 (imagens na 3) |
| `cantinho-host` | Junta núcleo, armazenamento e transporte; é a única API para as interfaces | 1 |
| `cantinho-lan` | Transporte na rede local para o app avulso | 4 |
| `cantinho-ffi` | Ligação Kotlin (UniFFI) | com as telas |
| `apps/desktop` | Tauri 2 + React | com as telas |

O núcleo é uma máquina sem entrada e saída: recebe uma entrada (comando local ou mensagem de um par, com
horário e bytes aleatórios fornecidos por quem chama) e devolve o que gravar, o que enviar e o que avisar à
tela. Se a gravação falhar, nada é enviado nem confirmado, e o estado anterior permanece.

### 5.2 Papéis e fluxo

- **Mestre:** quem criou a campanha. Seu aparelho guarda o estado oficial, com um número de revisão.
- **Jogador:** guarda a sua visão e uma fila de comandos ainda não confirmados.
- Um comando tem ID único. O mestre valida, aplica uma vez (repetições são ignoradas), sobe a revisão e
  envia a cada pessoa só o que mudou na visão dela. Recusa volta com um código de erro.
- Ao reconectar, o jogador informa a revisão que tem e recebe a visão atual inteira **(proposta:** sem
  diferenças incrementais na reconexão; o texto de uma campanha é pequeno).
- Edições são por campo. Dois comandos no mesmo campo valem na ordem de chegada ao mestre; campos não
  citados ficam como estão.
- O núcleo confia na identidade do par informada pelo transporte, que **precisa** autenticá-la.
- Toda mensagem leva a versão do protocolo; versão desconhecida é recusada com erro claro.
- Um só aparelho é a autoridade de uma campanha. Passar para outro aparelho do mestre fica para depois
  **(proposta)**. Como perder esse aparelho perderia a campanha, a fase 2 inclui exportar e restaurar uma
  cópia de segurança em arquivo **(proposta)**.

**Mestre fora do ar:** o jogador vê o que já recebeu e pode editar a própria ficha e notas; isso entra na
fila e aparece como pendente. Rolagens também ficam pendentes e só têm resultado quando o mestre receber.

**Entrada e saída:** o mestre adiciona e remove membros. Comandos de quem foi removido são recusados; o
aparelho removido recebe o aviso e apaga a visão compartilhada.

### 5.3 O que cada um vê e muda

As permissões partem das regras atuais (`firestore.rules`).

| Dado | Jogador vê | Jogador muda |
|---|---|---|
| Campanha, membros, modelo de ficha | sim | só sair |
| Ficha de personagem | todas | criar a própria; editar as que controla; apagar a que é sua; escolher o próprio vínculo |
| Rolagens | todas | criar as suas (só o mestre apaga) |
| Iniciativa, diário | sim | não |
| Notas | as suas e as compartilhadas com ele | as suas |
| NPCs, bestiário, ficha completa de criatura | não | não |
| Pino de criatura | se não estiver oculto, só com os campos revelados | não |
| Pino de herói | sim | mover e travar o que controla, dentro dos limites |
| Cena, névoa, luzes, cenários | cenários não ocultos | não |

- Quem está excluído da cena não recebe mapa, pinos nem cenários dela, mas segue com ficha e dados.
- Ocultar algo que já tinha sido enviado manda a remoção aos jogadores. Não há como desfazer o que alguém
  já copiou.
- **Notas não compartilhadas não saem do aparelho de quem escreveu**, nem para o mestre. Ao deixar de
  compartilhar, quem tinha a nota a remove.
- Nota compartilhada só com outro jogador **passa pelo aparelho do mestre** para ser entregue. A tela não a
  mostra ao mestre, mas ela não é cifrada contra ele **(proposta, a confirmar)**.

### 5.4 Regras trazidas do RPGcord

`lib/dice.ts`, `sheet-template.ts`, `sheet-systems.ts`, `monster-sheet.ts`, `creature.ts`, `initiative.ts`,
`map-assets.ts`, `scene-presence.ts` e as normalizações de `hooks/useGameSession.ts` são a referência.
Os limites atuais valem (por exemplo: 1 a 20 dados, 120 campos de ficha, 100 entradas de iniciativa,
240 áreas reveladas). Textos sem limite hoje ganham um, e caracteres de controle e de direção são removidos.

- Guardam-se as últimas 200 rolagens **(proposta)**.
- Dados: d4 a d100, modo soma, maior ou menor, sorteio sem viés, **feito no aparelho do mestre**.
- Ficha: só campos definidos pelo modelo. Os campos fixos antigos (`ancestry`, `hp` etc.) deixam de
  existir, pois não haverá importação **(proposta)**. Os modelos prontos mantêm seus IDs.
- O modelo "RPGcord Universal" passa a se chamar "Cantinho Universal" **(proposta)**.

### 5.5 Imagens (fase 3)

O núcleo guarda só o SHA-256, o tamanho e as dimensões. Entrada reduzida a no máximo 4096 px, WebP, até
3 MB **(proposta)**. Cada imagem é gravada e transferida uma vez, conferida pelo hash. Só vai para quem pode
ver aquilo que a usa.

### 5.6 Fronteira para Kotlin e Tauri

`cantinho-host` expõe um objeto opaco com poucas operações: abrir, executar comando, entregar mensagem do
transporte, ler a visão e ouvir avisos. Dados cruzam como estruturas serializáveis, e erros como códigos
estáveis (o texto em português fica na interface). Nada de ponteiros, chaves ou tipos internos. O mesmo
contrato serve aos comandos Tauri e ao UniFFI.

## 6. Fases

Cada fase tem plano próprio e termina com testes passando.

| Fase | Entrega |
|---|---|
| 1 | Workspace, campanha, membros, autoridade e sincronização em memória, armazenamento, dados e fichas |
| 2 | Iniciativa, bestiário, NPCs, diário, notas e cópia de segurança |
| 3 | Cena, pinos, cenários, névoa, luzes e imagens |
| 4 | Transporte na rede local, com canal cifrado, autenticado e entrada por código |

A fase 4 ganha um desenho curto próprio antes do plano, por envolver segurança de rede.

## 7. Como saber que está pronto

- `cargo fmt`, `cargo clippy` sem avisos e `cargo test` passando no Windows.
- Casos de `tests/*.test.ts` das regras trazidas reescritos em Rust.
- Teste de permissões cobrindo cada linha da tabela 5.3, permitido e recusado.
- Teste de vazamento: nenhum dado oculto aparece em nenhuma mensagem enviada a um jogador.
- Teste de convergência com mensagens repetidas, fora de ordem e quedas: a visão do jogador fica igual à
  que o mestre calcula para ele.
- Falha de gravação simulada não perde nem confirma nada.
- Fase 1: um mestre e dois jogadores completam uma sessão inteira em memória.
- **Android:** só se declara suporte depois de rodar num aparelho. Compilar não basta. Faltam ferramentas
  no computador atual; instalá-las exige autorização.

## 8. A cargo de quem implementar

Nomes de tipos e módulos, formato do arquivo gravado (versionado), codificação das mensagens e os tetos dos
textos que hoje não têm limite.
