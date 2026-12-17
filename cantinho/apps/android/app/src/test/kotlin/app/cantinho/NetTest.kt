package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class NetTest {
    private fun home(net: String, campaigns: String = "[]") =
        parseHome(JSONObject("""{"name":"Ana","campaigns":$campaigns,"net":$net,"snapshot":null}"""))

    private val mine = Campaign("c1", "Mesa", gm = true)
    private val theirs = Campaign("c2", "Outra")

    @Test
    fun readsTheMasterSide() {
        val net = home(
            """{"role":"master","campaign":"c1","code":"AB-CD","local_only":true,"connected":["p2"],
            "waiting":[{"id":"p1","name":"Bia","number":"12 34"}]}""",
        ).net
        assertEquals(Net.Master("c1", "AB-CD", true, listOf(Waiting("p1", "Bia", "12 34")), listOf("p2")), net)
    }

    @Test
    fun readsThePlayerSide() {
        val net = home("""{"role":"player","campaign":null,"status":{"state":"waiting"},"number":"12 34"}""").net
        assertEquals(Net.Player(null, "waiting", "12 34"), net)
        assertNull((net as Net.Player).online)
        assertEquals("c2", Net.Player("c2", "online", "1").online)
        assertNull(home("null").net)
    }

    @Test
    fun readsCampaignFlagsAndPending() {
        val home = parseHome(
            JSONObject(
                """{"name":"Ana","net":null,"snapshot":{"pending":[{},{}]},
                "campaigns":[{"campaign":"c9","name":null,"is_gm":false,"damaged":true,"has_code":true}]}""",
            ),
        )
        assertEquals(listOf(Campaign("c9", null, damaged = true, hasCode = true)), home.campaigns)
        assertEquals(2, home.pending)
    }

    @Test
    fun theConnectionBelongsToOneCampaign() {
        val master = Net.Master("c1", "x", false, emptyList())
        assertEquals(master, netOf(master, mine))
        assertNull(netOf(master, theirs))
        // quem acabou de entrar ainda não diz de qual é
        val joining = Net.Player(null, "connecting", "1")
        assertEquals(joining, netOf(joining, theirs))
        assertNull(netOf(joining, mine))
    }

    @Test
    fun saysWhatHappensToEachCampaign() {
        assertEquals("na rede", networkNote(Net.Master("c1", "x", false, emptyList()), "c1"))
        assertEquals("na rede", networkNote(Net.Player("c2", "online", "1"), "c2"))
        assertEquals("Sem conexão com o mestre; tentando de novo", networkNote(Net.Player("c2", "offline", "1"), "c2"))
        assertNull(networkNote(Net.Player("c2", "online", "1"), "c1"))
        val unnamed = Campaign("c2", null)
        assertEquals("Mesa ainda não recebida", title(unnamed, null))
        assertEquals("Mesa de que você foi removido", title(unnamed, Net.Player("c2", "rejected", "1")))
        assertEquals("Arquivo ilegível", title(unnamed.copy(damaged = true), null))
        assertEquals("Mesa", title(mine, null))
    }

    @Test
    fun readsATableOverTheInternet() {
        val net = home("""{"role":"player","campaign":"c2","online":true,"status":{"state":"offline"},"number":"1"}""").net
        assertEquals(Net.Player("c2", "offline", "1", internet = true), net)
        assertEquals("O mestre não está online", networkNote(net, "c2"))
        assertEquals("pela internet", networkNote(Net.Player("c2", "online", "1", internet = true), "c2"))
        val list = parseHome(JSONObject("""{"campaigns":[{"campaign":"c2","online":true}],"net":null}""")).campaigns
        assertEquals("Mesa pela internet", title(list.single(), null))
    }

    @Test
    fun saysWhenTheTableIsOpenElsewhere() {
        assertEquals("Aberta em outro aparelho", statusText("elsewhere", internet = true))
    }

    @Test
    fun tellsAnInviteFromALocalCode() {
        assertEquals(CodeKind.INTERNET, kindOfCode(" abcd-1234-efgh "))
        assertEquals(CodeKind.LAN, kindOfCode("ABCDE-FGH12-34567-89ABC-DEFGH0"))
        assertNull(kindOfCode("oi"))
    }

    @Test
    fun takesTheCodeOnlyFromAnInviteLink() {
        assertEquals("ABCD1234EFGH", inviteFromLink("app.cantinho://entrar#abcd1234efgh"))
        listOf("app.cantinho://auth#ABCD1234EFGH", "app.cantinho://entrar#ABCD1234EFG", "app.cantinho://entrar#ABCD1234EFGH&x=1", "https://exemplo/#ABCD1234EFGH")
            .forEach { assertNull(it, inviteFromLink(it)) }
    }
}
