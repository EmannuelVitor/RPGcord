package app.cantinho

/** O que se pode pedir à nuvem sobre uma campanha; `action` e `arg` vão para o núcleo. */
data class CloudAction(val label: String, val action: String, val arg: String = "")

/** Onde a campanha está em relação à conta, como em apps/desktop/src/home/cloud.ts. */
enum class CloudState(val label: String, val inCloud: Boolean, val actions: List<CloudAction>) {
    LOCAL("Só neste aparelho", false, listOf(CloudAction("Enviar para minha conta", "send"))),
    SYNCED("Na nuvem", true, emptyList()),
    PENDING("Enviando…", true, emptyList()),
    CONFLICT(
        "Mudou em dois aparelhos",
        true,
        listOf(CloudAction("Manter a deste aparelho", "resolve", "mine"), CloudAction("Manter a da nuvem", "resolve", "cloud")),
    ),
    REMOTE_ONLY("Na sua conta", false, listOf(CloudAction("Baixar", "download"))),
    GONE("Apagada da nuvem", false, listOf(CloudAction("Enviar de novo", "send"))),
}

fun cloudOf(code: String?) = CloudState.entries.find { it.name.lowercase() == code }
