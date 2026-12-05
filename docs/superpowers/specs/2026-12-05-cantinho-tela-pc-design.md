# Cantinho do RPG da Yoru: tela do PC

Estado: **aguardando aprovação**. O que está marcado com **(proposta)** foi decidido por quem escreveu e
pode ser trocado.

## 1. Intenção

O núcleo, o mapa e a rede local já estão na `main`, mas só dá para usá-los pela bancada de testes. Falta a
tela de verdade no PC, para mestre e jogadores fazerem uma sessão inteira. Mais tarde ela vai para dentro
do Yoru como função fixa.

## 2. Objetivos, fora do escopo e fracassos

**Objetivos**

1. Uma sessão completa no PC: criar ou entrar numa mesa, jogar e voltar outro dia.
2. A disposição do app original (mapa no centro, painéis em abas) com o visual do Yoru.
3. Código simples de manter e fácil de levar para o Yoru.

**Fora do escopo**

- Chat, sussurros, presença, convites e chamada (são do Yoru) e música.
- Android, e a integração no Yoru.
- Instalador, atualização automática e assinatura do programa **(proposta)**.
- Importar campanhas do app antigo.
- Tema claro e outras línguas além do português **(proposta)**.

**Fracassa se** uma regra do jogo for repetida em TypeScript, se a tela mostrar a um jogador algo que o
núcleo escondeu, ou se levar ao Yoru exigir reescrever os componentes.

## 3. Restrições

- A tela só fala com o Rust; chaves e arquivos não passam por ela.
- React, Tailwind e as cores e fontes do Yoru. Nada no repositório do Yoru é alterado.
- As permissões vêm do núcleo: a tela pode esconder um botão, mas quem decide é o Rust.
- Poucas dependências.

## 4. Caminhos considerados

| Caminho | Prós | Contras |
|---|---|---|
| **A. Reescrever seguindo o original** (escolhido) | Componentes sobre os dados do núcleo, sem tradução nem CSS antigo | Mais código; detalhes do original podem se perder |
| B. Copiar e adaptar as telas antigas | Chega mais rápido ao visual conhecido, sobretudo no mapa | Exige traduzir os dados e limpar o CSS depois |

## 5. Como fica

### 5.1 Telas

**Primeira vez:** pede o seu nome. Ele pode ser trocado depois.

**Início (campanhas):**

```text
Cantinho do RPG da Yoru                                  Lia ✎
[ Nova campanha ]   [ Entrar com código ]   [ Restaurar cópia ]

  Ordem Paranormal        mestre     [Abrir] [Cópia] [Apagar]
  A Torre                 jogador    [Abrir] [Sair]
```

**Mesa:**

```text
┌────┬──────────────────────────────────┬──────────────────────┐
│ ←  │                                  │ Mesa            ✕    │
│Mesa│                                  │ Rede: aberta         │
│Fich│              mapa                │ Código R2M00-…  copiar│
│Dado│                                  │ Ana quer entrar      │
│Inic│                                  │  9821-8963 [Aceitar] │
│Diár│                                  │ Participantes        │
│Nota│                                  │  Lia (mestre)        │
└────┴──────────────────────────────────┴──────────────────────┘
```

A barra da esquerda abre um painel por vez à direita; o painel pode ser fechado e alargado. As abas de
mestre (NPCs, criaturas, preparar) só aparecem para o mestre.

### 5.2 Mesa e rede

- Abrir uma campanha não liga a rede. O mestre clica em **Abrir na rede**; o código aparece no painel, e
  os pedidos de entrada aparecem ali com um aviso na barra, em qualquer aba.
- O jogador entra pelo **Entrar com código** do início: vê o número de conferência enquanto aguarda e cai
  na mesa quando é aceito.
- O app guarda o código de cada mesa em que se entrou: **Abrir** tenta reconectar sozinho. Se o endereço
  do mestre mudou, há o campo para um código novo.
- Sem conexão, o jogador continua vendo a mesa e o que fizer fica na fila, com um aviso visível.
- Uma conexão por vez: abrir outra mesa fecha a anterior **(proposta)**.
- **Sair** (jogador) avisa o mestre se estiver conectado e apaga a mesa deste PC. **Apagar** (mestre)
  remove a campanha deste PC. As duas pedem confirmação.
- A cópia de segurança é um arquivo que a pessoa escolhe onde salvar. Restaurar sobre uma campanha que já
  existe pede confirmação. **A cópia ainda não leva as imagens** (limite do núcleo hoje), e a tela avisa isso.

### 5.3 Peças

| Peça | Lugar | Faz |
|---|---|---|
| `cantinho-app` | `cantinho/crates/` | Estado do aplicativo: identidade, nome, campanhas, códigos e porta guardados, qual mesa está aberta e a rede. Sem Tauri, com testes. O Android poderá usar |
| Janela | `cantinho/apps/desktop/src-tauri/` | Repassa comandos ao `cantinho-app` e avisa a tela quando algo muda |
| Tela | `cantinho/apps/desktop/src/` | React, TypeScript, Vite e Tailwind; uma pasta por área **(proposta)** |

- A tela recebe o estado inteiro pronto (a visão que o núcleo já filtra) e manda comandos. Não guarda
  cópia própria das regras.
- Os tipos do estado em TypeScript ficam em um único arquivo.
- A rede passa a **avisar** quando algo muda, em vez de a tela perguntar várias vezes por segundo; isso
  pede um aviso novo no `cantinho-lan`.
- Mensagens de erro: o Rust devolve o código estável e a tela traduz, num só lugar.
- As cores e fontes do Yoru são copiadas para um arquivo de tema; na integração, ele é trocado pelo do
  Yoru.
- Os dados ficam numa pasta própria do aplicativo, separada da bancada. A bancada continua existindo.
- Pacotes com `npm` **(proposta)**.

### 5.4 Quatro entregas

Cada uma é usável, tem plano, revisão e PR próprios.

1. **Entrar:** nome, campanhas, nova campanha, entrar com código, rede, participantes (aceitar, recusar,
   remover), renomear campanha, cópia de segurança e restauração. O centro e as outras abas ficam vazios.
2. **Mapa:** imagem, cenários, pinos, névoa, luzes, limites e quem está fora da cena.
3. **Jogo:** fichas e modelos, dados e histórico, iniciativa.
4. **Preparação:** diário, notas, NPCs, criaturas e preparar mesa.

## 6. Testes

- `cantinho-app`: testes em Rust, incluindo mestre e jogador pela rede no mesmo PC.
- Tela: testes só para a lógica que existir nela (sem repetir os do núcleo) **(proposta)**.
- Cada entrega é conferida em duas janelas reais antes do PR.

## 7. Fica a critério de quem construir

Nomes de componentes, espaçamentos, ícones (os do original servem de referência) e textos curtos.
