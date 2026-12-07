package app.cantinho

import androidx.compose.ui.geometry.Offset
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class ToolsTest {
    private val at = Offset(10f, 10f)

    // os casos de apps/desktop/src/map/geometry.test.ts
    @Test
    fun revealAddsACircleAndHideRemovesTheOnesUnderTheBrush() {
        assertEquals(listOf(Area(10f, 10f, 8f)), stroke(emptyList(), at, true, 8f, 1f))
        val near = Area(10f, 18f, 4f)
        val far = Area(10f, 19f, 4f)
        assertEquals(listOf(far), stroke(listOf(near, far), at, false, 8f, 1f))
    }

    @Test
    fun marksAgainOnlyAfterHalfABrush() {
        assertTrue(farEnough(null, Offset.Zero, 10f, 1f))
        assertFalse(farEnough(Offset.Zero, Offset(4f, 0f), 10f, 1f))
        assertTrue(farEnough(Offset.Zero, Offset(6f, 0f), 10f, 1f))
    }

    @Test
    fun aStrokeKeepsWhatWasThereAndSkipsCloseCircles() {
        val old = Area(80f, 80f, 5f)
        val line = FogStroke(listOf(old), FogTool(reveal = true, radius = 10))
        listOf(10f, 12f, 20f).forEach { line.paint(Offset(it, 10f), 1f) }
        assertEquals(listOf(old, Area(10f, 10f, 10f), Area(20f, 10f, 10f)), line.areas)
    }

    private fun view(scene: String = """{"here":{"name":"Torre","fog":true,"vision_radius":12,"excluded":["bob"],"revealed":[]}}""") =
        JSONObject("""{"scene":$scene}""")

    private fun saved(command: JSONObject): JSONObject {
        assertEquals("set_scene", command.getString("type"))
        return command.getJSONObject("scene")
    }

    @Test
    fun aSceneChangePreservesTheRest() {
        val scene = saved(setScene(view()) { putAreas(listOf(Area(1f, 2f, 3f))) })
        assertEquals("""[{"x":1,"y":2,"radius":3}]""", scene.getJSONArray("revealed").toString())
        assertEquals("Torre", scene.getString("name"))
        assertEquals(12, scene.getInt("vision_radius"))
        assertThrows(CoreException::class.java) { setScene(view("\"away\"")) {} }
    }

    @Test
    fun leavingAndReturningToTheScene() {
        fun excluded(player: String, out: Boolean) = saved(exclude(view(), player, out)).getJSONArray("excluded").toString()
        assertEquals("""["bob","eu"]""", excluded("eu", true))
        assertEquals("""["bob"]""", excluded("bob", true))
        assertEquals("[]", excluded("bob", false))
    }
}
