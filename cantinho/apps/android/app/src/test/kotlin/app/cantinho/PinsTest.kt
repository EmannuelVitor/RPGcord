package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class PinsTest {
    private fun view(you: String = "mestre", tokens: String = TOKENS, characters: String = CHARACTERS) = JSONObject(
        """{"campaign":"c1","name":"Mesa","gm":"mestre","you":"$you","scene":"away",
        "members":{"eu":{"name":"Ana"},"bob":{"name":"Beto"},"mestre":{"name":"Lia"}},
        "characters":$characters,"tokens":$tokens,"assets":{}}""",
    )

    private fun board(you: String = "mestre", tokens: String = TOKENS) =
        parseBoard(JSONObject().put("snapshot", JSONObject().put("view", view(you, tokens))))!!

    private fun same(expected: String, actual: JSONObject) = assertEquals(JSONObject(expected).toString(), actual.toString())

    private fun saved(command: JSONObject): JSONObject {
        assertEquals("save_token", command.getString("type"))
        return command.getJSONObject("token")
    }

    @Test
    fun readsWhatTheCardShows() {
        val (hero, wolf) = board().tokens
        assertEquals("Ana / Beto", hero.players)
        assertNull(hero.sheet)
        assertEquals(setOf("health"), wolf.revealed)
        assertEquals(MonsterSheet(3, 8, 12, mapOf("attributes" to listOf(Detail("f", "Força", "14")))), wolf.sheet)
    }

    @Test
    fun buttonsFollowTheDesktop() {
        val (hero, wolf) = board("eu").tokens
        assertTrue(board("eu").handles(hero))
        assertFalse(board("eu").handles(wolf))
        assertTrue(board().handles(wolf))
        assertFalse(board("eu").missingPin)
        assertTrue(board("eu", "{}").missingPin)
        assertFalse(board("mestre", "{}").missingPin)
    }

    @Test
    fun newMonsterPinStartsInTheMiddle() {
        same(
            """{"id":"n","x":50,"y":50,"color":"#b75252","hidden":false,"locked_by":null,"vision":null,
            "kind":{"monster":{"name":"Orc","image":null}}}""",
            saved(monsterPin("n", "Orc", "#b75252", null)),
        )
    }

    @Test
    fun placingMyPinCreatesTheSheetOnlyIfMissing() {
        val existing = placeMine(view("eu"), "novo", "t")
        assertEquals(1, existing.size)
        assertEquals("p1", saved(existing[0]).getJSONObject("kind").getJSONObject("hero").getString("character"))

        val (create, place) = placeMine(view("eu", characters = "{}"), "novo", "t")
        same(createCharacter("novo", "Ana").toString(), create)
        assertEquals("novo", saved(place).getJSONObject("kind").getJSONObject("hero").getString("character"))
    }

    @Test
    fun hidingKeepsTheRestOfThePin() {
        val token = saved(editToken(view(), "b") { put("hidden", true) })
        assertTrue(token.getBoolean("hidden"))
        assertEquals("Lobo", token.getJSONObject("kind").getJSONObject("monster").getString("name"))
        assertThrows(CoreException::class.java) { editToken(view(), "sumiu") {} }
    }

    @Test
    fun revealTogglesOneKey() {
        fun revealed(key: String) = saved(toggleReveal(view(), "b", key))
            .getJSONObject("kind").getJSONObject("monster").getJSONArray("revealed").toString()
        assertEquals("""["health","attribute:f"]""", revealed("attribute:f"))
        assertEquals("[]", revealed("health"))
    }

    @Test
    fun sheetChangesPreserveEverythingElse() {
        fun sheet(change: JSONObject.() -> Unit) =
            saved(editPinSheet(view(), "b", change)).getJSONObject("kind").getJSONObject("monster").getJSONObject("sheet")
        val hurt = sheet { put("hp", 2) }
        assertEquals(2, hurt.getInt("hp"))
        assertEquals(12, hurt.getInt("maxHp"))
        assertEquals(1, hurt.getJSONArray("attributes").length())

        assertEquals("15", sheet { setDetail("attributes", "f", "value", "15") }.getJSONArray("attributes").getJSONObject(0).getString("value"))
        assertEquals(0, sheet { removeDetail("attributes", "f") }.getJSONArray("attributes").length())
        // lista que não veio é criada
        same(
            """{"id":"w","label":"Nova fraqueza","value":""}""",
            sheet { addDetail(DETAIL_LISTS[1], "w") }.getJSONArray("weaknesses").getJSONObject(0),
        )
    }

    private companion object {
        const val CHARACTERS = """{"p1":{"owner":"eu","controllers":["eu","bob"],"name":"Bia"}}"""
        const val TOKENS = """{
          "a":{"x":10,"y":20,"color":"#112233","hidden":false,"locked_by":null,"vision":null,"kind":{"hero":{"character":"p1"}}},
          "b":{"x":30,"y":40,"color":"#445566","hidden":false,"locked_by":null,"vision":null,"kind":{"monster":{"name":"Lobo","image":null,
            "revealed":["health"],"sheet":{"level":3,"hp":8,"maxHp":12,"attributes":[{"id":"f","label":"Força","value":"14"}]}}}}}"""
    }
}
