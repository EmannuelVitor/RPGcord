# Cantinho do RPG da Yoru: jogo na rede local (fase 4)

Data: 05/12/2026. Estado: **aprovado** em 05/12/2026, inclusive as propostas. Complementa
`2026-11-30-cantinho-nucleo-design.md`. Itens **(proposta)** podem ser vetados.

## 1. Intenção

Jogar entre aparelhos na mesma rede antes de o Cantinho entrar no Yoru, e testar de verdade. A rede do
Yoru substituirá esta; por isso ela é a menor que seja segura, e o motor não muda.

**Pronto quando** um mestre e um jogador, em dois processos separados, completam uma sessão com mapa e
imagem pela rede, caem, voltam e continuam.

**Fora:** internet, servidor, abertura de portas no roteador, busca automática de mesas, IPv6, Android,
guardar a identidade no cofre do sistema.

**Fracassa se** alguém na rede ler ou alterar a conversa, se passar por mestre ou por outro jogador,
entrar sem o mestre aceitar, ou derrubar o app do mestre mandando lixo.

## 2. Caminhos considerados

| Caminho | Custo | Escolha |
|---|---|---|
| **Noise sobre TCP (`snow`)** | Amarrar a chave do canal à identidade | **Escolhido pelo responsável** |
| TLS com certificado fixado | Mais trabalho; as bibliotecas comuns trazem código C | Não |
| Pular a fase | Sem jogo entre aparelhos até o Yoru | Não |

## 3. Como funciona

Um crate novo, `cantinho-lan`, com `std::net` e uma thread por conexão, sem runtime assíncrono
**(proposta)**: são no máximo 15 jogadores. Dependências novas: `snow` e `ed25519-dalek`, sem código C.

### 3.1 Identidade

Cada aparelho cria uma chave Ed25519 na primeira vez e a guarda em um arquivo na pasta de dados do app.
O arquivo **não é cifrado**: quem acessa o computador pode se passar pela pessoa. A chave pública é o
`PlayerId` do motor; a privada nunca vai para a interface.

### 3.2 Canal

`Noise_XX_25519_ChaChaPoly_SHA256`, com chave de canal nova a cada execução. Dentro do aperto de mão, cada
lado envia a chave pública Ed25519 e a assinatura dela sobre um rótulo fixo seguido da própria chave de
canal. Assim o canal fica preso à identidade.

1. O jogador conecta.
2. O mestre se identifica. O jogador confere a impressão com a do código e **desiste se não bater**, antes
   de revelar quem é.
3. O jogador se identifica, com o nome que quer usar.

### 3.3 Código de entrada

26 caracteres em base32 sem letras ambíguas, em grupos **(proposta)**: endereço IPv4 (4 bytes), porta (2)
e 10 bytes do SHA-256 da chave do mestre. O código **não é segredo**: serve para achar o mestre e
reconhecê-lo. Quem protege a entrada é a aceitação.

A porta é escolhida na primeira vez e guardada, para o código continuar valendo. Se o endereço do mestre
mudar, é preciso um código novo.

### 3.4 Entrada

- Quem já é membro entra direto.
- Quem não é fica **aguardando**: o mestre vê o nome e um número curto de conferência (impressão da chave
  do jogador, que o jogador também vê) e aceita ou recusa. Aceitar adiciona o membro.
- Enquanto aguarda, nada da campanha é enviado e nada do que ele mandar chega ao motor.
- Aceito, o jogador recebe o ID da campanha, entra nela e sincroniza.
- Removido da mesa: recebe o aviso do motor e a conexão é encerrada.
- O mestre abre uma campanha por vez **(proposta)**.

### 3.5 Conexão

- Os dois lados avisam o motor de que o par está alcançável a cada conexão.
- Mensagens maiores que um quadro do Noise são divididas; o teto é o do motor (16 MiB).
- O jogador reconecta sozinho, com espera crescente até 30 s **(proposta)**.
- Sinal de vida a cada 15 s; 45 s de silêncio encerram.
- Uma conexão nova da mesma identidade substitui a anterior.

### 3.6 Limites contra abuso

- Só aceita endereços de rede local (privados, de enlace ou o próprio aparelho).
- Aperto de mão em até 10 s; quem aguarda só pode mandar 4 KiB.
- Até 32 conexões, das quais 8 aguardando, uma por identidade; a espera expira em 5 minutos **(proposta)**.
- Um mesmo endereço tem no máximo 4 conexões chegando ou aguardando; membros não contam.
- Com mais de 16 MiB ainda por enviar a um membro, o mestre para de atendê-lo até a fila baixar.
- Quem é removido perde a conexão mesmo que continue mandando sinal de vida.
- Chaves de identidade fracas são recusadas.
- Quadro inválido encerra aquela conexão, sem afetar as outras. Nenhuma entrada de fora causa `panic`.

### 3.7 Fronteira

`cantinho-lan` recebe um `Host` pronto e oferece: abrir como mestre (devolve o código), entrar com um
código, listar quem aguarda, aceitar, recusar, executar no `Host`, ler o estado da ligação e parar. Erros
são códigos estáveis. As telas finais usarão a mesma porta.

### 3.8 Na bancada

Três modos: **simulada** (como hoje), **mestre na rede** e **jogador na rede**. Nos modos de rede aparece
uma pessoa só, com a mesma tela, mais o código, a lista de quem aguarda e o estado da ligação. Cada modo
salva em pasta própria.

Na primeira vez que o mestre abrir a mesa, o Windows deve perguntar se o app pode receber conexões. Quem
responde é a pessoa; o app não altera o firewall.

## 4. Entregas

1. Identidade, código e canal cifrado, testados em memória e em `127.0.0.1`.
2. Mestre e jogador sobre o `Host`: aceitação, sincronização, reconexão e limites.
3. Os modos na bancada.

## 5. Como saber que está pronto

- `fmt`, `clippy` sem avisos e testes passando.
- Testes: mestre falso é recusado; assinatura trocada é recusada; nada chega ao motor antes da aceitação;
  bytes aleatórios e quadros grandes demais encerram só aquela conexão; mensagem de 16 MiB atravessa;
  queda e volta convergem; removido é desconectado.
- Dois processos da bancada neste PC completam a sessão descrita em 1.
- **Entre dois computadores** só se declara depois de alguém testar assim.
- Revisão independente de segurança antes de juntar.

## 6. A cargo de quem implementar

Nomes de tipos e módulos, formato dos quadros de controle, alfabeto exato do código e arquivo da
identidade.
