package app.cantinho

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp

// Do painel da cena do PC (map/ScenePanel.tsx): o mapa de fundo e a névoa.

/** `painting`: o pincel escolhido (ver [ToolButtons]). `onImage` com `from` nulo tira a imagem. */
@Composable
fun SceneScreen(scene: Scene, change: Change, painting: Boolean?, onTool: (reveal: Boolean?) -> Unit, onImage: (from: Uri?) -> Unit) {
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { from -> from?.let(onImage) }
    var covering by rememberSaveable { mutableStateOf(false) }
    fun save(edit: org.json.JSONObject.() -> Unit) = change({ setScene(it.view, edit) }) {}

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
