package app.cantinho

import org.json.JSONObject

data class Campaign(
    val id: String,
    /** `null` enquanto a mesa não chegou, ou se o arquivo não se lê. */
    val name: String?,
    val gm: Boolean = false,
    val damaged: Boolean = false,
    /** Dá para reconectar sem digitar o código. */
    val hasCode: Boolean = false,
    /** `null` sem conta, e nas mesas em que sou jogador. */
    val cloud: CloudState? = null,
    /** Uma mesa em que entrei pela internet. */
    val internet: Boolean = false,
)

/** O que a tela mostra, lido do `AppState` do núcleo. `pending`: da campanha aberta, o que ainda não foi ao mestre. */
data class Home(val name: String?, val campaigns: List<Campaign>, val net: Net? = null, val pending: Int = 0)

fun JSONObject.text(key: String) = if (isNull(key)) null else optString(key).ifEmpty { null }

fun parseHome(state: Any): Home {
    val json = state as JSONObject
    val list = json.getJSONArray("campaigns")
    return Home(
        name = json.text("name"),
        campaigns = List(list.length()) {
            val item = list.getJSONObject(it)
            Campaign(
                item.getString("campaign"),
                item.text("name"),
                gm = item.optBoolean("is_gm"),
                damaged = item.optBoolean("damaged"),
                hasCode = item.optBoolean("has_code"),
                cloud = cloudOf(item.text("cloud")),
                internet = item.optBoolean("online"),
            )
        },
        net = parseNet(json.optJSONObject("net")),
        pending = json.optJSONObject("snapshot")?.optJSONArray("pending")?.length() ?: 0,
    )
}
