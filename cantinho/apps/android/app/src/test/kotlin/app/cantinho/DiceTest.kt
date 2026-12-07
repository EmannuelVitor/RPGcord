package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test

class DiceTest {
    private fun roll(id: String, player: String, saved: String) =
        """{"id":"$id","player":"$player","player_name":"$saved","created_at":1000,
        "spec":{"sides":6,"quantity":2,"modifier":-1,"mode":"highest"},"outcome":{"results":[2,5],"value":5,"total":4}}"""

    private fun dice(pending: String = "") = parseBoard(
        JSONObject(
            """{"snapshot":{"view":{"campaign":"c1","name":"Mesa","gm":"mestre","you":"eu","scene":"away",
            "tokens":{},"assets":{},
            "members":{"mestre":{"name":"Lia","character":null},"eu":{"name":"Ana","character":"h"}},
            "characters":{"h":{"name":"Bia","fields":{"pv":{"current":3,"max":10}}}},
            "template":{"fields":[{"id":"pv","type":"status","label":"Vida"},{"id":"for","type":"number","label":"Força"},
            {"id":"pm","type":"status","label":"Mana"}]},
            "rolls":[${roll("a", "mestre", "Lia")},${roll("b", "eu", "Ana")}]},"pending":[$pending]}}""",
        ),
    )!!.dice

    @Test
    fun readsTheHistoryFromTheNewestOn() {
        val rolls = dice().rolls
        assertEquals(listOf("b", "a"), rolls.map { it.id })
        assertEquals(Roll("b", "Bia (Ana)", Spec(6, 2, -1, "highest"), listOf(2, 5), 4, 1000), rolls[0])
        // sem personagem, só o nome que a rolagem guardou
        assertEquals("Lia", rolls[1].who)
    }

    @Test
    fun readsTheStatusBarsOfMyCharacter() {
        val dice = dice()
        assertEquals("Bia", dice.character)
        assertEquals(listOf(Status("Vida", 3, 10), Status("Mana", 0, 0)), dice.status)
    }

    @Test
    fun countsOnlyTheRollsThatWaitForTheMaster() {
        val roll = """{"command":{"type":"roll"}}"""
        assertEquals(2, dice("""$roll,{"command":{"type":"publish_note"}},$roll""").waiting)
    }

    @Test
    fun writesTheFormulaAsThePcDoes() {
        assertEquals("1d20", Spec(20, 1, 0, "sum").formula)
        assertEquals("2d6 +3", Spec(6, 2, 3, "sum").formula)
        assertEquals("2d6 -1", Spec(6, 2, -1, "sum").formula)
    }

    @Test
    fun buildsTheCommands() {
        val roll = rollCommand(Spec(8, 3, 2, "lowest"))
        assertEquals("roll", roll.getString("type"))
        val spec = roll.getJSONObject("spec")
        assertEquals(listOf<Any>(8, 3, 2, "lowest"), listOf("sides", "quantity", "modifier", "mode").map(spec::get))
        val delete = deleteRoll("a")
        assertEquals("delete_roll" to "a", delete.getString("type") to delete.getString("id"))
    }

    @Test
    fun takesTheFacesFromTheCatalog() {
        assertEquals(listOf(4, 20), parseFaces(JSONObject("""{"dice":[4,20],"presets":[]}""")))
    }
}
