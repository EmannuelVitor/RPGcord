package app.cantinho

import org.json.JSONArray
import org.json.JSONObject

// Como apps/desktop/src/game/InitiativePanel.tsx e prep/MonsterCards.tsx; quem ordena e passa a vez é o núcleo.

data class Entry(val id: String, val name: String, val value: Int, val color: String?)

/** O que a visão traz de um inimigo; `null`: não foi revelado. */
data class Enemy(
    val id: String,
    val name: String,
    val level: Long?,
    val health: Pair<Long, Long>?,
    /** Título e as linhas (rótulo, valor). */
    val lists: List<Pair<String, List<Pair<String, String>>>>,
)

data class Initiative(
    val entries: List<Entry> = emptyList(),
    private val active: String? = null,
    private val rounds: Int = 0,
    val running: Boolean = false,
    /** Pinos que ainda não estão na ordem. */
    val free: List<Token> = emptyList(),
    val enemies: List<Enemy> = emptyList(),
) {
    val current get() = if (running) entries.find { it.id == active } else null
    val round get() = if (running) "$rounds" else "—"
    val status get() = current?.let { "Turno de ${it.name}" } ?: if (running) "Em combate" else "Combate ainda não iniciado"
}

private val LISTS = mapOf("attributes" to "Atributos", "weaknesses" to "Fraquezas", "abilities" to "Habilidades")

private fun JSONArray?.objects() = if (this == null) emptyList() else List(length()) { getJSONObject(it) }

private fun enemy(id: String, token: JSONObject, gm: Boolean): Enemy? {
    val monster = token.getJSONObject("kind").optJSONObject("monster") ?: return null
    val sheet = monster.optJSONObject("sheet") ?: return null
    val revealed = monster.optJSONArray("revealed")?.let { list -> List(list.length()) { list.getString(it) } }.orEmpty()
    if (!gm && revealed.isEmpty()) return null
    fun sees(key: String) = gm || key in revealed
    return Enemy(
        id,
        monster.getString("name"),
        level = if (sees("level")) sheet.optLong("level") else null,
        health = if (sees("health")) sheet.optLong("hp") to sheet.optLong("maxHp") else null,
        // das listas o núcleo já só entrega o revelado
        lists = LISTS.mapNotNull { (key, title) ->
            val details = sheet.optJSONArray(key).objects().map { it.optString("label") to it.optString("value") }
            if (details.isEmpty()) null else title to details
        },
    )
}

fun parseInitiative(view: JSONObject, gm: Boolean, tokens: List<Token>): Initiative {
    val initiative = view.optJSONObject("initiative") ?: return Initiative(free = tokens)
    val raw = initiative.getJSONArray("entries").objects()
    val used = raw.mapNotNull { it.text("token") }
    return Initiative(
        entries = raw.map { entry ->
            val pin = tokens.find { it.id == entry.text("token") }
            Entry(entry.getString("id"), entry.getString("name"), entry.getInt("value"), pin?.color)
        },
        active = initiative.text("active"),
        rounds = initiative.getInt("round"),
        running = initiative.getBoolean("running"),
        free = tokens.filter { it.id !in used },
        enemies = used.mapNotNull { id -> view.getJSONObject("tokens").optJSONObject(id)?.let { enemy(id, it, gm) } },
    )
}

private fun command(type: String) = JSONObject().put("type", type)

private fun setInitiative(initiative: JSONObject) = command("set_initiative").put("initiative", initiative)

/** A ordem gravada agora em `view`, com as entradas trocadas. */
private fun reorder(view: JSONObject, change: (List<JSONObject>) -> List<JSONObject>): JSONObject {
    val initiative = view.getJSONObject("initiative")
    return setInitiative(initiative.put("entries", JSONArray(change(initiative.getJSONArray("entries").objects()))))
}

fun setValue(view: JSONObject, id: String, value: Int) =
    reorder(view) { entries -> entries.map { if (it.getString("id") == id) it.put("value", value) else it } }

fun removeEntry(view: JSONObject, id: String) = reorder(view) { entries -> entries.filter { it.getString("id") != id } }

fun addEntry(view: JSONObject, id: String, token: String?, name: String, value: Int) = reorder(view) {
    it + JSONObject().put("id", id).put("token", token ?: JSONObject.NULL).put("name", name).put("value", value)
}

fun clearInitiative() =
    setInitiative(JSONObject().put("entries", JSONArray()).put("active", JSONObject.NULL).put("round", 0).put("running", false))

fun advanceInitiative(forward: Boolean): JSONObject = command("advance_initiative").put("forward", forward)

fun rollInitiative(): JSONObject = command("roll_initiative")

/** Como no PC: corta as casas, e o que não é número vale 0. */
fun typedValue(text: String) = typedNumber(text)?.toInt() ?: 0
