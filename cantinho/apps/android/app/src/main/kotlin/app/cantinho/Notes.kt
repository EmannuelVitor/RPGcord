package app.cantinho

import org.json.JSONArray
import org.json.JSONObject

/** Um jogador com quem posso compartilhar a nota. */
data class Sharer(val id: String, val name: String, val on: Boolean)

data class Notes(
    val content: String = "",
    val withGm: Boolean = false,
    val players: List<Sharer> = emptyList(),
    /** Notas de outras pessoas compartilhadas comigo: quem e o quê. */
    val shared: List<Pair<String, String>> = emptyList(),
    /** A partilha ainda não foi confirmada pelo mestre. */
    val waiting: Boolean = false,
)

private fun JSONArray?.strings() = if (this == null) emptyList() else List(length()) { getString(it) }

fun parseNotes(snapshot: JSONObject, view: JSONObject): Notes {
    val note = snapshot.optJSONObject("note") ?: return Notes()
    val members = view.optJSONObject("members") ?: JSONObject()
    val shared = view.optJSONObject("notes") ?: JSONObject()
    val with = note.optJSONArray("with").strings()
    val pending = snapshot.optJSONArray("pending") ?: JSONArray()
    fun name(player: String) = members.optJSONObject(player)?.getString("name")
    return Notes(
        content = note.getString("content"),
        withGm = note.getBoolean("with_gm"),
        players = members.keys().asSequence().sorted()
            .filter { it != view.getString("you") && it != view.getString("gm") }
            .map { Sharer(it, name(it)!!, it in with) }
            .toList(),
        shared = shared.keys().asSequence().sorted()
            .map { (name(it) ?: "Alguém que saiu") to shared.getString(it) }
            .toList(),
        waiting = (0 until pending.length()).any {
            pending.getJSONObject(it).getJSONObject("command").getString("type") == "publish_note"
        },
    )
}

/** Marca ou desmarca um jogador na nota como o núcleo a guarda. */
fun JSONObject.share(player: String, on: Boolean): JSONObject {
    val others = optJSONArray("with").strings() - player
    return put("with", JSONArray(if (on) others + player else others))
}
