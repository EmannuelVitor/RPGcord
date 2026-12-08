package app.cantinho

import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculatePan
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt
import org.json.JSONArray
import org.json.JSONObject

// O pincel da névoa e as mudanças na cena, como apps/desktop/src (map/useBrush.ts, core/api.ts).

/** O cenário gravado agora em `view`, com a mudança. */
fun editAsset(view: JSONObject, id: String, change: JSONObject.() -> Unit): JSONObject {
    val asset = view.getJSONObject("assets").optJSONObject(id) ?: throw CoreException("not_found")
    return JSONObject().put("type", "save_asset").put("asset", asset.put("id", id).apply(change))
}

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

/**
 * O gesto do pincel: um dedo pinta; um segundo dedo passa a dar zoom. `false` se o traço não vale,
 * porque virou pinça ou o sistema tomou o toque.
 */
suspend fun AwaitPointerEventScope.brush(
    down: PointerInputChange,
    paint: (Offset) -> Unit,
    pinch: (at: Offset, pan: Offset, factor: Float) -> Unit,
): Boolean {
    var painting = true
    down.consume()
    paint(down.position)
    while (true) {
        val event = awaitPointerEvent()
        if (event.changes.size > 1 || event.changes.any { it.isConsumed }) painting = false
        if (painting) {
            paint(event.changes[0].position)
        } else {
            val pan = event.calculatePan()
            val factor = event.calculateZoom()
            if (pan != Offset.Zero || factor != 1f) pinch(event.calculateCentroid(useCurrent = false), pan, factor)
        }
        event.changes.forEach { it.consume() }
        if (event.changes.none { it.pressed }) return painting
    }
}

/** Mover, revelar e encobrir; `reveal` nulo é mover. */
@Composable
fun ToolButtons(reveal: Boolean?, onPick: (reveal: Boolean?) -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        listOf(null to "Mover", true to "Revelar", false to "Encobrir").forEach { (value, label) ->
            FilterChip(value == reveal, { onPick(value) }, { Text(label) })
        }
    }
}

/** A barra sobre o mapa enquanto se espera o toque da luz nova. */
@Composable
fun PlaceBar(onCancel: () -> Unit, modifier: Modifier) {
    Surface(modifier, shape = MaterialTheme.shapes.medium, color = MaterialTheme.colorScheme.surfaceContainer) {
        Row(Modifier.padding(start = 12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text("Toque no mapa para colocar a luz", Modifier.weight(1f, fill = false))
            TextButton(onCancel) { Labeled(Lucide.X, "Cancelar") }
        }
    }
}

/** A barra sobre o mapa enquanto se pinta. */
@Composable
fun BrushBar(tool: FogTool, onPick: (reveal: Boolean?) -> Unit, onRadius: (Int) -> Unit, modifier: Modifier) {
    Surface(modifier, shape = MaterialTheme.shapes.medium, color = MaterialTheme.colorScheme.surfaceContainer) {
        Column(Modifier.padding(horizontal = 12.dp, vertical = 4.dp)) {
            ToolButtons(tool.reveal, onPick)
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Pincel (${tool.radius}%)", style = MaterialTheme.typography.bodySmall)
                Slider(tool.radius.toFloat(), { onRadius(it.roundToInt()) }, Modifier.weight(1f).padding(start = 8.dp), valueRange = 2f..30f)
            }
        }
    }
}
