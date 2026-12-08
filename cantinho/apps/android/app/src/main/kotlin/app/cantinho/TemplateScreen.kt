package app.cantinho

import android.net.Uri
import androidx.activity.compose.BackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

// Modelos prontos, importar e exportar; o editor de campos fica só no PC.

@Composable
fun TemplateScreen(
    campaign: String,
    sheets: Sheets,
    onReplace: (TemplateChange) -> Unit,
    onImport: (from: Uri) -> Unit,
    export: Export,
    onBack: () -> Unit,
) {
    BackHandler(onBack = onBack)
    val presets = remember { parsePresets(unwrap(Core.catalog())) }
    var picked by rememberSaveable(campaign) { mutableStateOf(sheets.systemId) }
    val chosen = presets.find { it.id == picked } ?: presets.first()
    // qualquer tipo, como na cópia da campanha: quem confere é o núcleo
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { from -> from?.let(onImport) }
    val save = rememberExport("modelo-de-ficha.json", Core::templateFile, export)
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        TextButton(onBack) { Text("Voltar ao bestiário") }
        Text("Modelos prontos", style = MaterialTheme.typography.titleMedium)
        Text("Em uso: ${sheets.systemName}")
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            presets.forEach { FilterChip(it == chosen, { picked = it.id }, { Text(it.name) }) }
        }
        Text(chosen.description)
        Button({ onReplace(TemplateChange(campaign, "Aplicar “${chosen.name}”?", applyPreset(chosen.id))) }) { Text("Aplicar à campanha") }
        OutlinedButton({ picker.launch(arrayOf("*/*")) }) { Text("Importar modelo (JSON)") }
        OutlinedButton({ save(campaign) }) { Text("Exportar o modelo salvo") }
    }
}
