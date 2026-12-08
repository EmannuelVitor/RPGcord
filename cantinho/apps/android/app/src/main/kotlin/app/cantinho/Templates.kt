package app.cantinho

import org.json.JSONException
import org.json.JSONObject

// Os modelos de ficha prontos e a importação, como em apps/desktop/src/game/TemplateEditor.tsx.

data class Preset(val id: String, val name: String, val description: String)

/** O comando que troca os campos da ficha, esperando a pessoa confirmar. */
data class TemplateChange(val campaign: String, val title: String, val command: JSONObject)

fun parsePresets(catalog: Any): List<Preset> {
    val presets = (catalog as JSONObject).getJSONArray("presets")
    return List(presets.length()) {
        val preset = presets.getJSONObject(it)
        Preset(preset.getString("id"), preset.getString("name"), preset.getString("description"))
    }
}

fun applyPreset(id: String): JSONObject = command("apply_preset").put("preset", id)

/** O conteúdo do arquivo vai como veio: quem confere o modelo é o núcleo. */
fun importTemplate(file: ByteArray): JSONObject = try {
    command("set_template").put("template", JSONObject(file.decodeToString()))
} catch (e: JSONException) {
    throw CoreException("invalid")
}
