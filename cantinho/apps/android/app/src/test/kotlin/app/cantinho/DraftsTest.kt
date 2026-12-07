package app.cantinho

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class DraftsTest {
    private val drafts = Drafts()
    private val written = mutableListOf<String>()
    private val answers = mutableListOf<(Boolean) -> Unit>()
    private val write: Write = { text, done ->
        written += text
        answers += done
    }

    @Test
    fun writesOnceAndForgetsTheDraftWhenSaved() {
        drafts.commit("a", write)
        drafts.type("a", "Bia")
        drafts.commit("a", write)
        // sair do campo e da tela não grava duas vezes
        drafts.commit("a", write)
        assertEquals(listOf("Bia"), written)
        assertEquals("Bia", drafts.text("a"))
        answers[0](true)
        assertNull(drafts.text("a"))
    }

    @Test
    fun keepsTheDraftToTryAgainWhenTheWriteFails() {
        drafts.type("a", "Bia")
        drafts.commit("a", write)
        answers[0](false)
        assertEquals("Bia", drafts.text("a"))
        drafts.commit("a", write)
        assertEquals(listOf("Bia", "Bia"), written)
    }

    @Test
    fun aLateAnswerDoesNotEraseWhatWasTypedAfter() {
        drafts.type("a", "B")
        drafts.commit("a", write)
        drafts.type("a", "Bi")
        answers[0](true)
        assertEquals("Bi", drafts.text("a"))
    }
}
