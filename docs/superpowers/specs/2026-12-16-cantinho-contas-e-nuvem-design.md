# Cantinho: contas, campanhas na nuvem e mesa pela internet

Data: 16/12/2026. Estado: **aguardando aprovação** deste documento (o caminho já foi aprovado em conversa).

Itens marcados com **(proposta)** são escolhas de quem escreveu; podem ser vetados.

## 1. Intenção

O Cantinho não vai para o Yoru agora (major update do Yoru). Ele precisa funcionar como app separado, no PC e
no Android, fazendo o que o RPGcord atual já faz: entrar com uma conta e jogar cada um da sua casa.

### Decidido

- App separado, com conta própria, sem depender da conta nem do banco do Yoru.
- Login com **Google ou Discord**, no app de PC e no Android.
- **Convite por campanha**, por link ou código. O mestre pode gerar um novo e bloquear quem removeu.
- Campanhas, fichas e imagens na nuvem, num **projeto Supabase só do Cantinho**, legíveis pelo servidor
  (entrou com a conta em outro aparelho, está tudo lá).
- **Mesa em tempo real pela internet.**
- O site antigo continua no ar até o app novo substituir.

## 2. Objetivos, fora do escopo e fracassos

**Objetivos:** entrar e achar as próprias campanhas em qualquer aparelho; chamar alguém por link; jogar de redes
diferentes; continuar usando o núcleo Rust atual para regras, permissões e visibilidade.

**Fora do escopo:** migrar campanhas do Firebase; versão web; iOS; chat, sussurros e música do app antigo;
cifragem de ponta a ponta dos dados na nuvem; e-mail e senha.

**Fracassa se:** um jogador conseguir ler, pela tela ou pela API do Supabase, algo que o mestre escondeu; uma
campanha for perdida ou sobrescrita em silêncio; ou uma regra do jogo tiver de ser reescrita em SQL, TypeScript
ou Kotlin.

## 3. Restrições

- O aparelho do mestre continua sendo a autoridade, e `cantinho-core` continua decidindo o que cada um vê.
- Até 16 participantes por campanha.
- PC e Android usam o mesmo cliente de nuvem, em Rust.
- Nenhuma chave de serviço do Supabase dentro do app. Tokens de sessão não chegam ao React nem ao Compose.
- Toda tabela e todo bucket com RLS.

## 4. Caminhos considerados

| Caminho | Custo | Escolha |
|---|---|---|
| **Mestre como autoridade; Supabase guarda e repassa** | A mesa ao vivo exige o app do mestre aberto | **(proposta)**: reaproveita host, comandos, visões e testes |
| Servidor próprio em Rust como autoridade | Funciona sem o mestre; pede servidor ligado, custo mensal e operação | Não agora; o desenho não impede |
| Regras no Postgres e Edge Functions | Sem servidor próprio; reescreve regras e visibilidade | Não: cai num dos fracassos |

## 5. Como funciona

### 5.1 O que a pessoa vê

1. Abre o app: **Entrar com Google** / **Entrar com Discord** / **Usar sem conta**. O login abre no navegador
   e volta para o app. Sem conta, o app é o de hoje, com rede local. **(proposta: manter o uso sem conta)**
2. No início, "Minhas campanhas": as que mestra e as que joga. Campanhas que já estavam no aparelho ganham a
   ação **Enviar para minha conta**; nada sobe sozinho. **(proposta)**
3. Como mestre, na aba Mesa: **Convidar** mostra link e código, com **Gerar novo**. Remover um jogador oferece
   **Remover e bloquear**.
4. Como jogador: abre o link ou digita o código e entra direto, sem aprovação manual. **(proposta, igual ao app
   atual)**
5. Se o app do mestre está fechado, o jogador abre a campanha, vê o último estado que recebeu e o aviso
   "O mestre não está online". As ações ficam desativadas até o mestre voltar.

### 5.2 Peças

- **`cantinho-cloud`** (crate novo): sessão OAuth com PKCE, chamadas ao Supabase e transporte em tempo real. É
  usado por `cantinho-app` (PC) e `cantinho-android`, como `cantinho-lan` é hoje.
- **Supabase Auth** com os provedores Google e Discord.
- **Postgres**: perfis, campanhas, membros, convites, bloqueios. O estado completo do mestre fica numa linha que
  **só o mestre lê**. A visão de cada jogador fica numa linha que **só aquele jogador e o mestre leem**.
- **Storage**: imagens por hash, em bucket privado. O jogador só baixa imagens referenciadas pela visão dele.
- **Realtime**, em canais privados: comandos do jogador ao mestre e atualizações do mestre a cada jogador, um
  canal por par mestre-jogador, para um jogador não escutar outro.

### 5.3 Regras

- **Identidade:** o `PlayerId` de hoje é uma chave do aparelho. Cada aparelho de uma conta registra a sua, e o
  servidor resolve chave para conta; associação e permissão na campanha são por conta.
- **Convite:** aceito por uma função no servidor, que confere código ativo, bloqueio e limite de 16, com limite
  de tentativas. Gerar um novo invalida o anterior e não tira quem já entrou.
- **Salvar:** o estado do mestre sobe com número de versão. Se a nuvem tem uma versão que este aparelho não
  conhece (mesma conta mestrando em dois aparelhos), o app não sobrescreve: pergunta qual manter e guarda a outra
  como cópia local.
- **Sem internet:** o mestre continua jogando localmente e o envio retoma quando a conexão volta.
- **Anotações privadas** do jogador ficam numa linha que só ele lê.

## 6. Entregas

Cada uma termina utilizável e tem plano próprio.

1. **Contas.** Projeto Supabase, login com Google e Discord no PC e no Android, perfil, sair, excluir conta.
2. **Campanhas na nuvem.** Enviar, baixar em outro aparelho, imagens, conflito de versão. Testes de RLS.
3. **Mesa pela internet.** Convite, bloqueio, tempo real, reconexão, mestre offline. Termina com revisão de
   segurança independente e um teste entre duas redes diferentes.

## 7. O que depende do responsável

Na entrega 1: criar o projeto no Supabase e os dois cadastros de login (Google Cloud e Discord Developer Portal).
O passo a passo vai no plano; segredos são digitados por ele nos painéis.

## 8. Fica com quem implementa

Esquema exato das tabelas, formato das mensagens, esquema de link para abrir o app, onde guardar o token em cada
plataforma e compressão do estado. Antes da entrega 3, medir o tamanho das visões e o volume de mensagens contra
os limites do plano gratuito do Supabase e avisar se não couber.
