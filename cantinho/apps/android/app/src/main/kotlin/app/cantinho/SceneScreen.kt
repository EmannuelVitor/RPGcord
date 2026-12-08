package app.cantinho

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Slider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import kotlin.math.roundToInt

// O painel da cena do PC (map/ScenePanel.tsx e map/AssetsSection.tsx, sem criar nem editar cenários).

private val FITS = listOf("contain" to "Inteiro", "cover" to "Preencher", "stretch" to "Esticar")
private val SIDES = listOf("left" to "Esquerda", "right" to "Direita", "top" to "Topo", "bottom" to "Base")

/** Sem o ".0" dos números inteiros. */
private fun Float.plain() = toString().removeSuffix(".0")

/** `painting`: o pincel escolhido (ver [ToolButtons]). `onImage` com `from` nulo tira a imagem. */
@Composable
fun SceneScreen(
    board: Board,
    scene: Scene,
    drafts: Drafts,
    change: Change,
    painting: Boolean?,
    onTool: (reveal: Boolean?) -> Unit,
    onPlaceLight: () -> Unit,
    onEditLight: (Light) -> Unit,
    onImage: (from: Uri?) -> Unit,
) {
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { from -> from?.let(onImage) }
    var covering by rememberSaveable { mutableStateOf(false) }
    fun save(edit: JSONObject.() -> Unit) = change({ setScene(it.view, edit) }) {}

    @Composable
    fun Typed(name: String, label: String, value: String, modifier: Modifier, keyboard: KeyboardType, write: (String) -> Command) =
        CommitField(
            drafts, "${board.campaign}/cena/$name", value, label,
            { typed, done -> change({ write(typed)(it.view) }, done) },
            modifier, maxChars = 80, keyboard = keyboard,
        )

    Column(Modifier.fillMaxSize().scrollWithBar(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Typed("nome", "Nome da cena", scene.name, Modifier.fillMaxWidth(), KeyboardType.Text) { name -> { setScene(it) { put("name", name) } } }
        Text("Imagem do mapa", style = MaterialTheme.typography.titleMedium)
        ButtonRow {
            MainButton({ picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }) {
                Labeled(Lucide.Image, "Escolher imagem")
            }
            if (scene.image != null) QuietButton({ onImage(null) }) { Labeled(Lucide.ImageOff, "Tirar a imagem") }
        }
        Text("Ajuste")
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            FITS.forEach { (value, label) -> FilterChip(value == scene.fit, { save { put("fit", value) } }, { Text(label) }) }
        }
        SwitchRow("Grade", scene.grid) { save { put("grid", it) } }
        if (scene.grid) {
            Typed("grade", "Tamanho da grade", scene.gridSize.toString(), Modifier.fillMaxWidth(), KeyboardType.Number) { typed ->
                { setScene(it) { put("grid_size", gridSize(typed)) } }
            }
        }

        Text("Névoa", style = MaterialTheme.typography.titleMedium)
        SwitchRow("Cobrir o mapa com névoa", scene.fog) {
            onTool(null)
            save { put("fog", it) }
        }
        if (scene.fog) {
            ToolButtons(painting, onTool)
            QuietButton({ covering = true }) { Labeled(Lucide.CloudFog, "Cobrir tudo") }
            Vision(board, scene, change, ::save)
        }

        Text("Luzes", style = MaterialTheme.typography.titleMedium)
        QuietButton(onPlaceLight) { Labeled(Lucide.Lightbulb, "Colocar luz") }
        scene.lights.forEach { light ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(light.name, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                Switch(
                    light.enabled,
                    { on -> change({ editLight(it.view, light.id) { put("enabled", on) } }) {} },
                    Modifier.semantics { contentDescription = "Acender ${light.name}" },
                )
                IconAction(Lucide.Pencil, "Editar ${light.name}") { onEditLight(light) }
                IconAction(Lucide.Trash, "Apagar ${light.name}", danger = true) { change({ deleteLight(it.view, light.id) }) {} }
            }
        }

        Text("Movimento", style = MaterialTheme.typography.titleMedium)
        val bounds = scene.bounds
        SwitchRow("Limitar o movimento dos jogadores", bounds.enabled) { on -> change({ editBounds(it.view) { put("enabled", on) } }) {} }
        if (bounds.enabled) {
            val values = listOf(bounds.left, bounds.right, bounds.top, bounds.bottom)
            SIDES.zip(values).chunked(2).forEach { pair ->
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    pair.forEach { (side, value) ->
                        Typed(side.first, side.second, value.plain(), Modifier.weight(1f), KeyboardType.Decimal) { typed ->
                            { editBounds(it) { put(side.first, percentTyped(typed)) } }
                        }
                    }
                }
            }
        }

        if (board.assets.isNotEmpty()) Text("Cenários", style = MaterialTheme.typography.titleMedium)
        board.assets.forEach { asset ->
            fun toggle(key: String, to: Boolean) = change({ editAsset(it.view, asset.id) { put(key, to) } }) {}
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(asset.name, Modifier.weight(1f), maxLines = 1, overflow = TextOverflow.Ellipsis)
                IconAction(if (asset.hidden) Lucide.EyeOff else Lucide.Eye, "${if (asset.hidden) "Mostrar" else "Ocultar"} ${asset.name}") { toggle("hidden", !asset.hidden) }
                IconAction(if (asset.locked) Lucide.Lock else Lucide.LockOpen, "${if (asset.locked) "Destravar" else "Travar"} ${asset.name}") { toggle("locked", !asset.locked) }
            }
        }

        val players = board.members.filter { !it.gm }
        if (players.isNotEmpty()) Text("Fora da cena", style = MaterialTheme.typography.titleMedium)
        players.forEach { member ->
            val out = member.id in scene.excluded
            Row(
                Modifier.fillMaxWidth().heightIn(min = 48.dp).toggleable(out, role = Role.Checkbox) { change({ exclude(it.view, member.id, !out) }) {} },
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(member.name, Modifier.weight(1f))
                Checkbox(out, null)
            }
        }
    }

    if (covering) {
        Confirm("Cobrir o mapa todo?", "Cobrir", { save { putAreas(emptyList()) } }, { covering = false }, danger = true) {
            Text("Tudo o que foi revelado volta para a névoa.")
        }
    }
}

/** Um comando montado sobre a visão gravada. */
private typealias Command = (view: JSONObject) -> JSONObject

@Composable
fun SwitchRow(label: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().toggleable(checked, role = Role.Switch, onValueChange = onChange), verticalAlignment = Alignment.CenterVertically) {
        Text(label, Modifier.weight(1f))
        Switch(checked, null)
    }
}

/** O quanto os heróis enxergam através da névoa. */
@Composable
private fun Vision(board: Board, scene: Scene, change: Change, save: (JSONObject.() -> Unit) -> Unit) {
    Text("Visão dos heróis")
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        listOf("shared" to "Compartilhada", "individual" to "Cada um a sua").forEach { (value, label) ->
            FilterChip((value == "shared") == scene.sharedVision, { save { put("vision", value) } }, { Text(label) })
        }
    }
    val general = scene.visionRadius.roundToInt()
    Reach("Alcance geral ($general%)", scene.visionRadius) { save { put("vision_radius", it) } }
    board.tokens.filter { it.hero }.forEach { hero ->
        fun see(radius: Any) = change({ editToken(it.view, hero.id) { put("vision", radius) } }) {}
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Reach("${hero.name} (${hero.vision?.let { "${it.roundToInt()}%" } ?: "geral"})", hero.vision ?: scene.visionRadius, ::see)
            }
            if (hero.vision != null) TextButton({ see(JSONObject.NULL) }) { Labeled(Lucide.RotateCcw, "Geral") }
        }
    }
}

/** Um alcance em % do mapa, gravado ao soltar. */
@Composable
private fun Reach(label: String, saved: Float, onSet: (Int) -> Unit) {
    var value by remember(saved) { mutableFloatStateOf(saved) }
    Text(label, style = MaterialTheme.typography.bodySmall)
    Slider(value, { value = it }, valueRange = 3f..45f, onValueChangeFinished = { onSet(value.roundToInt()) })
}
