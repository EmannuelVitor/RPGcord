package app.cantinho

import org.json.JSONArray
import org.json.JSONObject

// Como apps/desktop/src/game/rolls.ts; quem sorteia e ajusta os limites é o núcleo.

val MODES = mapOf("sum" to "Somar todos", "highest" to "Maior dado", "lowest" to "Menor dado")

data class Spec(val sides: Int, val quantity: Int, val modifier: Int, val mode: String) {
    val formula get() = "${quantity}d$sides" + if (modifier == 0) "" else " %+d".format(modifier)
}

data class Roll(val id: String, val who: String, val spec: Spec, val results: List<Int>, val total: Int, val at: Long)

/** Uma barra do meu personagem. */
data class Status(val label: String, val current: Int, val max: Int)

data class Dice(
    /** Do mais novo ao mais antigo. */
    val rolls: List<Roll> = emptyList(),
    /** O meu personagem; `null` se não tenho. */
    val character: String? = null,
    val status: List<Status> = emptyList(),
    /** Rolagens que o mestre ainda não sorteou. */
    val waiting: Int = 0,
)

private fun JSONArray?.objects() = if (this == null) emptyList() else List(length()) { getJSONObject(it) }

fun parseDice(snapshot: JSONObject, view: JSONObject): Dice {
    val members = view.optJSONObject("members")
    val characters = view.getJSONObject("characters")
    fun characterOf(player: String) =
        members?.optJSONObject(player)?.text("character")?.let(characters::optJSONObject)

    /** "Personagem (Pessoa)", ou só o nome que a rolagem guardou. */
    fun who(player: String, saved: String): String {
        val character = characterOf(player)?.text("name")
        return if (character == null || character == saved) saved else "$character ($saved)"
    }
    val mine = characterOf(view.getString("you"))
    val fields = view.optJSONObject("template")?.optJSONArray("fields").objects()
    return Dice(
        rolls = view.optJSONArray("rolls").objects().asReversed().map { roll ->
            val spec = roll.getJSONObject("spec")
            val outcome = roll.getJSONObject("outcome")
            val results = outcome.getJSONArray("results")
            Roll(
                id = roll.getString("id"),
                who = who(roll.getString("player"), roll.getString("player_name")),
                spec = Spec(spec.getInt("sides"), spec.getInt("quantity"), spec.getInt("modifier"), spec.getString("mode")),
                results = List(results.length()) { results.getInt(it) },
                total = outcome.getInt("total"),
                at = roll.getLong("created_at"),
            )
        },
        character = mine?.let { it.text("name") ?: "Sem nome" },
        status = if (mine == null) {
            emptyList()
        } else {
            fields.filter { it.getString("type") == "status" }.map {
                val value = mine.optJSONObject("fields")?.optJSONObject(it.getString("id"))
                Status(it.getString("label"), value?.optInt("current") ?: 0, value?.optInt("max") ?: 0)
            }
        },
        waiting = snapshot.optJSONArray("pending").objects()
            .count { it.getJSONObject("command").getString("type") == "roll" },
    )
}

fun rollCommand(spec: Spec): JSONObject = JSONObject().put("type", "roll").put(
    "spec",
    JSONObject().put("sides", spec.sides).put("quantity", spec.quantity).put("modifier", spec.modifier).put("mode", spec.mode),
)

fun deleteRoll(id: String): JSONObject = JSONObject().put("type", "delete_roll").put("id", id)

/** Os dados que existem, do catálogo do núcleo. */
fun parseFaces(catalog: Any): List<Int> {
    val dice = (catalog as JSONObject).getJSONArray("dice")
    return List(dice.length()) { dice.getInt(it) }
}
