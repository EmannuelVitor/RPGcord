package app.cantinho

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Badge
import androidx.compose.material3.BadgedBox
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.VerticalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Paint
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import kotlin.math.roundToInt

// Mostra a visão, toca e arrasta pinos: o desenho segue apps/desktop/src/map (Board.tsx, Overlays.tsx, Tokens.tsx).

fun color(hex: String) = Color(android.graphics.Color.parseColor(hex))

private val CameraSaver = listSaver<Camera, Float>(
    save = { listOf(it.zoom, it.offset.x, it.offset.y) },
    restore = { Camera(it[0], Offset(it[1], it[2])) },
)

/** Guarda a imagem escolhida (`null` tira) e grava o comando montado com a referência dela. */
typealias SetImage = (from: Uri?, command: (snapshot: JSONObject, image: Any) -> JSONObject) -> Unit

/** O pino solto em `to` (% do mapa); `done` quando a gravação acaba, com ou sem sucesso. */
typealias MovePin = (id: String, to: Offset, done: () -> Unit) -> Unit

/** `reading` muda a cada leitura do núcleo: é quando se tenta de novo a imagem que faltava. */
@Composable
fun MapScreen(
    board: Board?,
    reading: Int,
    title: String,
    requests: Int,
    onBack: () -> Unit,
    onMove: MovePin,
    drafts: Drafts,
    editNote: EditNote,
    change: Change,
    execute: Execute,
    setImage: SetImage,
    onNewPin: (name: String, color: String, image: Uri?) -> Unit,
    onPlaceMine: (done: () -> Unit) -> Unit,
    table: @Composable () -> Unit,
    template: @Composable (back: () -> Unit) -> Unit,
) {
    // "mesa", "cena", "preparar", "notas", "ficha", "dados", "iniciativa", "diario", "npcs" ou o mapa
    var panel by rememberSaveable { mutableStateOf<String?>(null) }
    // aqui para o zoom não se perder ao ir às notas e voltar
    var camera by rememberSaveable(board?.campaign, stateSaver = CameraSaver) { mutableStateOf(Camera()) }
    val tablet = isTablet()
    val scene = board?.scene
    // o painel pedido, se ainda faz sentido
    val asked = panel?.takeIf { it == "mesa" || (it in listOf("notas", "ficha", "dados", "iniciativa", "diario") && board != null) || (it == "cena" && scene != null) || (it == "preparar" && board?.creatures != null) || (it == "npcs" && board?.npcs != null) }
    // no tablet o painel fica ao lado do mapa, sempre à vista como no PC; no celular ele toma a tela
    val shown = if (tablet) asked ?: "mesa" else asked
    val covered = !tablet && shown != null
    // o pino cujo cartão está aberto; some junto com o pino
    var picked by rememberSaveable(board?.campaign) { mutableStateOf<String?>(null) }
    // a luz em edição, ainda não gravada; e se o próximo toque no mapa cria uma
    var lamp by rememberSaveable(board?.campaign, stateSaver = LightSaver) { mutableStateOf<Light?>(null) }
    var placing by rememberSaveable(board?.campaign) { mutableStateOf(false) }
    val draft = lamp?.takeIf { board?.gm == true && scene != null }
    // o editor de luz tem a vez sobre o cartão, como no PC
    val card = board?.takeIf { scene != null && draft == null }?.tokens?.find { it.id == picked }
    // o pincel: `true` revela, `false` encobre, nulo move
    var painting by rememberSaveable(board?.campaign) { mutableStateOf<Boolean?>(null) }
    var radius by rememberSaveable { mutableIntStateOf(10) }
    val tool = painting?.takeIf { board?.gm == true && scene?.fog == true }?.let { FogTool(it, radius) }

    // no celular, pegar o pincel volta ao mapa
    fun pick(reveal: Boolean?) {
        painting = reveal
        picked = null
        placing = false
        lamp = null
        if (reveal != null && !tablet) panel = null
    }

    // fecha cartão, pincel e luz; no celular, volta ao mapa
    fun toMap(light: Light? = null, place: Boolean = false) {
        pick(null)
        lamp = light
        placing = place
        if (!tablet) panel = null
    }
    BackHandler(covered) { panel = null }
    BackHandler(card != null && !covered) { picked = null }
    // sair do pincel no meio do traço joga o traço fora
    BackHandler(tool != null && !covered) { painting = null }
    BackHandler(placing && !covered) { placing = false }
    BackHandler(draft != null && !covered) { lamp = null }

    @Composable
    fun Card(board: Board, token: Token, modifier: Modifier) =
        key(token.id) { PinCard(board, token, drafts, change, execute, { picked = null }, modifier) }

    @Composable
    fun Editor(light: Light, scene: Scene, modifier: Modifier) {
        // só fecha se gravou, e se ainda é a mesma luz
        fun write(command: (JSONObject) -> JSONObject) = change({ command(it.view) }) { ok -> if (ok && lamp?.id == light.id) lamp = null }
        LightEditor(
            light,
            isNew = scene.lights.none { it.id == light.id },
            onChange = { lamp = it },
            onSave = { write { saveLight(it, light) } },
            onDelete = { write { deleteLight(it, light.id) } },
            onCancel = { lamp = null },
            modifier,
        )
    }

    @Composable
    fun Panel(name: String) {
        when {
            name == "mesa" -> table()
            name == "preparar" && board?.creatures != null -> BestiaryScreen(board.campaign, board.creatures, drafts, change, execute, setImage, template)
            name == "notas" && board != null -> NotesScreen(board.campaign, board.notes, board.gm, drafts, editNote)
            name == "diario" && board != null -> JournalScreen(board.campaign, board.journal, board.gm, drafts, change)
            name == "npcs" && board?.npcs != null -> NpcScreen(board.campaign, board.npcs, drafts, change, execute)
            name == "ficha" && board != null -> SheetScreen(board.campaign, board.sheets, drafts, change, execute)
            name == "dados" && board != null -> DiceScreen(board.dice, board.gm, execute)
            name == "iniciativa" && board != null -> InitiativeScreen(board.campaign, board.initiative, board.gm, drafts, change, execute)
            // escolhida a imagem, volta ao mapa para vê-la
            name == "cena" && scene != null -> SceneScreen(
                board!!, scene, drafts, change, painting, ::pick, { toMap(place = true) }, { toMap(it) },
            ) { from ->
                panel = null
                setImage(from) { snapshot, image -> setScene(snapshot.view) { put("image", image) } }
            }
        }
    }

    @Composable
    fun MapArea() {
        when {
            board == null -> Notice(Lucide.CloudOff, "Esta mesa não está disponível neste aparelho: ainda não chegou ou você foi removido.")
            scene == null -> Notice(Lucide.EyeOff, "Você está fora da cena atual. O mestre escondeu este mapa da sua personagem.")
            else -> Box(Modifier.fillMaxSize()) {
                // o rascunho aparece no mapa antes de ser gravado
                val lit = if (draft == null) scene else scene.copy(lights = scene.lights.with(draft))
                val lights = LightGestures(
                    placing = placing && board.gm,
                    place = { toMap(newLight(newId(), it)) },
                    edit = { toMap(it) },
                    // com o editor aberto, arrastar ajusta o rascunho: senão o "Salvar" desfaria o arraste
                    move = { id, at, done ->
                        val open = lamp?.takeIf { it.id == id }
                        if (open != null) {
                            lamp = open.copy(x = at.x, y = at.y)
                            done()
                        } else {
                            change({ editLight(it.view, id) { putPlace(at) } }) { done() }
                        }
                    },
                )
                Stage(board.copy(scene = lit), lit, reading, camera, { camera = it }, onMove, tool, { areas, done ->
                    change({ setScene(it.view) { putAreas(areas) } }) { done() }
                }, lights) { picked = it }
                val top = Modifier.align(Alignment.TopCenter).padding(12.dp)
                when {
                    tool != null -> BrushBar(tool, ::pick, { radius = it }, top)
                    lights.placing -> PlaceBar({ placing = false }, top)
                    else -> AddPin(board, onNewPin, onPlaceMine, Modifier.align(Alignment.TopEnd).padding(12.dp))
                }
                // no celular o cartão e o editor de luz sobem de baixo; no tablet ocupam o painel do lado
                if (!tablet && (card != null || draft != null)) {
                    // solto das bordas, como os modais do PC
                    Surface(
                        Modifier.align(Alignment.BottomCenter).padding(12.dp).fillMaxWidth(),
                        shape = MaterialTheme.shapes.large,
                        color = MaterialTheme.colorScheme.surfaceContainer,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                        shadowElevation = 8.dp,
                    ) {
                        // o editor é mais baixo que o cartão, para sobrar mapa onde ver a luz
                        if (draft != null) Editor(draft, scene, Modifier.heightIn(max = 300.dp)) else Card(board, card!!, Modifier.heightIn(max = 380.dp))
                    }
                }
            }
        }
    }

    val tabs = buildList {
        add(PanelTab("mesa", "Mesa", Lucide.Users))
        if (board?.gm == true) add(PanelTab("cena", "Cena", Lucide.Map))
        if (board?.creatures != null) add(PanelTab("preparar", "Preparar", Lucide.Library))
        if (board != null) {
            add(PanelTab("notas", "Notas", Lucide.NotebookPen))
            add(PanelTab("ficha", "Ficha", Lucide.ScrollText))
            add(PanelTab("dados", "Dados", Lucide.Dices))
            add(PanelTab("iniciativa", "Iniciativa", Lucide.Swords))
            add(PanelTab("diario", "Diário", Lucide.BookOpen))
            if (board.npcs != null) add(PanelTab("npcs", "NPCs", Lucide.UserRound))
        }
    }

    // a barra junta as páginas em até quatro grupos; o grupo com mais de uma página mostra sub-abas no topo
    val groups = listOf(
        PanelGroup("Mesa", Lucide.Users, tabs.filter { it.name == "mesa" }),
        PanelGroup("Cenário", Lucide.Map, tabs.filter { it.name in listOf("cena", "preparar") }),
        PanelGroup("Jogo", Lucide.Dices, tabs.filter { it.name in listOf("ficha", "dados", "iniciativa") }),
        PanelGroup("Registros", Lucide.BookOpen, tabs.filter { it.name in listOf("notas", "diario", "npcs") }),
    ).filter { it.pages.isNotEmpty() }
    val group = groups.find { g -> g.pages.any { it.name == shown } }

    fun open(name: String) {
        pick(null)
        panel = name
    }

    @Composable
    fun Tabs(vertical: Boolean) = TabBar(groups, group.takeUnless { tablet && (card != null || draft != null) }, requests, vertical) { open(it.pages.first().name) }

    // a página aberta, com as sub-abas do grupo em cima
    @Composable
    fun Page(name: String) = Column {
        if (group != null && group.pages.size > 1) PageTabs(group.pages, name, ::open)
        Box(Modifier.weight(1f)) { Panel(name) }
    }

    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(end = 16.dp), verticalAlignment = Alignment.CenterVertically) {
            TextButton({
                when {
                    covered -> panel = null
                    tool != null -> painting = null
                    placing -> placing = false
                    !tablet && draft != null -> lamp = null
                    !tablet && card != null -> picked = null
                    else -> onBack()
                }
            }) { Labeled(Lucide.ArrowLeft, "Voltar") }
            // no celular, com um painel aberto, o título diz qual é
            val open = group?.takeIf { covered }
            Column(Modifier.weight(1f)) {
                Text(open?.label ?: board?.name ?: title, style = MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                val about = if (open != null) board?.name ?: title else listOfNotNull(board?.scene?.name, board?.description?.takeIf { it.isNotEmpty() }).joinToString(" · ")
                if (about.isNotEmpty()) {
                    Text(about, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
        HorizontalDivider()
        if (tablet) {
            // em pé, o painel vai para baixo do mapa: ao lado, o mapa ficava estreito e sobrava vazio em cima e embaixo
            val portrait = LocalConfiguration.current.let { it.screenHeightDp > it.screenWidthDp }
            Row(Modifier.fillMaxSize()) {
                Tabs(vertical = true)
                VerticalDivider()
                @Composable
                fun Side(modifier: Modifier) = Box(modifier.background(SurfaceColor)) {
                    when {
                        draft != null && scene != null -> Editor(draft, scene, Modifier.fillMaxSize())
                        board != null && card != null -> Card(board, card, Modifier.fillMaxSize())
                        else -> Page(shown!!)
                    }
                }
                if (portrait) {
                    Column(Modifier.weight(1f)) {
                        Box(Modifier.weight(1.2f).fillMaxWidth()) { MapArea() }
                        HorizontalDivider()
                        Side(Modifier.weight(1f).fillMaxWidth())
                    }
                } else {
                    Box(Modifier.weight(1f).fillMaxHeight()) { MapArea() }
                    VerticalDivider()
                    Side(Modifier.width(360.dp).fillMaxHeight())
                }
            }
        } else {
            Box(Modifier.weight(1f).fillMaxWidth()) { if (shown != null) Page(shown) else MapArea() }
            if (!covered) {
                HorizontalDivider()
                Tabs(vertical = false)
            }
        }
    }
}

private class PanelTab(val name: String, val label: String, val icon: ImageVector)

private class PanelGroup(val label: String, val icon: ImageVector, val pages: List<PanelTab>)

/** Os grupos com ícone: em fila embaixo no celular, em coluna à esquerda no tablet. */
@Composable
private fun TabBar(groups: List<PanelGroup>, selected: PanelGroup?, requests: Int, vertical: Boolean, onPick: (PanelGroup) -> Unit) {
    @Composable
    fun Item(group: PanelGroup, modifier: Modifier) {
        val on = group == selected
        val tint = if (on) MaterialTheme.colorScheme.onSecondaryContainer else MaterialTheme.colorScheme.onSurfaceVariant
        Column(
            modifier.selectable(on, role = Role.Tab) { onPick(group) }.padding(vertical = 6.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            BadgedBox({
                if (group.pages.any { it.name == "mesa" } && requests > 0) Badge(containerColor = MaterialTheme.colorScheme.primary) { Text("$requests") }
            }) {
                Surface(shape = CircleShape, color = if (on) MaterialTheme.colorScheme.secondaryContainer else Color.Transparent) {
                    Icon(group.icon, null, Modifier.padding(horizontal = 16.dp, vertical = 4.dp).size(22.dp), tint = tint)
                }
            }
            Text(group.label, style = MaterialTheme.typography.labelMedium, color = tint, maxLines = 1)
        }
    }
    if (vertical) {
        Column(Modifier.fillMaxHeight().background(SurfaceColor).padding(horizontal = 4.dp, vertical = 8.dp)) {
            groups.forEach { Item(it, Modifier.width(76.dp)) }
        }
    } else {
        Row(Modifier.fillMaxWidth().background(SurfaceColor)) {
            groups.forEach { Item(it, Modifier.weight(1f)) }
        }
    }
}

/** As páginas de um grupo, como controle segmentado no topo do painel. */
@Composable
private fun PageTabs(pages: List<PanelTab>, selected: String, onPick: (String) -> Unit) = Segmented(
    pages.map { it.name to it.label },
    selected,
    Modifier.fillMaxWidth().padding(start = 12.dp, end = 12.dp, top = 8.dp),
    icon = { name -> pages.first { it.name == name }.icon },
    onPick = onPick,
)

/** Quando não há mapa para mostrar. */
@Composable
private fun Notice(icon: ImageVector, text: String) = Column(
    Modifier.fillMaxSize().background(BackgroundDeep).padding(24.dp),
    verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
    horizontalAlignment = Alignment.CenterHorizontally,
) {
    Icon(icon, null, Modifier.size(36.dp), tint = MaterialTheme.colorScheme.primary)
    Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
}

/** Um pino ou marcador de luz fora do lugar da visão: sob o dedo, ou solto e ainda sendo gravado. */
private class Held(val id: String, val at: Offset)

/** O que o mapa faz com as luzes: colocar com um toque, abrir e arrastar o marcador. */
private class LightGestures(val placing: Boolean, val place: (at: Offset) -> Unit, val edit: (Light) -> Unit, val move: MovePin)

@Composable
private fun Stage(
    board: Board,
    scene: Scene,
    reading: Int,
    camera: Camera,
    onCamera: (Camera) -> Unit,
    onMove: MovePin,
    tool: FogTool?,
    onPaint: (areas: List<Area>, done: () -> Unit) -> Unit,
    lights: LightGestures,
    onTap: (id: String) -> Unit,
) {
    val images by produceState(emptyMap<String, ImageBitmap>(), board.images, reading) {
        value = withContext(Dispatchers.IO) {
            board.images.mapNotNull { hash -> Images.load(hash)?.let { hash to it } }.toMap()
        }
    }
    val text = rememberTextMeasurer()
    var held by remember(board.campaign) { mutableStateOf<Held?>(null) }
    // a névoa como está sendo pintada: o traço em curso, ou o solto e ainda sendo gravado
    var drawing by remember(board.campaign) { mutableStateOf<List<Area>?>(null) }
    var pending by remember(board.campaign) { mutableStateOf<List<Area>?>(null) }
    val revealed by rememberUpdatedState(scene.revealed)
    val paint by rememberUpdatedState(onPaint)
    // só o desenho do pino acompanha o dedo; a névoa segue a visão do núcleo, como no PC
    val shown = board.copy(
        tokens = board.tokens.map { token ->
            held?.takeIf { it.id == token.id }?.let { token.copy(x = it.at.x, y = it.at.y) } ?: token
        },
    )
    val current by rememberUpdatedState(shown)
    val look by rememberUpdatedState(camera)
    val tap by rememberUpdatedState(onTap)
    val lamps by rememberUpdatedState(lights)
    BoxWithConstraints(Modifier.fillMaxSize().background(BackgroundDeep)) {
        val view = Size(constraints.maxWidth.toFloat(), constraints.maxHeight.toFloat())
        val image = scene.image?.let { Size(it.width.toFloat(), it.height.toFloat()) }
        val base = fitSize(view, image, scene.fit)
        val center = Offset(view.width / 2, view.height / 2)
        // ao girar a tela, o deslocamento antigo volta para dentro dos limites
        fun mapRect() = look.move(view, base, Offset.Zero, Offset.Zero, 1f).rect(view, base)
        fun move(at: Offset, pan: Offset, factor: Float) = onCamera(look.move(view, base, at, pan, factor))
        Canvas(
            Modifier.fillMaxSize()
                .testTag("mapa")
                .pointerInput(view, base, tool) {
                    if (tool == null) detectTransformGestures { at, pan, factor, _ -> move(at, pan, factor) }
                }
                // recebe os toques antes do gesto do mapa: o que consome aqui não arrasta o mapa
                .pointerInput(view, base, tool, lights.placing) {
                    awaitEachGesture {
                        val down = awaitFirstDown()
                        val map = mapRect()
                        if (tool != null) {
                            // fora do mapa não pinta, mas a pinça vale
                            val inside = down.position in map
                            val line = FogStroke(pending ?: revealed, tool)
                            try {
                                val done = brush(down, { at ->
                                    if (inside) {
                                        line.paint(map.percent(at), map.height / map.width)
                                        drawing = line.areas
                                    }
                                }) { at, pan, factor ->
                                    drawing = null
                                    move(at, pan, factor)
                                }
                                if (done && inside) {
                                    val sent = line.areas
                                    pending = sent
                                    paint(sent) { if (pending === sent) pending = null }
                                }
                            } finally {
                                // trocar de ferramenta cancela o gesto aqui
                                drawing = null
                            }
                            return@awaitEachGesture
                        }
                        if (lamps.placing) {
                            // arrastar e dar zoom continuam valendo: só o toque parado coloca
                            val up = waitForUpOrCancellation()
                            if (up != null && down.position in map) lamps.place(map.percent(up.position))
                            return@awaitEachGesture
                        }
                        val reach = 24.dp.toPx()
                        // o marcador é menor que o pino: com o mesmo alcance, roubaria o toque na criatura ao lado
                        val light = current.touchedLight(map, down.position, 16.dp.toPx())
                        val token = if (light == null) current.touched(map, down.position, reach) else null
                        val id = light?.id ?: token?.id ?: return@awaitEachGesture
                        val from = light?.let { Offset(it.x, it.y) } ?: Offset(token!!.x, token.y)
                        var drag: Held? = null
                        while (true) {
                            val event = awaitPointerEvent()
                            val change = event.changes.firstOrNull { it.id == down.id }
                            // outro dedo é pinça: o pino fica onde estava
                            if (change == null || event.changes.size > 1 || change.isConsumed) break
                            val by = change.position - down.position
                            if (drag == null && by.getDistance() < viewConfiguration.touchSlop) {
                                if (change.pressed) continue
                                if (light != null) lamps.edit(light) else tap(id)
                                return@awaitEachGesture
                            }
                            // não posso mover: o arraste é do mapa
                            if (token != null && !current.movable(token)) break
                            change.consume()
                            drag = Held(id, map.dragged(from, by)).also { held = it }
                            if (!change.pressed) {
                                val dropped = drag
                                val move = if (light != null) lamps.move else onMove
                                move(dropped.id, dropped.at) { if (held === dropped) held = null }
                                return@awaitEachGesture
                            }
                        }
                        if (drag != null) held = null
                    }
                },
        ) {
            val map = mapRect()
            clipRect(map.left, map.top, map.right, map.bottom) {
                drawRect(SurfaceColor, map.topLeft, map.size)
                scene.image?.let { images[it.hash] }?.let { picture(it, map) }
                if (scene.grid) grid(map, scene.gridSize.dp.toPx() * camera.zoom)
                board.assets.filter { it.underFog }.forEach { asset(it, map, images, text) }
                shown.tokens.filter { !it.hero }.forEach { pin(it, map, images, text) }
                if (scene.fog) fog(board, scene.copy(revealed = drawing ?: pending ?: scene.revealed), map)
                board.assets.filter { !it.underFog }.forEach { asset(it, map, images, text) }
                glows(scene.lights.lit(), map)
                // como o pino, só o marcador acompanha o dedo
                if (board.gm) {
                    scene.lights.forEach { light ->
                        val at = held?.takeIf { it.id == light.id }?.at ?: Offset(light.x, light.y)
                        marker(light, map.at(at.x, at.y))
                    }
                }
                shown.tokens.filter { it.hero }.forEach { pin(it, map, images, text) }
                if (board.gm && scene.bounds.enabled) limits(scene.bounds, map)
            }
        }
        Surface(
            Modifier.align(Alignment.BottomStart).padding(12.dp),
            shape = MaterialTheme.shapes.medium,
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        ) {
            val ink = ButtonDefaults.textButtonColors(contentColor = Ink)
            Row(verticalAlignment = Alignment.CenterVertically) {
                TextButton({ move(center, Offset.Zero, 1 / 1.2f) }, colors = ink) { Text("−", fontSize = 20.sp) }
                // tocar na porcentagem reenquadra
                TextButton({ onCamera(Camera()) }, colors = ink) { Text("${(camera.zoom * 100).roundToInt()}%", fontFamily = FontFamily.Monospace) }
                TextButton({ move(center, Offset.Zero, 1.2f) }, colors = ink) { Text("+", fontSize = 20.sp) }
            }
        }
    }
}

private fun Rect.radius(percent: Float) = width * percent / 100

private fun DrawScope.picture(bitmap: ImageBitmap, into: Rect, alpha: Float = 1f) = drawImage(
    bitmap,
    dstOffset = IntOffset(into.left.roundToInt(), into.top.roundToInt()),
    dstSize = IntSize(into.width.roundToInt(), into.height.roundToInt()),
    alpha = alpha,
)

private fun DrawScope.grid(map: Rect, step: Float) {
    val line = Ink.copy(alpha = 0.14f)
    var x = map.left
    while (x < map.right) {
        drawLine(line, Offset(x, map.top), Offset(x, map.bottom), 1.dp.toPx())
        x += step
    }
    var y = map.top
    while (y < map.bottom) {
        drawLine(line, Offset(map.left, y), Offset(map.right, y), 1.dp.toPx())
        y += step
    }
}

/** Uma linha de texto centrada em `x`, sobre um fundo escuro. */
private fun DrawScope.label(text: TextMeasurer, value: String, x: Float, top: Float, alpha: Float) {
    val laid = text.measure(
        value,
        TextStyle(color = Ink, fontSize = 11.sp),
        overflow = TextOverflow.Ellipsis,
        maxLines = 1,
        constraints = Constraints(maxWidth = 112.dp.roundToPx()),
    )
    val corner = Offset(x - laid.size.width / 2, top)
    drawRect(Scrim, corner, Size(laid.size.width.toFloat(), laid.size.height.toFloat()), alpha)
    drawText(laid, topLeft = corner, alpha = alpha)
}

private fun DrawScope.asset(asset: Asset, map: Rect, images: Map<String, ImageBitmap>, text: TextMeasurer) {
    val center = map.at(asset.x, asset.y)
    val width = map.radius(asset.width)
    val alpha = if (asset.hidden) 0.5f else 1f
    val bitmap = asset.image?.let { images[it.hash] }
    rotate(asset.rotation, center) {
        if (bitmap == null) {
            label(text, asset.name, center.x, center.y - 8.dp.toPx(), alpha)
        } else {
            val size = Size(width, width * bitmap.height / bitmap.width)
            picture(bitmap, Rect(center - Offset(size.width / 2, size.height / 2), size), alpha)
        }
    }
}

private fun DrawScope.pin(token: Token, map: Rect, images: Map<String, ImageBitmap>, text: TextMeasurer) {
    val radius = 18.dp.toPx()
    val alpha = if (token.hidden) 0.5f else 1f
    // círculo e nome juntos ficam centrados no ponto
    val center = map.at(token.x, token.y) - Offset(0f, 8.dp.toPx())
    val circle = Rect(center, radius)
    drawCircle(color(token.color), radius, center, alpha)
    val bitmap = token.image?.let { images[it] }
    if (bitmap == null) {
        val initials = text.measure(token.name.take(2).uppercase(), TextStyle(color = Ink, fontSize = 13.sp))
        drawText(initials, topLeft = center - Offset(initials.size.width / 2f, initials.size.height / 2f), alpha = alpha)
    } else {
        // preenche o círculo sem deformar
        val scale = maxOf(circle.width / bitmap.width, circle.height / bitmap.height)
        val size = Size(bitmap.width * scale, bitmap.height * scale)
        clipPath(Path().apply { addOval(circle) }) {
            picture(bitmap, Rect(center - Offset(size.width / 2, size.height / 2), size), alpha)
        }
    }
    drawCircle(Ink, radius, center, alpha, Stroke(2.dp.toPx()))
    label(text, if (token.locked) "${token.name} · fixo" else token.name, center.x, circle.bottom, alpha)
}

/** Preto sobre o mapa; cada visão, luz e área revelada apaga a sua parte (DstIn multiplica o que sobra). */
private fun DrawScope.fog(board: Board, scene: Scene, map: Rect) {
    // Círculo e gradiente acabam fora do mapa, opacos: no fim deles a GPU do emulador deixa frestas.
    // Não trocar por drawRect: gradiente com DstIn num retângulo derruba o renderizador do emulador.
    val far = map.width + map.height
    fun hole(center: Offset, radius: Float, vararg stops: Pair<Float, Float>) {
        val scaled = stops.map { (at, alpha) -> at * radius / far to Color.Black.copy(alpha = alpha) }
        val brush = Brush.radialGradient(*(scaled + (1f to Color.Black)).toTypedArray(), center = center, radius = far)
        drawCircle(brush, far, center, blendMode = BlendMode.DstIn)
    }
    // um pixel a mais que o recorte, para a borda do mapa não aparecer sob a névoa
    val cover = map.inflate(1f)
    drawIntoCanvas { it.saveLayer(cover, Paint()) }
    // o mestre enxerga através da névoa
    drawRect(Color.Black, cover.topLeft, cover.size, alpha = if (board.gm) 0.5f else 1f)
    board.eyes.forEach {
        hole(map.at(it.x, it.y), map.radius(it.vision ?: scene.visionRadius), 0.58f to 0f, 0.82f to 0x77 / 255f, 1f to 1f)
    }
    scene.lights.lit().forEach {
        val dark = 1 - it.intensity
        hole(map.at(it.x, it.y), map.radius(it.dim), 0f to dark, it.bright / it.dim to dark, 1f to 1f)
    }
    scene.revealed.forEach {
        drawCircle(Color.Transparent, map.radius(it.radius), map.at(it.x, it.y), blendMode = BlendMode.DstIn)
    }
    drawIntoCanvas { it.restore() }
}

/** Onde o mestre pega a luz; apagada, fica mais fraca. */
private fun DrawScope.marker(light: Light, center: Offset) {
    val alpha = if (light.enabled) 1f else 0.5f
    val tint = color(light.color)
    drawCircle(Scrim, 12.dp.toPx(), center, alpha)
    drawCircle(tint, 12.dp.toPx(), center, alpha, Stroke(1.5.dp.toPx()))
    drawCircle(tint, 4.dp.toPx(), center, alpha)
}

/** O tracejado de onde os jogadores podem andar. */
private fun DrawScope.limits(bounds: Bounds, map: Rect) {
    val corner = map.at(bounds.left, bounds.top)
    val end = map.at(bounds.right, bounds.bottom)
    val dashes = PathEffect.dashPathEffect(floatArrayOf(8.dp.toPx(), 6.dp.toPx()))
    drawRect(Warn, corner, Size(end.x - corner.x, end.y - corner.y), style = Stroke(1.5.dp.toPx(), pathEffect = dashes))
}

private fun DrawScope.glows(lights: List<Light>, map: Rect) = lights.forEach {
    val center = map.at(it.x, it.y)
    val radius = map.radius(it.dim)
    val tint = color(it.color)
    val brush = Brush.radialGradient(
        0f to tint.copy(alpha = it.intensity * 0.6f),
        it.bright / it.dim to tint.copy(alpha = it.intensity * 0.35f),
        1f to tint.copy(alpha = 0f),
        center = center,
        radius = radius,
    )
    drawCircle(brush, radius, center)
}
