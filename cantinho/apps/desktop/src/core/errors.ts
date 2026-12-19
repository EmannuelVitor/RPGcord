// Os códigos estáveis do Rust, em português. É o único lugar que os traduz.
const MESSAGES = new Map(
  Object.entries({
    not_member: "Você não faz parte desta mesa.",
    forbidden: "Só quem tem permissão pode fazer isso.",
    not_found: "Não encontrado.",
    invalid: "Algum dado não é válido. Confira e tente de novo.",
    full: "Passou do limite de itens ou de tamanho (a ficha de uma criatura grande demais não vira pino).",
    protocol: "Arquivo ou mensagem não reconhecido.",
    storage: "Não foi possível ler ou gravar os dados neste PC.",
    io: "Falha na rede.",
    busy: "A porta desta mesa está ocupada ou bloqueada neste PC.",
    handshake: "Não foi possível estabelecer a conexão segura.",
    wrong_master: "Quem respondeu não é o mestre deste código.",
    rejected: "Recusado pelo mestre.",
    image_full: "A imagem ficou grande demais, mesmo reduzida.",
    offline: "Sem conexão com o servidor. Tente de novo daqui a pouco.",
    login_rejected: "Entre com a sua conta (ou tente o login de novo).",
    bad_invite: "Esse código de convite não vale. Peça um novo a quem convidou.",
    blocked: "O mestre bloqueou a sua entrada nesta mesa.",
    table_full: "Esta mesa já está cheia.",
    too_many_tries: "Foram muitas tentativas. Espere uma hora e tente de novo.",
    cancelled: "O login foi cancelado.",
    not_configured: "As contas não estão disponíveis nesta versão.",
    refused: "A nuvem não aceitou esta campanha. Ela pode estar grande demais, ou você chegou ao limite de campanhas.",
    exists: "Essa campanha já existe neste PC.",
  }),
);

export const message = (code: string): string => MESSAGES.get(code) ?? "Algo deu errado.";
