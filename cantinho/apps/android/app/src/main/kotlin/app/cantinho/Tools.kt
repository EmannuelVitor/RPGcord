package app.cantinho

import androidx.compose.ui.geometry.Offset
import org.json.JSONArray
import org.json.JSONObject

// O pincel da névoa e as mudanças na cena, como apps/desktop/src (map/useBrush.ts, core/api.ts).

/** `radius` em % da largura do mapa. */
data class FogTool(val reveal: Boolean, val radius: Int)

/** Um traço: parte do que já está revelado e é gravado uma vez, ao soltar. */
class FogStroke(var areas: List<Area>, private val tool: FogTool) {
    private var last: Offset? = null

    fun paint(at: Offset, aspect: Float) {
        val radius = tool.radius.toFloat()
        if (!farEnough(last, at, radius, aspect)) return
        areas = stroke(areas, at, tool.reveal, radius, aspect)
        last = at
    }
}

/** A cena vai inteira: a gravada agora em `view`, com a mudança. */
fun setScene(view: JSONObject, change: JSONObject.() -> Unit): JSONObject {
    val scene = view.optJSONObject("scene")?.getJSONObject("here") ?: throw CoreException("not_found")
    return JSONObject().put("type", "set_scene").put("scene", scene.apply(change))
}

fun JSONObject.putAreas(areas: List<Area>) {
    val list = areas.map { JSONObject().put("x", it.x.toDouble()).put("y", it.y.toDouble()).put("radius", it.radius.toDouble()) }
    put("revealed", JSONArray(list))
}

/** Tira o jogador da cena, ou o traz de volta. */
fun exclude(view: JSONObject, player: String, out: Boolean) = setScene(view) {
    val others = getJSONArray("excluded").let { list -> List(list.length()) { list.getString(it) } } - player
    put("excluded", JSONArray(if (out) others + player else others))
}
