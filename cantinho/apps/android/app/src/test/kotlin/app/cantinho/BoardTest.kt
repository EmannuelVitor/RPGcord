package app.cantinho

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class BoardTest {
    private fun state(scene: String, you: String = "eu") = JSONObject(
        """{"snapshot":{"view":{"campaign":"c1","name":"Mesa","gm":"mestre","you":"$you","scene":$scene,
        "members":{"eu":{"name":"Ana"},"mestre":{"name":"Lia"}},
        "characters":{"p1":{"owner":"mestre","controllers":["eu"],"name":"Bia"}},
        "tokens":{
          "a":{"x":10,"y":20,"color":"#112233","hidden":false,"locked_by":null,"vision":null,"kind":{"hero":{"character":"p1"}}},
          "b":{"x":30,"y":40,"color":"#445566","hidden":true,"locked_by":null,"vision":9,"kind":{"monster":{"name":"Lobo","image":{"hash":"h2","width":8,"height":8}}}}},
        "assets":{
          "z":{"name":"Baú","image":null,"x":1,"y":2,"width":10,"rotation":45,"layer":2,"hidden":false,"fog_affected":false,"locked":true},
          "y":{"name":"Mesa","image":{"hash":"h3","width":4,"height":2},"x":3,"y":4,"width":5,"rotation":0,"layer":1,"hidden":true,"fog_affected":true,"locked":false}}}}}""",
    )

    private val here = """{"here":{"name":"Caverna","image":{"hash":"h1","width":800,"height":600},"grid":true,"grid_size":48,
        "fit":"contain","fog":true,"vision":"individual","vision_radius":14,
        "bounds":{"enabled":true,"left":3,"top":5,"right":97,"bottom":95},
        "revealed":[{"x":1,"y":2,"radius":3}],
        "lights":[{"id":"l1","name":"Fogueira","x":5,"y":6,"bright":8,"dim":16,"intensity":0.5,"color":"#ffd27a","enabled":true},
                  {"id":"l2","name":"Vela","x":0,"y":0,"bright":1,"dim":3,"intensity":1,"color":"#ffffff","enabled":false}]}}"""

    @Test
    fun readsSceneTokensAndAssets() {
        val board = parseBoard(state(here))!!
        assertEquals("c1", board.campaign)
        val scene = board.scene!!
        assertEquals(ImageRef("h1", 800, 600), scene.image)
        assertEquals(listOf(Area(1f, 2f, 3f)), scene.revealed)
        // a apagada vem, para o mestre editá-la; quem desenha usa só as acesas
        assertEquals(Light("l1", "Fogueira", 5f, 6f, 8f, 16f, 0.5f, "#ffd27a", true), scene.lights[0])
        assertEquals(listOf("l1"), scene.lights.lit().map { it.id })
        assertEquals(Bounds(true, 3f, 5f, 97f, 95f), scene.bounds)
        assertEquals(
            listOf(
                Token(10f, 20f, "#112233", false, "Bia", hero = true, image = null, vision = null, mine = true, id = "a", players = "Ana"),
                Token(30f, 40f, "#445566", true, "Lobo", hero = false, image = "h2", vision = 9f, id = "b"),
            ),
            board.tokens,
        )
        // por camada
        assertEquals(listOf("Mesa", "Baú"), board.assets.map { it.name })
        assertEquals(listOf("y" to false, "z" to true), board.assets.map { it.id to it.locked })
        assertEquals(setOf("h1", "h2", "h3"), board.images)
    }

    @Test
    fun eyesFollowTheDesktopRule() {
        fun eyes(you: String, vision: String = "individual") =
            parseBoard(state(here.replace("individual", vision), you))!!.eyes.map { it.name }
        assertEquals(listOf("Bia"), eyes("mestre"))
        assertEquals(listOf("Bia"), eyes("eu"))
        assertEquals(emptyList<String>(), eyes("outro"))
        assertEquals(listOf("Bia"), eyes("outro", "shared"))
    }

    @Test
    fun readsWhoIsAtTheTable() {
        assertEquals(
            listOf(Member("eu", "Ana", gm = false, you = true), Member("mestre", "Lia", gm = true, you = false)),
            parseBoard(state(here))!!.members,
        )
    }

    @Test
    fun theCampaignHasADescriptionAndCanBeRenamed() {
        val described = state(here).apply { getJSONObject("snapshot").getJSONObject("view").put("description", "No alto da serra") }
        assertEquals("No alto da serra", parseBoard(described)!!.description)
        assertEquals(
            JSONObject("""{"type":"rename_campaign","name":"Torre","description":""}""").toString(),
            renameCampaign("Torre", "").toString(),
        )
    }

    @Test
    fun awayHasNoScene() {
        assertNull(parseBoard(state("\"away\""))!!.scene)
    }

    @Test
    fun campaignWithoutViewHasNoBoard() {
        assertNull(parseBoard(JSONObject("""{"snapshot":null}""")))
        assertNull(parseBoard(JSONObject("""{"snapshot":{"view":null}}""")))
    }
}
