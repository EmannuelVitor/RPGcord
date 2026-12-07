package app.cantinho

import org.json.JSONObject

// A conexão como o núcleo a conta, e os textos de apps/desktop/src/table (status.ts, NetworkSection.tsx).

data class Waiting(val id: String, val name: String, val number: String)

sealed interface Net {
    /** `null`: quem acabou de entrar ainda não sabe qual é a mesa. */
    val campaign: String?

    data class Master(
        override val campaign: String,
        val code: String,
        val localOnly: Boolean,
        val waiting: List<Waiting>,
        val connected: List<String> = emptyList(),
    ) : Net

    data class Player(override val campaign: String?, val status: String, val number: String) : Net {
        /** A mesa em que estou agora. */
        val online get() = campaign.takeIf { status == "online" }
    }
}

fun parseNet(json: JSONObject?): Net? {
    if (json == null) return null
    if (json.getString("role") == "player") {
        return Net.Player(json.text("campaign"), json.getJSONObject("status").getString("state"), json.getString("number"))
    }
    val waiting = json.getJSONArray("waiting")
    val connected = json.getJSONArray("connected")
    return Net.Master(
        json.getString("campaign"),
        json.getString("code"),
        json.getBoolean("local_only"),
        List(waiting.length()) {
            val who = waiting.getJSONObject(it)
            Waiting(who.getString("id"), who.getString("name"), who.getString("number"))
        },
        List(connected.length()) { connected.getString(it) },
    )
}

private val statusTexts = mapOf(
    "connecting" to "Conectando...",
    "waiting" to "Aguardando o mestre aceitar",
    "online" to "Na mesa",
    "offline" to "Sem conexão com o mestre; tentando de novo",
    "rejected" to "Recusado ou removido pelo mestre",
    "wrong_master" to "Quem respondeu não é o mestre deste código",
)

fun statusText(status: String) = statusTexts[status] ?: "Desconectado"

/** A conexão atual, se for desta campanha. */
fun netOf(net: Net?, item: Campaign): Net? =
    net?.takeIf { (it is Net.Master) == item.gm && (it.campaign == item.id || it.campaign == null) }

/** O que a conexão atual diz de uma campanha; nada, se ela não é a da conexão. */
fun networkNote(net: Net?, campaign: String): String? = when {
    net?.campaign != campaign -> null
    net is Net.Player && net.online == null -> statusText(net.status)
    else -> "na rede"
}

fun title(item: Campaign, net: Net?): String = item.name ?: when {
    item.damaged -> "Arquivo ilegível"
    net is Net.Player && net.campaign == item.id && net.status == "rejected" -> "Mesa de que você foi removido"
    else -> "Mesa ainda não recebida"
}
