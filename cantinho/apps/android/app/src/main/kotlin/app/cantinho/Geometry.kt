package app.cantinho

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import kotlin.math.hypot

// As mesmas contas de apps/desktop/src/map/geometry.ts: posições em % do mapa, raios em % da largura.

/** O tamanho do mapa a 100% de zoom. */
fun fitSize(view: Size, image: Size?, fit: String): Size {
    if (image == null || fit == "stretch") return view
    val wide = view.width / image.width
    val tall = view.height / image.height
    val scale = if (fit == "cover") maxOf(wide, tall) else minOf(wide, tall)
    return Size(image.width * scale, image.height * scale)
}

/** Zoom e deslocamento a partir do centro. `base` é o mapa a 100%. */
data class Camera(val zoom: Float = 1f, val offset: Offset = Offset.Zero) {
    /** Onde o mapa está na janela. */
    fun rect(view: Size, base: Size): Rect {
        val size = base * zoom
        val corner = Offset((view.width - size.width) / 2, (view.height - size.height) / 2) + offset
        return Rect(corner, size)
    }

    /** Pinça em `at` e arraste de `pan`; o mapa não sai da janela. */
    fun move(view: Size, base: Size, at: Offset, pan: Offset, factor: Float): Camera {
        val next = (zoom * factor).coerceIn(0.5f, 3f)
        val from = at - Offset(view.width / 2, view.height / 2)
        val moved = from - (from - offset) * (next / zoom) + pan
        val x = maxOf(0f, (base.width * next - view.width) / 2)
        val y = maxOf(0f, (base.height * next - view.height) / 2)
        return Camera(next, Offset(moved.x.coerceIn(-x, x), moved.y.coerceIn(-y, y)))
    }
}

fun Rect.at(x: Float, y: Float) = Offset(left + width * x / 100, top + height * y / 100)

/** Onde fica, em % do mapa, o que estava em `from` e andou `by` pixels, sem sair do mapa. */
fun Rect.dragged(from: Offset, by: Offset) = Offset(
    (from.x + by.x * 100 / width).coerceIn(0f, 100f),
    (from.y + by.y * 100 / height).coerceIn(0f, 100f),
)

/** O pino sob o dedo, o de cima. Para o jogador a criatura é só desenho. Sem pino, o gesto é do mapa. */
fun Board.touched(map: Rect, finger: Offset, reach: Float): Token? =
    // os heróis são desenhados por cima das criaturas
    tokens.sortedBy { it.hero }.lastOrNull { (gm || it.hero) && (map.at(it.x, it.y) - finger).getDistance() <= reach }

/** O marcador de luz sob o dedo, só do mestre. Fica sobre as criaturas e sob os heróis. */
fun Board.touchedLight(map: Rect, finger: Offset, reach: Float): Light? {
    if (!gm || touched(map, finger, reach)?.hero == true) return null
    return scene?.lights?.lastOrNull { (map.at(it.x, it.y) - finger).getDistance() <= reach }
}

/** `at` na janela, em % do mapa. */
fun Rect.percent(at: Offset) = dragged(Offset.Zero, at - topLeft)

/** `aspect` é a altura do mapa dividida pela largura. */
private fun distance(a: Offset, b: Offset, aspect: Float) = hypot(a.x - b.x, (a.y - b.y) * aspect)

fun stroke(areas: List<Area>, at: Offset, reveal: Boolean, radius: Float, aspect: Float): List<Area> =
    if (reveal) areas + Area(at.x, at.y, radius) else areas.filter { distance(Offset(it.x, it.y), at, aspect) > radius }

/** Sem isto um arraste curto geraria centenas de círculos quase iguais. */
fun farEnough(last: Offset?, at: Offset, radius: Float, aspect: Float) = last == null || distance(last, at, aspect) >= radius / 2
