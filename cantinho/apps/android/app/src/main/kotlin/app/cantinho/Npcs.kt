package app.cantinho

import org.json.JSONArray
import org.json.JSONObject

// Os NPCs do mestre e os comandos, como apps/desktop/src/prep/NpcPanel.tsx e core/api.ts.

data class Npc(val id: String, val name: String, val tags: List<String>, private val json: JSONObject) {
    fun text(key: String): String = json.optString(key)

    val item get() = RosterItem(id, name, listOf(text("role"), text("location")).filter { it.isNotEmpty() }.joinToString(" · "), tags)
}

private fun npcs(snapshot: JSONObject) = snapshot.optJSONObject("secrets")?.getJSONObject("npcs")

fun parseNpcs(snapshot: JSONObject): List<Npc>? = npcs(snapshot)?.let { all ->
    all.keys().asSequence().sorted().map { id ->
        val json = all.getJSONObject(id)
        val tags = json.getJSONArray("tags")
        Npc(id, json.getString("name"), List(tags.length()) { tags.getString(it) }, json)
    }.toList()
}

/** O resto o núcleo completa. */
fun newNpc(id: String): JSONObject = command("save_npc").put("npc", JSONObject().put("id", id).put("name", "Novo NPC"))

/** O NPC gravado agora em `snapshot`, com a mudança. */
fun editNpc(snapshot: JSONObject, id: String, change: JSONObject.() -> Unit): JSONObject =
    command("save_npc").put("npc", (npcs(snapshot)?.optJSONObject(id) ?: throw CoreException("not_found")).apply(change))

/** O núcleo apara, tira as vazias e as repetidas. */
fun JSONObject.putTags(text: String): JSONObject = put("tags", JSONArray(text.split(",")))

fun deleteNpc(id: String): JSONObject = command("delete_npc").put("id", id)
