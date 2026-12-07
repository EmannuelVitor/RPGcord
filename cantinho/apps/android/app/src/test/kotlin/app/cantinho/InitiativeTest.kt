package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class InitiativeTest {
    private fun view(you: String = "mestre", running: Boolean = true, revealed: String = "") = JSONObject(
        """{"campaign":"c1","name":"Mesa","gm":"mestre","you":"$you","scene":"away","assets":{},"characters":{},"members":{},
        "tokens":{"lobo":{"x":1,"y":1,"color":"#b75252","hidden":false,"kind":{"monster":{"name":"Lobo",
        "sheet":{"level":3,"hp":8,"maxHp":12,"attributes":[{"id":"f","label":"Força","value":"14"}],"weaknesses":[],"abilities":[]},
        "revealed":[$revealed]}}},
        "rato":{"x":1,"y":1,"color":"#000000","hidden":false,"kind":{"monster":{"name":"Rato"}}}},
        "initiative":{"entries":[{"id":"1","token":"lobo","name":"Lobo","value":15},{"id":"2","token":null,"name":"Guarda","value":9}],
        "active":"1","round":2,"running":$running}}""",
    )

    private fun initiative(you: String = "mestre", running: Boolean = true, revealed: String = "") =
        parseBoard(JSONObject().put("snapshot", JSONObject().put("view", view(you, running, revealed))))!!.initiative

    private fun entries(command: JSONObject): List<String> {
        assertEquals("set_initiative", command.getString("type"))
        val entries = command.getJSONObject("initiative").getJSONArray("entries")
        return List(entries.length()) { entries.getJSONObject(it).run { "${getString("name")}=${getInt("value")}" } }
    }

    @Test
    fun readsTheOrderTheTurnAndTheFreePins() {
        val read = initiative()
        assertEquals(listOf(Entry("1", "Lobo", 15, "#b75252"), Entry("2", "Guarda", 9, null)), read.entries)
        assertEquals("1", read.current?.id)
        assertEquals("2", read.round)
        assertEquals("Turno de Lobo", read.status)
        assertEquals(listOf("rato"), read.free.map { it.id })
    }

    @Test
    fun hasNoTurnBeforeTheCombatStarts() {
        val read = initiative(running = false)
        assertNull(read.current)
        assertEquals("—", read.round)
        assertEquals("Combate ainda não iniciado", read.status)
    }

    @Test
    fun showsTheMasterTheWholeEnemyCard() {
        val card = initiative().enemies.single()
        assertEquals("Lobo" to 3L, card.name to card.level)
        assertEquals(8L to 12L, card.health)
        assertEquals(listOf("Atributos" to listOf("Força" to "14")), card.lists)
    }

    @Test
    fun showsThePlayerOnlyWhatWasRevealed() {
        assertTrue(initiative("eu").enemies.isEmpty())
        val health = initiative("eu", revealed = "\"health\"").enemies.single()
        assertNull(health.level)
        assertEquals(8L to 12L, health.health)
        val level = initiative("eu", revealed = "\"level\"").enemies.single()
        assertEquals(3L, level.level)
        assertNull(level.health)
    }

    @Test
    fun changesTheOrderStoredNow() {
        assertEquals(listOf("Lobo=15", "Guarda=20"), entries(setValue(view(), "2", 20)))
        assertEquals(listOf("Guarda=9"), entries(removeEntry(view(), "1")))
        assertEquals(listOf("Lobo=15", "Guarda=9", "Orc=10"), entries(addEntry(view(), "3", null, "Orc", 10)))
        val pin = addEntry(view(), "3", "rato", "Rato", 1).getJSONObject("initiative")
        assertEquals("rato", pin.getJSONArray("entries").getJSONObject(2).getString("token"))
        // o resto do combate vai junto, como está
        assertEquals("1" to 2, pin.getString("active") to pin.getInt("round"))
    }

    @Test
    fun buildsTheOtherCommands() {
        val cleared = clearInitiative().getJSONObject("initiative")
        assertEquals(0, cleared.getJSONArray("entries").length())
        assertTrue(cleared.isNull("active"))
        assertEquals(false, cleared.getBoolean("running"))
        assertEquals(false, advanceInitiative(false).getBoolean("forward"))
        assertEquals("roll_initiative", rollInitiative().getString("type"))
    }

    @Test
    fun readsTheTypedValueLikeThePc() {
        assertEquals(12, typedValue("12,9"))
        assertEquals(-3, typedValue("-3"))
        assertEquals(0, typedValue("abc"))
    }
}
