package app.cantinho

import org.json.JSONObject

// O bestiário do mestre e os comandos, como apps/desktop/src/prep/PreparePanel.tsx e core/api.ts.

data class Creature(val id: String, val name: String, val color: String, val hasImage: Boolean, val sheet: MonsterSheet)

private fun creatures(snapshot: JSONObject) = snapshot.optJSONObject("secrets")?.getJSONObject("creatures")

fun parseCreatures(snapshot: JSONObject): List<Creature>? = creatures(snapshot)?.let { all ->
    all.keys().asSequence().sorted().map { id ->
        val json = all.getJSONObject(id)
        Creature(id, json.getString("name"), json.getString("color"), !json.isNull("image"), parseMonsterSheet(json.getJSONObject("sheet")))
    }.toList()
}

private fun saved(snapshot: JSONObject, id: String) = creatures(snapshot)?.optJSONObject(id) ?: throw CoreException("not_found")

/** O resto o núcleo completa. */
fun newCreature(id: String): JSONObject = command("save_creature").put("creature", JSONObject().put("id", id).put("name", "Nova criatura"))

/** A criatura gravada agora em `snapshot`, com a mudança. */
fun editCreature(snapshot: JSONObject, id: String, change: JSONObject.() -> Unit): JSONObject =
    command("save_creature").put("creature", saved(snapshot, id).apply(change))

fun editCreatureSheet(snapshot: JSONObject, id: String, change: JSONObject.() -> Unit) =
    editCreature(snapshot, id) { getJSONObject("sheet").change() }

fun deleteCreature(id: String): JSONObject = command("delete_creature").put("id", id)

/** Um pino com a cópia da criatura como está gravada agora. */
fun placeCreature(snapshot: JSONObject, token: String, id: String): JSONObject = with(saved(snapshot, id)) {
    monsterPin(token, getString("name"), getString("color"), optJSONObject("image"), getJSONObject("sheet"))
}
