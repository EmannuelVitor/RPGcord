package app.cantinho

import org.json.JSONArray
import org.json.JSONObject

// A visão de uma campanha, como o núcleo a entrega para quem vê: o que não veio, não se desenha.

data class ImageRef(val hash: String, val width: Int, val height: Int)

data class Area(val x: Float, val y: Float, val radius: Float)

data class Scene(
    val name: String,
    val image: ImageRef?,
    val grid: Boolean,
    val gridSize: Int,
    val fit: String,
    val fog: Boolean,
    val sharedVision: Boolean,
    val visionRadius: Float,
    val revealed: List<Area>,
    /** Jogadores fora desta cena. */
    val excluded: Set<String> = emptySet(),
    val lights: List<Light>,
    val bounds: Bounds = Bounds(false, 0f, 0f, 100f, 100f),
)

data class Token(
    val x: Float,
    val y: Float,
    val color: String,
    val hidden: Boolean,
    val name: String,
    val hero: Boolean,
    val image: String?,
    val vision: Float?,
    val mine: Boolean = false,
    val id: String = "",
    /** Fixado no lugar: só o mestre move. */
    val locked: Boolean = false,
    /** Quem joga o herói, para o cartão. */
    val players: String = "",
    /** A ficha da criatura e o que os jogadores veem dela. */
    val sheet: MonsterSheet? = null,
    val revealed: Set<String> = emptySet(),
)

data class Asset(
    val id: String,
    val locked: Boolean,
    val x: Float,
    val y: Float,
    val width: Float,
    val rotation: Float,
    val name: String,
    val image: ImageRef?,
    val hidden: Boolean,
    val underFog: Boolean,
)

data class Member(val id: String, val name: String, val gm: Boolean, val you: Boolean)

data class Board(
    val campaign: String,
    val name: String,
    val gm: Boolean,
    /** `null`: estou fora da cena atual. */
    val scene: Scene?,
    val tokens: List<Token>,
    val assets: List<Asset>,
    val notes: Notes = Notes(),
    val members: List<Member> = emptyList(),
    val dice: Dice = Dice(),
    val sheets: Sheets = Sheets(),
    val initiative: Initiative = Initiative(),
    /** O bestiário: nulo para quem o núcleo não manda os segredos. */
    val creatures: List<Creature>? = null,
    val journal: String = "",
    /** Como o bestiário: só de quem recebe os segredos. */
    val npcs: List<Npc>? = null,
    val description: String = "",
) {
    /** Como na tela do PC; quem decide de verdade é o núcleo. */
    fun movable(token: Token) = gm || (token.mine && !token.locked)

    /** Os heróis cuja visão abre a névoa para mim, como em Overlays.tsx. */
    val eyes get() = tokens.filter { it.hero && (gm || scene?.sharedVision == true || it.mine) }

    val images: Set<String>
        get() = (listOfNotNull(scene?.image?.hash) + tokens.mapNotNull { it.image } + assets.mapNotNull { it.image?.hash }).toSet()
}

private fun JSONObject.float(key: String) = getDouble(key).toFloat()

private fun <T> JSONArray.map(read: (JSONObject) -> T) = List(length()) { read(getJSONObject(it)) }

private fun <T> JSONObject.values(read: (String, JSONObject) -> T) = keys().asSequence().sorted().map { read(it, getJSONObject(it)) }.toList()

private fun image(json: JSONObject?) = json?.let { ImageRef(it.getString("hash"), it.getInt("width"), it.getInt("height")) }

private fun scene(json: JSONObject) = Scene(
    name = json.getString("name"),
    image = image(json.optJSONObject("image")),
    grid = json.getBoolean("grid"),
    gridSize = json.getInt("grid_size"),
    fit = json.getString("fit"),
    fog = json.getBoolean("fog"),
    sharedVision = json.getString("vision") == "shared",
    visionRadius = json.float("vision_radius"),
    revealed = json.getJSONArray("revealed").map { Area(it.float("x"), it.float("y"), it.float("radius")) },
    excluded = json.optJSONArray("excluded")?.let { list -> List(list.length()) { list.getString(it) } }.orEmpty().toSet(),
    lights = json.getJSONArray("lights").map(::parseLight),
    bounds = parseBounds(json.getJSONObject("bounds")),
)

private fun token(id: String, json: JSONObject, view: JSONObject): Token {
    val you = view.getString("you")
    val characters = view.getJSONObject("characters")
    val members = view.getJSONObject("members")
    val kind = json.getJSONObject("kind")
    val monster = kind.optJSONObject("monster")
    val character = kind.optJSONObject("hero")?.let { characters.optJSONObject(it.getString("character")) }
    val controllers = character?.getJSONArray("controllers")
    return Token(
        x = json.float("x"),
        y = json.float("y"),
        color = json.getString("color"),
        hidden = json.getBoolean("hidden"),
        name = monster?.getString("name") ?: character?.getString("name")?.ifEmpty { null } ?: "Herói",
        hero = monster == null,
        image = image(monster?.optJSONObject("image"))?.hash,
        vision = if (json.isNull("vision")) null else json.float("vision"),
        mine = character != null &&
            (character.getString("owner") == you || (0 until controllers!!.length()).any { controllers.getString(it) == you }),
        id = id,
        locked = !json.isNull("locked_by"),
        players = (0 until (controllers?.length() ?: 0))
            .mapNotNull { members.optJSONObject(controllers!!.getString(it))?.text("name") }
            .joinToString(" / "),
        sheet = monster?.optJSONObject("sheet")?.let(::parseMonsterSheet),
        revealed = monster?.optJSONArray("revealed")?.let { list -> List(list.length()) { list.getString(it) } }.orEmpty().toSet(),
    )
}

private fun asset(id: String, json: JSONObject) = Asset(
    id = id,
    locked = json.getBoolean("locked"),
    x = json.float("x"),
    y = json.float("y"),
    width = json.float("width"),
    rotation = json.float("rotation"),
    name = json.getString("name"),
    image = image(json.optJSONObject("image")),
    hidden = json.getBoolean("hidden"),
    underFog = json.getBoolean("fog_affected"),
)

fun renameCampaign(name: String, description: String): JSONObject = command("rename_campaign").put("name", name).put("description", description)

/** `null` enquanto este aparelho não tem a visão da campanha. */
fun parseBoard(state: Any): Board? {
    val snapshot = (state as JSONObject).optJSONObject("snapshot") ?: return null
    val view = snapshot.optJSONObject("view") ?: return null
    val you = view.getString("you")
    val assets = view.getJSONObject("assets")
    val gm = view.getString("gm") == you
    val tokens = view.getJSONObject("tokens").values { id, json -> token(id, json, view) }
    return Board(
        campaign = view.getString("campaign"),
        name = view.getString("name"),
        description = view.optString("description"),
        gm = gm,
        // fora da cena vem o texto "away"
        scene = view.optJSONObject("scene")?.let { scene(it.getJSONObject("here")) },
        tokens = tokens,
        assets = assets.keys().asSequence().sortedBy { assets.getJSONObject(it).getInt("layer") }
            .map { asset(it, assets.getJSONObject(it)) }.toList(),
        notes = parseNotes(snapshot, view),
        dice = parseDice(snapshot, view),
        sheets = parseSheets(snapshot, view),
        initiative = parseInitiative(view, gm, tokens),
        creatures = parseCreatures(snapshot),
        journal = view.optString("journal"),
        npcs = parseNpcs(snapshot),
        members = view.getJSONObject("members").values { id, json ->
            Member(id, json.getString("name"), gm = id == view.getString("gm"), you = id == you)
        },
    )
}
