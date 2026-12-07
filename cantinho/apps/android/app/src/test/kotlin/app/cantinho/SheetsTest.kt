package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class SheetsTest {
    private fun state(you: String = "eu", pending: String = "") = JSONObject(
        """{"snapshot":{"view":{"campaign":"c1","name":"Mesa","gm":"mestre","you":"$you","scene":"away",
        "tokens":{},"assets":{},
        "members":{"mestre":{"name":"Lia","character":null},"eu":{"name":"Ana","character":"b"}},
        "characters":{"b":{"name":"Bia","owner":"eu","controllers":["eu"],"fields":{"pv":{"current":3,"max":10},"xp":2}},
        "a":{"name":"","owner":"mestre","controllers":[],"fields":{}}},
        "template":{"name":"Básico","fields":[{"id":"pv","type":"status","label":"Vida","category":"attributes"},
        {"id":"xp","type":"counter","label":"XP","category":"skills","formula":"1+1","placeholder":"zero"}]}},
        "pending":[$pending]}}""",
    )

    private fun sheets(you: String = "eu", pending: String = "") = parseBoard(state(you, pending))!!.sheets

    private fun view() = state().getJSONObject("snapshot").getJSONObject("view")

    @Test
    fun readsTheTemplateTheCharactersAndTheMembers() {
        val sheets = sheets()
        assertEquals("Básico", sheets.template)
        assertEquals(Field("xp", "counter", "XP", "skills", "zero", "1+1"), sheets.fields[1])
        assertEquals(listOf("a", "b"), sheets.characters.map { it.id })
        assertEquals("Sem nome", sheets.characters[0].title)
        assertEquals(listOf(Player("eu", "Ana", "b"), Player("mestre", "Lia", null)), sheets.players)
    }

    @Test
    fun showsTheChosenSheetThenTheOneOnScreenThenMine() {
        val sheets = sheets()
        assertEquals("a", sheets.shown("a", "b")?.id)
        assertEquals("a", sheets.shown(null, "a")?.id)
        assertEquals("b", sheets.shown("sumiu", null)?.id)
        assertEquals("a", sheets("mestre").shown(null, null)?.id)
        assertNull(Sheets().shown(null, null))
    }

    @Test
    fun locksWhatThePcLocks() {
        val mine = sheets()
        val (other, own) = mine.characters
        assertTrue(mine.canEdit(own) && mine.canDelete(own))
        assertFalse(mine.canEdit(other) || mine.canDelete(other) || mine.canCreate)
        val gm = sheets("mestre")
        assertTrue(gm.canEdit(own) && gm.canDelete(own) && gm.canCreate)
    }

    @Test
    fun saysWhenChangesWaitForTheMaster() {
        assertFalse(sheets(pending = """{"command":{"type":"roll"}}""").waiting)
        assertTrue(sheets(pending = """{"command":{"type":"update_character"}}""").waiting)
        assertTrue(sheets(pending = """{"command":{"type":"create_character"}}""").waiting)
    }

    @Test
    fun changesOnlyOneFieldOverWhatIsStoredNow() {
        val step = fieldCommand(view(), "b", "xp") { number(it) + 1 }
        assertEquals("update_character", step.getString("type"))
        assertTrue(step.isNull("name"))
        assertEquals("""{"xp":3}""", step.getJSONObject("fields").toString().replace(".0", ""))
        val hurt = fieldCommand(view(), "b", "pv") { statusWith(it, "current", 1.0) }
        val status = hurt.getJSONObject("fields").getJSONObject("pv")
        assertEquals(1.0 to 10.0, status.getDouble("current") to status.getDouble("max"))
        assertEquals("not_found", assertThrows(CoreException::class.java) { fieldCommand(view(), "x", "xp") { 1 } }.code)
    }

    @Test
    fun buildsTheCommands() {
        val create = createCharacter("id", "Ana")
        assertTrue(create.isNull("owner"))
        assertEquals("create_character" to "Ana", create.getString("type") to create.getString("name"))
        assertEquals(0, create.getJSONObject("fields").length())
        assertEquals("Bo", renameCharacter("b", "Bo").getString("name"))
        assertEquals("delete_character", deleteCharacter("b").getString("type"))
        assertTrue(linkCharacter("eu", null).isNull("character"))
        assertEquals("b", linkCharacter("eu", "b").getString("character"))
        assertTrue(Regex("[0-9a-f]{32}").matches(newId()))
    }

    @Test
    fun readsAndShowsNumbers() {
        assertEquals("3", shownNumber(3.0))
        assertEquals("1000000000", shownNumber(1e9))
        assertEquals("2.5", shownNumber(2.5))
        assertEquals("0", shownNumber(null))
        assertEquals(2.5, typedNumber("2,5"))
        assertEquals(0.0, typedNumber(" "))
        assertNull(typedNumber("-"))
        assertNull(typedNumber("NaN"))
    }
}
