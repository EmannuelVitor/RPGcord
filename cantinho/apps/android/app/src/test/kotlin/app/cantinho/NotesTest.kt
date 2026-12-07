package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test

class NotesTest {
    private fun notes(you: String, pending: String = "") = parseBoard(
        JSONObject(
            """{"snapshot":{"view":{"campaign":"c1","name":"Mesa","gm":"mestre","you":"$you","scene":"away",
            "characters":{},"tokens":{},"assets":{},
            "members":{"mestre":{"name":"Lia"},"eu":{"name":"Ana"},"outro":{"name":"Caio"}},
            "notes":{"outro":"vi um lobo","saiu":"adeus"}},
            "note":{"content":"pista","with_gm":true,"with":["outro"]},"pending":[$pending]}}""",
        ),
    )!!.notes

    @Test
    fun readsMyNoteAndWhatWasSharedWithMe() {
        val notes = notes("eu")
        assertEquals("pista", notes.content)
        assertEquals(true, notes.withGm)
        // nem eu nem o mestre entram na lista de com quem compartilhar
        assertEquals(listOf(Sharer("outro", "Caio", true)), notes.players)
        assertEquals(listOf("Caio" to "vi um lobo", "Alguém que saiu" to "adeus"), notes.shared)
        assertEquals(false, notes.waiting)
    }

    @Test
    fun saysWhenTheSharingWaitsForTheMaster() {
        assertEquals(true, notes("eu", """{"command":{"type":"publish_note"}}""").waiting)
    }

    @Test
    fun changesOnlyTheAskedPartOfTheNote() {
        val note = JSONObject("""{"content":"a","with_gm":false,"with":["x"]}""")
        assertEquals("""["x","y"]""", note.share("y", true).getJSONArray("with").toString())
        assertEquals("[]", note.share("x", false).share("y", false).getJSONArray("with").toString())
        assertEquals("a", note.getString("content"))
    }
}
