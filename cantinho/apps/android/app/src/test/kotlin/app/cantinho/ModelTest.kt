package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test

class ModelTest {
    @Test
    fun readsCampaignsAndName() {
        val state = unwrap("""{"ok":{"name":"Ana","campaigns":[{"campaign":"a1","name":"Mesa"}]}}""")
        assertEquals(Home("Ana", listOf(Campaign("a1", "Mesa"))), parseHome(state))
    }

    @Test
    fun missingNameIsNull() {
        val state = JSONObject("""{"name":null,"campaigns":[]}""")
        assertNull(parseHome(state).name)
    }

    @Test
    fun errorBecomesException() {
        val e = assertThrows(CoreException::class.java) { unwrap("""{"err":"invalid"}""") }
        assertEquals("invalid", e.code)
    }
}
