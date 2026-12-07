package app.cantinho

import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.async
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ChangesTest {
    @Test
    fun noticeReachesCollector() = runBlocking {
        val changes = Changes()
        val got = async(start = CoroutineStart.UNDISPATCHED) { changes.flow.first() }
        changes.changed()
        assertEquals(Unit, withTimeoutOrNull(1000) { got.await() })
    }

    @Test
    fun noticeWithoutCollectorIsDropped() = runBlocking {
        val changes = Changes()
        changes.changed()
        assertNull(withTimeoutOrNull(100) { changes.flow.first() })
    }
}
