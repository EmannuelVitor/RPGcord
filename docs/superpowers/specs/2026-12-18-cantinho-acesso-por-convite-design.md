# Cantinho: acesso só por convite (0.1.0 alpha, antes do Yoru)

**Intenção:** lançar o Cantinho como app separado, aberto só a quem foi convidado.

## Regras
- Usar o app exige conta. Sai o "Usar sem conta".
- Conta nova fica bloqueada até resgatar um código de convite, de uso único.
- Há um super admin. Só ele escolhe quem pode gerar convites; ele também gera.
- O servidor recusa nuvem e mesa pela internet a quem não tem acesso.
- Depois de liberada, a conta continua abrindo o app sem internet. Sair da conta bloqueia de novo.
- O super admin é marcado direto no banco; o e-mail não vai para o repositório (público).

## Limite aceito
O código é público: uma cópia compilada sem a tela joga offline e na rede local.

## Fora do escopo
Revogar acesso de quem já entrou, validade para os códigos, painel web.

## Abordagens
1. **Regras no banco + tela (escolhida):** o servidor manda; o app só mostra.
2. Lista de e-mails permitidos: exige o e-mail de cada convidado antes; não é convite.
3. Bloquear o cadastro no Supabase Auth: não dá para convidar quem entra por Google/Discord sem servidor próprio.
