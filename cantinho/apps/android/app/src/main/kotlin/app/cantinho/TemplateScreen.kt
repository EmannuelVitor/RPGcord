package app.cantinho

import androidx.compose.foundation.layout.Row
import androidx.compose.ui.Alignment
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
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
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
    Column(Modifier.fillMaxSize().scrollWithBar(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        TextButton(onBack) { Labeled(Lucide.ArrowLeft, "Voltar ao bestiário") }
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text("Modelos prontos", Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
            MoreMenu("Mais opções do modelo", listOf(
                Action("Importar modelo (JSON)", Lucide.FileUp) { picker.launch(arrayOf("*/*")) },
                Action("Exportar o modelo salvo", Lucide.FileDown) { save(campaign) },
            ))
        }
        Text("Em uso: ${sheets.systemName}")
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            presets.forEach { FilterChip(it == chosen, { picked = it.id }, { Text(it.name) }) }
        }
        Text(chosen.description)
        MainButton({ onReplace(TemplateChange(campaign, "Aplicar “${chosen.name}”?", applyPreset(chosen.id))) }) { Labeled(Lucide.Check, "Aplicar à campanha") }
    }
}
