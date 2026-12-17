# Cantinho: mesa pela internet (entrega 3)

Data: 16/12/2026. Estado: **aprovado** em 16/12/2026. Detalha a entrega 3 de
`2026-12-16-cantinho-contas-e-nuvem-design.md` e, onde os dois divergem, vale este.

Itens marcados com **(proposta)** são escolhas de quem escreveu; podem ser vetados.

## 1. Intenção

Jogar cada um da sua casa: o mestre manda um convite, a pessoa abre e cai na mesa, no PC ou no Android.

**Fora do escopo:** guardar na nuvem o que cada jogador vê; jogar com o app do mestre fechado; conexão direta
entre aparelhos; versão web; chat e voz.

**Fracassa se:** um jogador ler algo que o mestre escondeu; alguém sem convite ou bloqueado entrar; o servidor
conseguir ler o que é jogado; ou a mesa pela rede local parar de funcionar.

## 2. Caminhos considerados

| Caminho | Custo | Escolha |
|---|---|---|
| **Túnel cifrado**: o canal da rede local, com o Supabase repassando os bytes | Aparelho novo de jogador só vê a mesa com o mestre online | **Escolhido em 16/12** |
| Visão de cada jogador guardada no banco | Muito mais código; um erro de RLS vaza segredo de mesa | Não agora; pode vir depois por cima |
| Conexão direta (WebRTC) | Em várias redes, sobretudo 4G, exige servidor de repasse pago | Não |

## 3. O que a pessoa vê

**Mestre**, na aba Mesa de uma campanha que está na conta dele:
- **Abrir pela internet**, ao lado do "abrir na rede local" de hoje. Uma campanha fica aberta de um jeito por vez.
- **Convidar**: link e código para copiar, e **Gerar novo** (o anterior para de valer; quem já entrou continua).
- Na lista de participantes, **Remover** e **Remover e bloquear**, e a lista de bloqueados com **Desbloquear**.

**Jogador**:
- Abre o link ou digita o código em **Entrar com código** (o mesmo campo da rede local). Precisa estar logado;
  se não estiver, o app pede o login e continua de onde parou.
- Entra direto, sem aprovação do mestre.
- Com o mestre offline: vê o último estado recebido neste aparelho e "O mestre não está online". O app
  reconecta sozinho quando ele volta.
- Em outro aparelho da mesma conta, é a mesma pessoa, com as mesmas fichas; a campanha aparece na lista e
  carrega quando o mestre estiver online. Uma conta joga por um aparelho de cada vez: ao entrar pelo segundo,
  o primeiro mostra "Aberta em outro aparelho". **(proposta, decidida ao escrever o plano)**

## 4. Como funciona

- **Transporte.** O aperto de mão Noise, os quadros e a lógica de mestre e jogador de `cantinho-lan` passam a
  rodar sobre uma conexão abstrata, com duas implementações: TCP (hoje) e um canal privado do Supabase Realtime.
  Há um canal por par mestre-aparelho, e a RLS só deixa esses dois entrarem.
- **Quem é quem.** Cada aparelho registra a chave pública na conta. O jogador confere que fala com a chave do
  mestre daquela campanha; o mestre só aceita uma chave que o servidor atribui a uma conta membro, e junta os
  aparelhos de uma conta no mesmo participante.
- **No banco**, só o necessário para se encontrar: aparelhos, campanhas abertas a convite, membros, convites e
  bloqueios. Nada do conteúdo do jogo.
- **Convite** é aceito por uma função no servidor: confere código ativo, bloqueio e o limite de 16, com limite
  de tentativas.
- **Remover ou bloquear** tira a associação no servidor e derruba a conexão aberta.
- **Link** **(proposta)**: uma página estática no GitHub Pages que abre o app (`app.cantinho://`) e, se ele não
  abrir, mostra o código para digitar. O código vai no fragmento (`#`), que não chega ao servidor da página.
- **Excluir conta** remove também aparelhos, associações e convites.

## 5. Limites conhecidos

- O app do mestre precisa estar aberto. No Android, aberto **na frente**: o sistema corta a conexão de app em
  segundo plano. **(proposta: aceitar nesta entrega e avisar na tela)**
- O servidor não lê o jogo, mas vê quem joga com quem e quando.
- Confiar em qual chave é de quem depende do Supabase responder a verdade: quem controlasse o projeto poderia
  se passar por um aparelho.

## 6. Ordem e prova

1. **Medição primeiro**: um protótipo descartável passa uma sessão típica (mestre, 5 jogadores, mapa, 3 horas)
   pelo Realtime e compara mensagens, tamanho e conexões com o plano gratuito. Se não couber, para e avisa.
2. Transporte abstrato, com os testes da rede local passando sem mudança.
3. Banco, convites e bloqueios, com testes de RLS.
4. Mesa pela internet no PC, depois no Android.
5. Revisão de segurança independente e teste entre duas redes diferentes, com duas contas.

Mudanças no projeto Supabase e a publicação da página do link esperam o OK do responsável. O teste final precisa
dele: uma segunda conta e um aparelho ou PC em outra rede. Publicar o login do Google, hoje em modo de teste, é
necessário antes de chamar jogadores de fora.
