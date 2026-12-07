package app.cantinho

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class DragTest {
    private val map = Rect(100f, 50f, 300f, 150f)

    private fun pin(id: String, x: Float, y: Float, hero: Boolean = true, mine: Boolean = false, locked: Boolean = false) =
        Token(x, y, "#112233", false, id, hero, image = null, vision = null, mine = mine, id = id, locked = locked)

    private fun board(gm: Boolean, vararg tokens: Token) = Board("c1", "Mesa", gm, null, tokens.toList(), emptyList())

    @Test
    fun dragMovesByTheDistanceOfTheFingerInPercentOfTheMap() {
        assertEquals(Offset(35f, 30f), map.dragged(Offset(25f, 40f), Offset(20f, -10f)))
    }

    @Test
    fun dragStaysOnTheMap() {
        assertEquals(Offset(100f, 0f), map.dragged(Offset(25f, 40f), Offset(900f, -900f)))
    }

    @Test
    fun touchesThePinUnderTheFinger() {
        // o pino a 50%,50% está em 200,100
        val board = board(true, pin("a", 50f, 50f))
        assertEquals("a", board.touched(map, Offset(210f, 110f), 24f)?.id)
        assertNull(board.touched(map, Offset(240f, 100f), 24f))
    }

    @Test
    fun touchesThePinDrawnOnTopWhichIsAHero() {
        val board = board(true, pin("heroi", 50f, 50f), pin("lobo", 50f, 50f, hero = false))
        assertEquals("heroi", board.touched(map, Offset(200f, 100f), 24f)?.id)
    }

    @Test
    fun playerTouchesAnyHeroButCreaturesAreOnlyDrawing() {
        fun touched(token: Token, gm: Boolean = false) = board(gm, token).touched(map, Offset(200f, 100f), 24f)?.id
        assertEquals("a", touched(pin("a", 50f, 50f, locked = true)))
        assertNull(touched(pin("a", 50f, 50f, hero = false)))
        assertEquals("a", touched(pin("a", 50f, 50f, hero = false), gm = true))
    }

    @Test
    fun playerOnlyMovesOwnUnlockedPin() {
        fun movable(token: Token, gm: Boolean = false) = board(gm, token).movable(token)
        assertTrue(movable(pin("a", 50f, 50f, mine = true)))
        assertFalse(movable(pin("a", 50f, 50f, mine = true, locked = true)))
        assertFalse(movable(pin("a", 50f, 50f)))
        assertTrue(movable(pin("a", 50f, 50f, locked = true), gm = true))
    }

    @Test
    fun onlyTheGmGrabsALightAndHeroesStayOnTop() {
        val lamp = newLight("luz", Offset(50f, 50f))
        val scene = Scene("Cena", null, false, 48, "contain", false, false, 14f, emptyList(), lights = listOf(lamp))
        fun grabbed(gm: Boolean, vararg tokens: Token) =
            board(gm, *tokens).copy(scene = scene).touchedLight(map, Offset(200f, 100f), 24f)?.id
        assertEquals("luz", grabbed(true))
        // a luz é desenhada sobre as criaturas e sob os heróis
        assertEquals("luz", grabbed(true, pin("lobo", 50f, 50f, hero = false)))
        assertNull(grabbed(true, pin("heroi", 50f, 50f)))
        assertNull(grabbed(false))
    }
}
