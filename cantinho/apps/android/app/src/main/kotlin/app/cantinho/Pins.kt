package app.cantinho

import org.json.JSONArray
import org.json.JSONObject

// O cartão de um pino e os comandos, como apps/desktop/src/map (Tokens.tsx, pieces.ts) e prep/monsters.ts.

data class Detail(val id: String, val label: String, val value: String)

/** `lists`: por chave de [DETAIL_LISTS]. */
data class MonsterSheet(val level: Long, val hp: Long, val maxHp: Long, val lists: Map<String, List<Detail>>)

/** `prefix` é como o núcleo nomeia o que é revelado. */
class DetailList(val key: String, val prefix: String, val title: String, val one: String)

val DETAIL_LISTS = listOf(
    DetailList("attributes", "attribute", "Atributos", "Novo atributo"),
    DetailList("weaknesses", "weakness", "Fraquezas", "Nova fraqueza"),
    DetailList("abilities", "ability", "Habilidades", "Nova habilidade"),
)

private fun JSONArray?.objects() = if (this == null) emptyList() else List(length()) { getJSONObject(it) }

fun parseMonsterSheet(sheet: JSONObject) = MonsterSheet(
    sheet.optLong("level"),
    sheet.optLong("hp"),
    sheet.optLong("maxHp"),
    DETAIL_LISTS.associate { list ->
        list.key to sheet.optJSONArray(list.key).objects().map { Detail(it.getString("id"), it.optString("label"), it.optString("value")) }
    }.filterValues { it.isNotEmpty() },
)

/** Quem vê os botões de fixar e tirar; quem decide de verdade é o núcleo. */
fun Board.handles(token: Token) = gm || token.mine

val Board.missingPin get() = !gm && tokens.none { it.mine }

fun command(type: String): JSONObject = JSONObject().put("type", type)

/** Um pino novo, no centro do mapa; sem cor, o núcleo escolhe. */
private fun newToken(id: String, kind: JSONObject, color: String = ""): JSONObject = command("save_token").put(
    "token",
    JSONObject().put("id", id).put("x", 50).put("y", 50).put("color", color).put("hidden", false)
        .put("locked_by", JSONObject.NULL).put("vision", JSONObject.NULL).put("kind", kind),
)

/** `image`: a referência devolvida pelo núcleo, se houver. Sem `sheet`, o núcleo cria uma vazia. */
fun monsterPin(id: String, name: String, color: String, image: JSONObject?, sheet: JSONObject? = null): JSONObject {
    val monster = JSONObject().put("name", name).put("image", image ?: JSONObject.NULL).putOpt("sheet", sheet)
    return newToken(id, JSONObject().put("monster", monster), color)
}

/** O pino do jogador; antes cria a ficha, se ainda não houver uma. */
fun placeMine(view: JSONObject, newCharacter: String, id: String): List<JSONObject> {
    val you = view.getString("you")
    val characters = view.getJSONObject("characters")
    val mine = characters.keys().asSequence().sorted().firstOrNull { key ->
        val character = characters.getJSONObject(key)
        val controllers = character.getJSONArray("controllers")
        character.getString("owner") == you || (0 until controllers.length()).any { controllers.getString(it) == you }
    }
    fun pin(character: String) = newToken(id, JSONObject().put("hero", JSONObject().put("character", character)))
    if (mine != null) return listOf(pin(mine))
    val name = view.getJSONObject("members").optJSONObject(you)?.text("name") ?: "Herói"
    return listOf(createCharacter(newCharacter, name), pin(newCharacter))
}

/** O pino gravado agora em `view`, com a mudança. */
fun editToken(view: JSONObject, id: String, change: JSONObject.() -> Unit): JSONObject {
    val token = view.getJSONObject("tokens").optJSONObject(id) ?: throw CoreException("not_found")
    return command("save_token").put("token", token.put("id", id).apply(change))
}

private fun editMonster(view: JSONObject, id: String, change: JSONObject.() -> Unit) =
    editToken(view, id) { getJSONObject("kind").getJSONObject("monster").change() }

fun toggleReveal(view: JSONObject, id: String, key: String) = editMonster(view, id) {
    val now = optJSONArray("revealed")?.let { list -> List(list.length()) { list.getString(it) } }.orEmpty()
    put("revealed", JSONArray(if (key in now) now - key else now + key))
}

fun editPinSheet(view: JSONObject, id: String, change: JSONObject.() -> Unit) =
    editMonster(view, id) { getJSONObject("sheet").change() }

// As mudanças numa ficha de criatura.

private fun JSONObject.details(list: String, change: (List<JSONObject>) -> List<JSONObject>) {
    put(list, JSONArray(change(optJSONArray(list).objects())))
}

fun JSONObject.addDetail(list: DetailList, id: String) =
    details(list.key) { it + JSONObject().put("id", id).put("label", list.one).put("value", "") }

/** `part`: `label` ou `value`. */
fun JSONObject.setDetail(list: String, id: String, part: String, to: String) =
    details(list) { all -> all.map { if (it.getString("id") == id) it.put(part, to) else it } }

fun JSONObject.removeDetail(list: String, id: String) = details(list) { all -> all.filter { it.getString("id") != id } }

fun lockToken(id: String, locked: Boolean): JSONObject = command("lock_token").put("id", id).put("locked", locked)

fun deleteToken(id: String): JSONObject = command("delete_token").put("id", id)
