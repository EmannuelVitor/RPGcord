package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test

class AccountTest {
    private fun read(json: String) = parseAccount(JSONObject(json))
    private val open = AccountState.SignedIn("Ana", Grant(allowed = true))

    @Test
    fun states() {
        assertEquals(AccountState.Unavailable, read("""{"state":"unavailable"}"""))
        assertEquals(AccountState.SignedOut, read("""{"state":"signed_out"}"""))
        assertEquals(AccountState.Waiting, read("""{"state":"waiting"}"""))
        assertEquals(
            AccountState.SignedIn("Ana", Grant(allowed = true, canInvite = true)),
            read("""{"state":"signed_in","profile":{"id":"u1","name":"Ana","avatar_url":null},"access":{"allowed":true,"can_invite":true,"admin":false}}"""),
        )
    }

    @Test
    fun theAppOpensOnlyWithAccess() {
        assertEquals(Step.CHOOSE, entryStep(AccountState.SignedOut, "Ana"))
        assertEquals(Step.CHOOSE, entryStep(AccountState.Waiting, "Ana"))
        assertEquals(Step.INVITE, entryStep(AccountState.SignedIn("Ana"), "Ana"))
        assertEquals(Step.NAME, entryStep(open, null))
        assertEquals(Step.DONE, entryStep(open, "Ana"))
        // sem servidor compilado não há convite a conferir
        assertEquals(Step.DONE, entryStep(AccountState.Unavailable, "Ana"))
    }
}
