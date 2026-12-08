package app.cantinho

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

@Composable
fun NameStep(onName: (String) -> Unit) {
    var name by rememberSaveable { mutableStateOf("") }
    Text("Cantinho do RPG da Yoru", style = MaterialTheme.typography.headlineSmall)
    Text("Como você quer ser chamado na mesa?")
    OutlinedTextField(name, { name = it }, label = { Text("Seu nome") }, singleLine = true)
    Button({ onName(name) }, enabled = name.isNotBlank()) { Text("Começar") }
}

@Composable
fun ColumnScope.Campaigns(
    home: Home,
    onOpen: (Campaign) -> Unit,
    onName: (String) -> Unit,
    onCreate: (name: String, description: String) -> Unit,
    onJoin: (String) -> Unit,
    onLeave: (String) -> Unit,
    onDelete: (String) -> Unit,
    onRestore: (Uri) -> Unit,
    export: Export,
) {
    var naming by rememberSaveable { mutableStateOf(false) }
    var creating by rememberSaveable { mutableStateOf(false) }
    var joining by rememberSaveable { mutableStateOf(false) }
    var removing by rememberSaveable { mutableStateOf<String?>(null) }
    val saveCopy = rememberExport("cantinho-copia.json", Core::backup, export)
    // qualquer tipo: há provedores que não marcam o .json, e quem confere é o núcleo
    val pickCopy = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { from -> from?.let(onRestore) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text("Campanhas de ${home.name}", Modifier.weight(1f), style = MaterialTheme.typography.titleLarge)
        TextButton({ naming = true }) { Text("Trocar nome") }
    }
    LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (home.campaigns.isEmpty()) item { Text("Nenhuma campanha neste aparelho ainda.") }
        items(home.campaigns, key = { it.id }) { item ->
            Card {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f).clickable(enabled = !item.damaged) { onOpen(item) }.padding(12.dp)) {
                        Text(title(item, home.net))
                        val role = if (item.damaged) null else if (item.gm) "mestre" else "jogador"
                        Text(listOfNotNull(role, networkNote(home.net, item.id)).joinToString(" · "), style = MaterialTheme.typography.bodySmall)
                    }
                    if (item.gm && !item.damaged) TextButton({ saveCopy(item.id) }) { Text("Cópia") }
                    TextButton({ removing = item.id }) { Text(if (item.gm || item.damaged) "Apagar" else "Sair") }
                }
            }
        }
    }
    if (home.campaigns.any { it.gm }) {
        Text("A cópia de segurança ainda não leva as imagens da mesa.", style = MaterialTheme.typography.bodySmall)
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Button({ creating = true }) { Text("Nova campanha") }
        OutlinedButton({ joining = true }) { Text("Entrar com código") }
        OutlinedButton({ pickCopy.launch(arrayOf("*/*")) }) { Text("Restaurar cópia") }
    }
    if (naming) {
        var name by rememberSaveable { mutableStateOf(home.name.orEmpty()) }
        Confirm("Seu nome", "Salvar", { onName(name) }, { naming = false }, enabled = name.isNotBlank()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(name, { name = it }, label = { Text("Nome") }, singleLine = true)
                Text("Mesas em que você já está continuam com o nome antigo.", style = MaterialTheme.typography.bodySmall)
            }
        }
    }
    if (creating) CampaignDialog("Nova campanha", "Criar", onConfirm = onCreate, onDismiss = { creating = false })
    if (joining) {
        var code by rememberSaveable { mutableStateOf("") }
        Confirm("Entrar com código", "Entrar", { onJoin(code) }, { joining = false }, enabled = code.isNotBlank()) {
            CodeField(code, "Código que o mestre passou") { code = it }
        }
    }
    home.campaigns.find { it.id == removing }?.let { item ->
        val owner = item.gm || item.damaged
        Confirm(
            "${if (owner) "Apagar" else "Sair de"} “${title(item, home.net)}”?",
            if (owner) "Apagar" else "Sair",
            { if (owner) onDelete(item.id) else onLeave(item.id) },
            { removing = null },
        ) {
            Text(
                if (owner) {
                    "A campanha é apagada deste aparelho e não dá para desfazer."
                } else {
                    "A mesa é apagada deste aparelho. O mestre só é avisado se você estiver conectado a ela agora."
                },
            )
        }
    }
}

/** O nome e a descrição da campanha, ao criar e ao renomear. */
@Composable
fun CampaignDialog(
    title: String,
    confirm: String,
    current: String = "",
    about: String = "",
    onConfirm: (name: String, description: String) -> Unit,
    onDismiss: () -> Unit,
) {
    var name by rememberSaveable { mutableStateOf(current) }
    var description by rememberSaveable { mutableStateOf(about) }
    Confirm(title, confirm, { onConfirm(name, description) }, onDismiss, enabled = name.isNotBlank()) {
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedTextField(name, { name = it }, label = { Text("Nome") }, singleLine = true)
            OutlinedTextField(description, { description = it }, label = { Text("Descrição (opcional)") }, maxLines = 4)
        }
    }
}
