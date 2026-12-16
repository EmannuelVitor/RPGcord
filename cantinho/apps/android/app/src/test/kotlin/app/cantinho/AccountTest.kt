package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test

class AccountTest {
    private fun read(json: String) = parseAccount(JSONObject(json))

    @Test
    fun states() {
        assertEquals(AccountState.Unavailable, read("""{"state":"unavailable"}"""))
        assertEquals(AccountState.SignedOut, read("""{"state":"signed_out"}"""))
        assertEquals(AccountState.Waiting, read("""{"state":"waiting"}"""))
        assertEquals(AccountState.SignedIn("Ana"), read("""{"state":"signed_in","profile":{"id":"u1","name":"Ana","avatar_url":null}}"""))
    }
}
