package app.cantinho

import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class UploadTest {
    @Test
    fun shrinksOnlyWhatPassesTheSide() {
        assertEquals(4096 to 2048, fitted(8000, 4000, 4096))
        assertEquals(1536 to 3072, fitted(3000, 6000, 3072))
        assertEquals(800 to 600, fitted(800, 600, 4096))
        assertEquals(4096 to 1, fitted(100_000, 2, 4096))
    }

    @Test
    fun triesUntilTheCoreAccepts() {
        val tried = mutableListOf<Int>()
        val kept = firstThatFits(listOf(1, 2, 3)) {
            tried += it
            if (it < 2) throw CoreException("full")
            "ok$it"
        }
        assertEquals("ok2", kept)
        assertEquals(listOf(1, 2), tried)
    }

    @Test
    fun reportsWhatNeverFitsAndOtherErrors() {
        fun code(error: String) =
            assertThrows(CoreException::class.java) { firstThatFits(listOf(1, 2)) { throw CoreException(error) } }.code
        assertEquals("image_full", code("full"))
        assertEquals("invalid", code("invalid"))
    }
}
