package app.cantinho

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import org.junit.Assert.assertEquals
import org.junit.Test

class GeometryTest {
    private val view = Size(200f, 100f)

    @Test
    fun fitsLikeTheDesktop() {
        val image = Size(100f, 100f)
        assertEquals(Size(100f, 100f), fitSize(view, image, "contain"))
        assertEquals(Size(200f, 200f), fitSize(view, image, "cover"))
        assertEquals(view, fitSize(view, image, "stretch"))
        assertEquals(view, fitSize(view, null, "contain"))
    }

    @Test
    fun mapStartsCentered() {
        assertEquals(Rect(50f, 0f, 150f, 100f), Camera().rect(view, Size(100f, 100f)))
    }

    @Test
    fun zoomStaysInRange() {
        assertEquals(3f, Camera().move(view, view, Offset.Zero, Offset.Zero, 10f).zoom)
        assertEquals(0.5f, Camera().move(view, view, Offset.Zero, Offset.Zero, 0.1f).zoom)
    }

    @Test
    fun zoomKeepsThePointUnderTheFingers() {
        val at = Offset(50f, 25f)
        val rect = Camera().move(view, view, at, Offset.Zero, 2f).rect(view, view)
        // o ponto a 25% do mapa continua em `at`
        assertEquals(at.x, rect.left + rect.width * 0.25f, 0.001f)
        assertEquals(at.y, rect.top + rect.height * 0.25f, 0.001f)
    }

    @Test
    fun dragStopsAtTheEdgesAndASmallMapStaysCentered() {
        val far = Offset(1000f, -1000f)
        assertEquals(Offset(100f, -50f), Camera(zoom = 2f).move(view, view, Offset.Zero, far, 1f).offset)
        // -0.0 também é centro
        assertEquals(0f, Camera().move(view, view, Offset.Zero, far, 1f).offset.getDistance())
    }
}
