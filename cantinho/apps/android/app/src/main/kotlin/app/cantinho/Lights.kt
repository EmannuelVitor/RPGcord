package app.cantinho

import androidx.compose.ui.geometry.Offset
import kotlin.math.roundToInt
import org.json.JSONArray
import org.json.JSONObject

// As luzes, os limites e os números da cena, como apps/desktop/src/map (lights.ts, ScenePanel.tsx).

data class Light(
    val id: String,
    val name: String,
    val x: Float,
    val y: Float,
    val bright: Float,
    val dim: Float,
    val intensity: Float,
    val color: String,
    val enabled: Boolean,
)

/** Onde os jogadores podem andar, em % do mapa. */
data class Bounds(val enabled: Boolean, val left: Float, val top: Float, val right: Float, val bottom: Float)

fun parseLight(json: JSONObject) = Light(
    json.getString("id"),
    json.getString("name"),
    json.getDouble("x").toFloat(),
    json.getDouble("y").toFloat(),
    json.getDouble("bright").toFloat(),
    json.getDouble("dim").toFloat(),
    json.getDouble("intensity").toFloat(),
    json.getString("color"),
    json.getBoolean("enabled"),
)

fun parseBounds(json: JSONObject) = Bounds(
    json.getBoolean("enabled"),
    json.getDouble("left").toFloat(),
    json.getDouble("top").toFloat(),
    json.getDouble("right").toFloat(),
    json.getDouble("bottom").toFloat(),
)

fun newLight(id: String, at: Offset) = Light(id, "Nova luz", at.x, at.y, 8f, 16f, 0.85f, "#ffd27a", enabled = true)

/** As que iluminam; as apagadas só aparecem no marcador do mestre. */
fun List<Light>.lit() = filter { it.enabled }

/** Esta luz no lugar da antiga, ou no fim. */
fun List<Light>.with(light: Light) = if (any { it.id == light.id }) map { if (it.id == light.id) light else it } else this + light

private fun Light.json() = JSONObject().put("id", id).put("name", name).put("x", x.toDouble()).put("y", y.toDouble())
    .put("bright", bright.toDouble()).put("dim", dim.toDouble()).put("intensity", intensity.toDouble())
    .put("color", color).put("enabled", enabled)

private fun editLights(view: JSONObject, change: (List<JSONObject>) -> List<JSONObject>) = setScene(view) {
    val now = getJSONArray("lights").let { list -> List(list.length()) { list.getJSONObject(it) } }
    put("lights", JSONArray(change(now)))
}

fun saveLight(view: JSONObject, light: Light) = editLights(view) { all ->
    if (all.any { it.getString("id") == light.id }) all.map { if (it.getString("id") == light.id) light.json() else it } else all + light.json()
}

/** Muda só o que foi pedido na luz gravada agora. */
fun editLight(view: JSONObject, id: String, change: JSONObject.() -> Unit) =
    editLights(view) { all -> all.map { if (it.getString("id") == id) it.apply(change) else it } }

fun JSONObject.putPlace(at: Offset) {
    put("x", at.x.toDouble())
    put("y", at.y.toDouble())
}

fun deleteLight(view: JSONObject, id: String) = editLights(view) { all -> all.filter { it.getString("id") != id } }

fun editBounds(view: JSONObject, change: JSONObject.() -> Unit) = setScene(view) { getJSONObject("bounds").change() }

/** O núcleo recusa decimal. */
fun gridSize(typed: String) = typed.toDoubleOrNull()?.roundToInt()?.takeIf { it != 0 } ?: 48

fun percentTyped(typed: String) = typed.replace(',', '.').toDoubleOrNull() ?: 0.0
