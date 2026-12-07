package app.cantinho

import androidx.compose.ui.geometry.Offset
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class LightsTest {
    private fun view() = JSONObject(
        """{"scene":{"here":{"name":"Torre","ambient_light":0,
        "bounds":{"enabled":false,"left":3,"top":5,"right":97,"bottom":95},
        "lights":[{"id":"a","name":"Fogueira","x":1,"y":2,"bright":6,"dim":16,"intensity":0.5,"color":"#ff8030","enabled":true},
                  {"id":"b","name":"Vela","x":3,"y":4,"bright":1,"dim":3,"intensity":1,"color":"#ffffff","enabled":false}]}},
        "assets":{"z":{"name":"Baú","hidden":false,"locked":false,"layer":2}}}""",
    )

    private fun scene(command: JSONObject): JSONObject {
        assertEquals("set_scene", command.getString("type"))
        val scene = command.getJSONObject("scene")
        assertEquals("Torre", scene.getString("name"))
        return scene
    }

    private fun lights(command: JSONObject) = scene(command).getJSONArray("lights").let { list -> List(list.length()) { list.getJSONObject(it) } }

    // os valores de apps/desktop/src/map/lights.ts
    @Test
    fun aNewLightStartsLikeOnThePc() {
        assertEquals(Light("n", "Nova luz", 10f, 20f, 8f, 16f, 0.85f, "#ffd27a", true), newLight("n", Offset(10f, 20f)))
    }

    @Test
    fun savingReplacesTheLightOrAddsItAtTheEnd() {
        val edited = lights(saveLight(view(), Light("a", "Brasa", 7f, 8f, 2f, 9f, 0.25f, "#ffd27a", false)))
        assertEquals(listOf("Brasa", "Vela"), edited.map { it.getString("name") })
        assertEquals(Light("a", "Brasa", 7f, 8f, 2f, 9f, 0.25f, "#ffd27a", false), parseLight(edited[0]))
        assertEquals(listOf("a", "b", "n"), lights(saveLight(view(), newLight("n", Offset.Zero))).map { it.getString("id") })
    }

    @Test
    fun movingLightingAndDeletingTouchOnlyThatLight() {
        val moved = lights(editLight(view(), "b") { putPlace(Offset(50f, 60f)) })
        assertEquals(50, moved[1].getInt("x"))
        assertEquals(60, moved[1].getInt("y"))
        assertEquals("Vela", moved[1].getString("name"))
        assertEquals(1, moved[0].getInt("x"))
        assertEquals(listOf("b"), lights(deleteLight(view(), "a")).map { it.getString("id") })
    }

    @Test
    fun aBoundsChangeKeepsTheOtherSides() {
        val bounds = scene(editBounds(view()) { put("left", 20) }).getJSONObject("bounds")
        assertEquals(Bounds(false, 20f, 5f, 97f, 95f), parseBounds(bounds))
    }

    @Test
    fun typedNumbersFollowThePc() {
        assertEquals(64, gridSize("63.6"))
        assertEquals(48, gridSize(""))
        assertEquals(48, gridSize("0"))
        assertEquals(12.5, percentTyped("12,5"), 0.0)
        assertEquals(0.0, percentTyped("abc"), 0.0)
    }

    @Test
    fun hidingAnAssetKeepsTheRest() {
        val command = editAsset(view(), "z") { put("hidden", true) }
        assertEquals("save_asset", command.getString("type"))
        val asset = command.getJSONObject("asset")
        assertEquals("z", asset.getString("id"))
        assertEquals(true, asset.getBoolean("hidden"))
        assertEquals(2, asset.getInt("layer"))
        assertThrows(CoreException::class.java) { editAsset(view(), "x") {} }
    }
}
