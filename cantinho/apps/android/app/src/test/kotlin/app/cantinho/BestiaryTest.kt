package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class BestiaryTest {
    private fun snapshot(secrets: String = SECRETS) = JSONObject(
        """{"view":{"campaign":"c1","name":"Mesa","gm":"mestre","you":"mestre","scene":"away",
        "members":{},"characters":{},"tokens":{},"assets":{}},"secrets":$secrets}""",
    )

    private fun board(secrets: String) = parseBoard(JSONObject().put("snapshot", snapshot(secrets)))!!

    private fun same(expected: String, actual: JSONObject) = assertEquals(JSONObject(expected).toString(), actual.toString())

    private fun saved(command: JSONObject): JSONObject {
        assertEquals("save_creature", command.getString("type"))
        return command.getJSONObject("creature")
    }

    @Test
    fun onlyWhoReceivesSecretsHasABestiary() {
        assertNull(board("null").creatures)
        val orc = board(SECRETS).creatures!!.single()
        assertEquals(Creature("o", "Orc", "#30a060", true, MonsterSheet(2, 7, 9, emptyMap())), orc)
    }

    @Test
    fun aNewCreatureOnlyNeedsIdAndName() {
        same("""{"id":"n","name":"Nova criatura"}""", saved(newCreature("n")))
    }

    @Test
    fun editingKeepsTheRestOfTheCreature() {
        val renamed = saved(editCreature(snapshot(), "o") { put("name", "Orc chefe") })
        assertEquals("Orc chefe", renamed.getString("name"))
        assertEquals("#30a060", renamed.getString("color"))
        val hurt = saved(editCreatureSheet(snapshot(), "o") { put("hp", 1) }).getJSONObject("sheet")
        assertEquals(1, hurt.getInt("hp"))
        assertEquals(9, hurt.getInt("maxHp"))
        assertThrows(CoreException::class.java) { editCreature(snapshot(), "sumiu") {} }
    }

    @Test
    fun deleting() {
        same("""{"type":"delete_creature","id":"o"}""", deleteCreature("o"))
    }

    @Test
    fun thePinCopiesTheCreatureAsSavedNow() {
        val command = placeCreature(snapshot(), "t", "o")
        assertEquals("save_token", command.getString("type"))
        val token = command.getJSONObject("token")
        assertEquals("t", token.getString("id"))
        assertEquals("#30a060", token.getString("color"))
        assertEquals(50, token.getInt("x"))
        val monster = token.getJSONObject("kind").getJSONObject("monster")
        assertEquals("Orc", monster.getString("name"))
        assertEquals("abc", monster.getJSONObject("image").getString("hash"))
        assertEquals(7, monster.getJSONObject("sheet").getInt("hp"))
        assertThrows(CoreException::class.java) { placeCreature(snapshot(), "t", "sumiu") }
    }

    @Test
    fun searchLooksAtNameDetailAndTermsInPortugueseOrder() {
        val items = listOf(
            RosterItem("1", "Zumbi", "Nível 1"),
            RosterItem("2", "Águia", "Nível 3"),
            RosterItem("3", "Bruxa", "Nível 3", listOf("Pântano")),
        )
        fun found(query: String) = items.matching(query).map { it.name }
        assertEquals(listOf("Águia", "Bruxa", "Zumbi"), found(""))
        assertEquals(listOf("Águia"), found("  ÁGU "))
        assertEquals(listOf("Águia", "Bruxa"), found("nível 3"))
        assertEquals(listOf("Bruxa"), found("pânt"))
    }

    private companion object {
        const val SECRETS = """{"npcs":{},"creatures":{"o":{"id":"o","name":"Orc","initials":"O","color":"#30a060",
            "image":{"hash":"abc","width":4,"height":4},"sheet":{"level":2,"hp":7,"maxHp":9}}}}"""
    }
}
