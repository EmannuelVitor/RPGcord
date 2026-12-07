package app.cantinho

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size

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
