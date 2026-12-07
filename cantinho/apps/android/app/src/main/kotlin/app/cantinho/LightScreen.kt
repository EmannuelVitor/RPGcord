package app.cantinho

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlin.math.roundToInt

// Como apps/desktop/src/map/LightEditor.tsx: o rascunho aparece no mapa enquanto se ajusta.

/** O rascunho sobrevive ao giro. */
val LightSaver = listSaver<Light?, Any>(
    save = { it?.run { listOf(id, name, x, y, bright, dim, intensity, color, enabled) }.orEmpty() },
    restore = {
        Light(it[0] as String, it[1] as String, it[2] as Float, it[3] as Float, it[4] as Float, it[5] as Float, it[6] as Float, it[7] as String, it[8] as Boolean)
    },
)

/** A primeira é a inicial do PC. */
private val LIGHT_COLORS = listOf("#ffd27a", "#ff8030", "#ff5a5a", "#ffffff", "#7ab8ff", "#8be08b", "#c48bff")

@Composable
fun LightEditor(
    light: Light,
    isNew: Boolean,
    onChange: (Light) -> Unit,
    onSave: () -> Unit,
    onDelete: () -> Unit,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
) {
    // os botões ficam à vista; só os ajustes rolam
    Column(modifier.padding(16.dp)) {
        Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(if (isNew) "Nova luz" else "Editar luz", style = MaterialTheme.typography.titleMedium)
            OutlinedTextField(light.name, { onChange(light.copy(name = it.take(80))) }, Modifier.fillMaxWidth(), label = { Text("Nome") }, singleLine = true)
            Text("Alcance (${light.dim.roundToInt()}%)", style = MaterialTheme.typography.bodySmall)
            Slider(light.dim, {
                val dim = it.roundToInt().toFloat()
                onChange(light.copy(dim = dim, bright = minOf(light.bright, dim)))
            }, valueRange = 3f..45f)
            Text("Luz forte (${light.bright.roundToInt()}%)", style = MaterialTheme.typography.bodySmall)
            Slider(light.bright, { onChange(light.copy(bright = it.roundToInt().toFloat())) }, valueRange = 1f..light.dim)
            Text("Intensidade (${(light.intensity * 100).roundToInt()}%)", style = MaterialTheme.typography.bodySmall)
            // de 5 em 5
            Slider(light.intensity, { onChange(light.copy(intensity = (it * 20).roundToInt() / 20f)) }, valueRange = 0f..1f)
            ColorRow(LIGHT_COLORS, light.color) { onChange(light.copy(color = it)) }
            SwitchRow("Acesa", light.enabled) { onChange(light.copy(enabled = it)) }
        }
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Button(onSave) { Text("Salvar") }
            TextButton(onCancel) { Text("Cancelar") }
            if (!isNew) OutlinedButton(onDelete) { Text("Apagar") }
        }
    }
}
