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
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp

@Composable
fun NameStep(onName: (String) -> Unit) {
    var name by rememberSaveable { mutableStateOf("") }
    Column(
        Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BrandMark(72.dp)
        Text("Cantinho do RPG da Yoru", style = MaterialTheme.typography.headlineSmall)
        Text("Como você quer ser chamado na mesa?", color = MaterialTheme.colorScheme.onSurfaceVariant)
        OutlinedTextField(name, { name = it }, Modifier.fillMaxWidth(), label = { Text("Seu nome") }, singleLine = true)
        Button({ onName(name) }, Modifier.fillMaxWidth(), enabled = name.isNotBlank()) { Text("Começar") }
    }
}

/** Ícone e texto lado a lado, dentro de um botão. */
@Composable
fun Labeled(icon: ImageVector, text: String) {
    Icon(icon, null, Modifier.size(18.dp))
    Spacer(Modifier.width(8.dp))
    Text(text)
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
    Row(Modifier.padding(bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        BrandMark(40.dp)
        Text("Campanhas de ${home.name}", Modifier.weight(1f).padding(start = 12.dp), style = MaterialTheme.typography.titleLarge)
        TextButton({ naming = true }) { Text("Trocar nome") }
    }
    LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (home.campaigns.isEmpty()) item { Empty("Nenhuma campanha neste aparelho ainda.") }
        items(home.campaigns, key = { it.id }) { item ->
            Card {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Row(
                        Modifier.weight(1f).clickable(enabled = !item.damaged) { onOpen(item) }.padding(12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        // o papel nesta mesa, como no PC
                        Surface(shape = MaterialTheme.shapes.small, color = MaterialTheme.colorScheme.secondaryContainer) {
                            Icon(if (item.gm) Lucide.Crown else Lucide.Users, null, Modifier.padding(10.dp).size(20.dp))
                        }
                        Column(Modifier.padding(start = 12.dp)) {
                            Text(title(item, home.net), style = MaterialTheme.typography.titleMedium)
                            val role = if (item.damaged) null else if (item.gm) "mestre" else "jogador"
                            Text(
                                listOfNotNull(role, networkNote(home.net, item.id)).joinToString(" · "),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                    if (item.gm && !item.damaged) TextButton({ saveCopy(item.id) }) { Text("Cópia") }
                    TextButton({ removing = item.id }) { Text(if (item.gm || item.damaged) "Apagar" else "Sair") }
                }
            }
        }
    }
    if (home.campaigns.any { it.gm }) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(Lucide.Info, null, Modifier.size(16.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
            Text(
                "A cópia de segurança ainda não leva as imagens da mesa.",
                Modifier.padding(start = 8.dp),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Button({ creating = true }) { Labeled(Lucide.Plus, "Nova campanha") }
        OutlinedButton({ joining = true }) { Labeled(Lucide.LogIn, "Entrar com código") }
        OutlinedButton({ pickCopy.launch(arrayOf("*/*")) }) { Labeled(Lucide.Upload, "Restaurar cópia") }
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
