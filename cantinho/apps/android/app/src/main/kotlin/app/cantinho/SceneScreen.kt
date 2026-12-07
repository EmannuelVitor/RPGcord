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
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Slider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import kotlin.math.roundToInt

// Do painel da cena do PC (map/ScenePanel.tsx): o mapa de fundo, a névoa e quem está na cena.

/** `painting`: o pincel escolhido (ver [ToolButtons]). `onImage` com `from` nulo tira a imagem. */
@Composable
fun SceneScreen(board: Board, scene: Scene, change: Change, painting: Boolean?, onTool: (reveal: Boolean?) -> Unit, onImage: (from: Uri?) -> Unit) {
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { from -> from?.let(onImage) }
    var covering by rememberSaveable { mutableStateOf(false) }
    fun save(edit: JSONObject.() -> Unit) = change({ setScene(it.view, edit) }) {}

    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("Imagem do mapa", style = MaterialTheme.typography.titleMedium)
        Button({ picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }) {
            Text("Escolher imagem")
        }
        if (scene.image != null) OutlinedButton({ onImage(null) }) { Text("Tirar a imagem") }

        Text("Névoa", style = MaterialTheme.typography.titleMedium)
        SwitchRow("Cobrir o mapa com névoa", scene.fog) {
            onTool(null)
            save { put("fog", it) }
        }
        if (scene.fog) {
            ToolButtons(painting, onTool)
            OutlinedButton({ covering = true }) { Text("Cobrir tudo") }
            Vision(board, scene, change, ::save)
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
        Confirm("Cobrir o mapa todo?", "Cobrir", { save { putAreas(emptyList()) } }, { covering = false }) {
            Text("Tudo o que foi revelado volta para a névoa.")
        }
    }
}

@Composable
private fun SwitchRow(label: String, checked: Boolean, onChange: (Boolean) -> Unit) {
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
            if (hero.vision != null) TextButton({ see(JSONObject.NULL) }) { Text("Geral") }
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
