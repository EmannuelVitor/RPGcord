package app.cantinho

import org.json.JSONObject

data class Campaign(val id: String, val name: String)

/** O que a tela mostra, lido do `AppState` do núcleo. */
data class Home(val name: String?, val campaigns: List<Campaign>)

fun parseHome(state: Any): Home {
    val json = state as JSONObject
    val list = json.getJSONArray("campaigns")
    return Home(
        name = json.optString("name").takeIf { !json.isNull("name") && it.isNotEmpty() },
        campaigns = List(list.length()) {
            val item = list.getJSONObject(it)
            Campaign(item.getString("campaign"), item.optString("name").ifEmpty { "Sem nome" })
        },
    )
}
