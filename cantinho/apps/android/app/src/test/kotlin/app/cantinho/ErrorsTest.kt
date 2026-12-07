package app.cantinho

import org.junit.Assert.assertEquals
import org.junit.Test

class ErrorsTest {
    @Test
    fun codesBecomePortuguese() {
        assertEquals("Só quem tem permissão pode fazer isso.", message("forbidden"))
        assertEquals("Algo deu errado.", message("novo"))
    }
}
