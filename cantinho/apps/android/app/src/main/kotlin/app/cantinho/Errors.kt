package app.cantinho

// Os códigos estáveis do Rust, em português, como em apps/desktop/src/core/errors.ts.
private val messages = mapOf(
    "not_member" to "Você não faz parte desta mesa.",
    "forbidden" to "Só quem tem permissão pode fazer isso.",
    "not_found" to "Não encontrado.",
    "invalid" to "Algum dado não é válido. Confira e tente de novo.",
    "full" to "Passou do limite de itens ou de tamanho (a ficha de uma criatura grande demais não vira pino).",
    "protocol" to "Arquivo ou mensagem não reconhecido.",
    "storage" to "Não foi possível ler ou gravar os dados neste aparelho.",
    "io" to "Falha na rede.",
    "busy" to "A porta desta mesa está ocupada ou bloqueada neste aparelho.",
    "handshake" to "Não foi possível estabelecer a conexão segura.",
    "wrong_master" to "Quem respondeu não é o mestre deste código.",
    "rejected" to "Recusado pelo mestre.",
    "image_full" to "A imagem ficou grande demais, mesmo reduzida.",
    "offline" to "Sem conexão com o servidor. Tente de novo daqui a pouco.",
    "login_rejected" to "O login não foi concluído. Tente de novo.",
    "cancelled" to "O login foi cancelado.",
    "not_configured" to "As contas não estão disponíveis nesta versão.",
    "refused" to "A nuvem não aceitou esta campanha. Ela pode estar grande demais, ou você chegou ao limite de campanhas.",
    "exists" to "Essa campanha já existe neste aparelho.",
)

fun message(code: String) = messages[code] ?: "Algo deu errado."
