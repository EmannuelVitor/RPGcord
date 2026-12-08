package app.cantinho

import org.json.JSONArray
import org.json.JSONObject
import java.math.BigDecimal
import java.util.UUID

// Como apps/desktop/src/game (SheetPanel.tsx, sheets.ts); quem valida e ajusta é o núcleo.

val CATEGORIES = mapOf(
    "attributes" to "Atributos",
    "skills" to "Perícias",
    "abilities" to "Habilidades / Magias",
    "inventory" to "Inventário / Equipamentos",
)

data class Field(val id: String, val type: String, val label: String, val category: String, val placeholder: String?, val formula: String?)

/** `values`: por id do campo, como vieram (texto, número, booleano ou `{current, max}`). */
data class Character(val id: String, val name: String, val owner: String, val controllers: List<String>, val values: Map<String, Any>) {
    val title get() = name.ifEmpty { "Sem nome" }
}

data class Player(val id: String, val name: String, val character: String?)

data class Sheets(
    val you: String = "",
    val gm: Boolean = false,
    val template: String = "",
    val systemId: String = "",
    val systemName: String = "",
    val fields: List<Field> = emptyList(),
    val characters: List<Character> = emptyList(),
    val players: List<Player> = emptyList(),
    /** Há criação ou edição que o mestre ainda não confirmou. */
    val waiting: Boolean = false,
) {
    /** A ficha a mostrar: a escolhida, a que já está na tela, a minha ou a primeira. */
    fun shown(selected: String?, onScreen: String?): Character? {
        fun find(id: String?) = characters.find { it.id == id }
        return find(selected) ?: find(onScreen) ?: find(players.find { it.id == you }?.character)
            ?: characters.find { you in it.controllers } ?: characters.firstOrNull()
    }

    fun canEdit(character: Character) = gm || you in character.controllers

    fun canDelete(character: Character) = gm || character.owner == you

    val canCreate get() = gm || characters.none { it.owner == you }
}

private fun JSONObject?.entries() = if (this == null) emptyList() else keys().asSequence().sorted().map { it to get(it) }.toList()

private fun JSONArray?.strings() = if (this == null) emptyList() else List(length()) { getString(it) }

fun parseSheets(snapshot: JSONObject, view: JSONObject): Sheets {
    val you = view.getString("you")
    val template = view.optJSONObject("template")
    val fields = template?.optJSONArray("fields")
    val pending = snapshot.optJSONArray("pending")
    return Sheets(
        you = you,
        gm = view.getString("gm") == you,
        template = template?.text("name").orEmpty(),
        systemId = template?.text("systemId").orEmpty(),
        systemName = template?.text("systemName").orEmpty(),
        fields = List(fields?.length() ?: 0) {
            val field = fields!!.getJSONObject(it)
            Field(
                field.getString("id"),
                field.getString("type"),
                field.getString("label"),
                field.optString("category"),
                field.text("placeholder"),
                field.text("formula"),
            )
        },
        characters = view.optJSONObject("characters").entries().map { (id, value) ->
            val json = value as JSONObject
            Character(
                id,
                json.text("name").orEmpty(),
                json.optString("owner"),
                json.optJSONArray("controllers").strings(),
                json.optJSONObject("fields").entries().toMap(),
            )
        },
        players = view.optJSONObject("members").entries().map { (id, value) ->
            val json = value as JSONObject
            Player(id, json.getString("name"), json.text("character"))
        },
        waiting = (0 until (pending?.length() ?: 0)).any {
            pending!!.getJSONObject(it).getJSONObject("command").getString("type") in listOf("create_character", "update_character")
        },
    )
}

fun number(value: Any?) = (value as? Number)?.toDouble() ?: 0.0

fun shownNumber(value: Any?): String = BigDecimal.valueOf(number(value)).stripTrailingZeros().toPlainString()

/** `null`: não é um número, e nada se grava. */
fun typedNumber(text: String): Double? =
    if (text.isBlank()) 0.0 else text.trim().replace(',', '.').toDoubleOrNull()?.takeIf { it.isFinite() }

/** O status com `part` (`current` ou `max`) trocado. */
fun statusWith(value: Any?, part: String, to: Double): JSONObject {
    val status = value as? JSONObject
    return JSONObject().put("current", number(status?.opt("current"))).put("max", number(status?.opt("max"))).put(part, to)
}

fun newId() = UUID.randomUUID().toString().replace("-", "")

fun createCharacter(id: String, name: String): JSONObject =
    command("create_character").put("id", id).put("owner", JSONObject.NULL).put("name", name).put("fields", JSONObject())

private fun update(id: String, name: Any, fields: JSONObject) =
    command("update_character").put("id", id).put("name", name).put("fields", fields)

fun renameCharacter(id: String, name: String): JSONObject = update(id, name, JSONObject())

/** Um campo só, calculado sobre o valor que está gravado agora em `view`. */
fun fieldCommand(view: JSONObject, id: String, field: String, change: (Any?) -> Any): JSONObject {
    val character = view.getJSONObject("characters").optJSONObject(id) ?: throw CoreException("not_found")
    val now = character.optJSONObject("fields")?.opt(field)
    return update(id, JSONObject.NULL, JSONObject().put(field, change(now)))
}

fun deleteCharacter(id: String): JSONObject = command("delete_character").put("id", id)

fun linkCharacter(player: String, character: String?): JSONObject =
    command("link_character").put("player", player).put("character", character ?: JSONObject.NULL)
