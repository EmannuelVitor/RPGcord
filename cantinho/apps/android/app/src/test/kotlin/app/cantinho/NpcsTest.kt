package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class NpcsTest {
    private fun snapshot(secrets: String = SECRETS) = JSONObject(
        """{"view":{"campaign":"c1","name":"Mesa","gm":"mestre","you":"mestre","scene":"away","journal":"Sessão 1",
        "members":{},"characters":{},"tokens":{},"assets":{}},"secrets":$secrets}""",
    )

    private fun board(secrets: String) = parseBoard(JSONObject().put("snapshot", snapshot(secrets)))!!

    private fun same(expected: String, actual: JSONObject) = assertEquals(JSONObject(expected).toString(), actual.toString())

    private fun saved(command: JSONObject): JSONObject {
        assertEquals("save_npc", command.getString("type"))
        return command.getJSONObject("npc")
    }

    @Test
    fun everyoneReadsTheJournalButOnlySecretsBringNpcs() {
        assertEquals("Sessão 1", board("null").journal)
        assertNull(board("null").npcs)
        val npc = board(SECRETS).npcs!!.single()
        assertEquals("Rosa", npc.name)
        assertEquals("Ferreira", npc.text("role"))
        assertEquals(listOf("vila", "aliada"), npc.tags)
        assertEquals("Ferreira · Vila", npc.item.detail)
        assertEquals(listOf("vila", "aliada"), npc.item.terms)
    }

    @Test
    fun theJournalCommand() {
        same("""{"type":"set_journal","content":"Dia 2"}""", setJournal("Dia 2"))
    }

    @Test
    fun aNewNpcOnlyNeedsIdAndName() {
        same("""{"id":"n","name":"Novo NPC"}""", saved(newNpc("n")))
    }

    @Test
    fun editingKeepsTheRestOfTheNpc() {
        val moved = saved(editNpc(snapshot(), "r") { put("location", "Porto") })
        assertEquals("Porto", moved.getString("location"))
        assertEquals("Ferreira", moved.getString("role"))
        assertThrows(CoreException::class.java) { editNpc(snapshot(), "sumiu") {} }
    }

    @Test
    fun tagsAreSplitAtCommasAndTheCoreCleansThem() {
        val tags = saved(editNpc(snapshot(), "r") { putTags("porto, rival") }).getJSONArray("tags")
        assertEquals("""["porto"," rival"]""", tags.toString())
    }

    @Test
    fun deleting() {
        same("""{"type":"delete_npc","id":"r"}""", deleteNpc("r"))
    }

    private companion object {
        const val SECRETS = """{"creatures":{},"npcs":{"r":{"id":"r","name":"Rosa","role":"Ferreira","location":"Vila",
            "description":"","appearance":"","personality":"","goals":"","notes":"deve ouro","tags":["vila","aliada"]}}}"""
    }
}
