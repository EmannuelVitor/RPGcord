package app.cantinho

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
    private val model: CantinhoViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme {
                val home by model.home.collectAsState()
                val error by model.error.collectAsState()
                val opened by model.opened.collectAsState()
                val map = opened
                BackHandler(map != null) { model.select(null) }
                // o mapa usa a tela toda
                Column(Modifier.fillMaxSize().safeDrawingPadding().padding(if (map == null) 16.dp else 0.dp)) {
                    error?.let {
                        // tocar dispensa o aviso
                        Text(message(it), Modifier.fillMaxWidth().clickable(onClick = model::clearError).padding(8.dp), color = MaterialTheme.colorScheme.error)
                    }
                    val current = home
                    when {
                        current == null -> Text("Abrindo a mesa...")
                        current.name == null -> NameStep(model::setName)
                        map != null -> MapScreen(
                            map.board,
                            map.reading,
                            onBack = { model.select(null) },
                            onMove = { id, to, done -> model.moveToken(map.campaign, id, to, done) },
                            editNote = { change, done -> model.editNote(map.campaign, change, done) },
                        )
                        else -> Campaigns(current, model::select, model::createCampaign)
                    }
                }
            }
        }
    }
}

@Composable
private fun NameStep(onName: (String) -> Unit) {
    var name by rememberSaveable { mutableStateOf("") }
    Text("Como os jogadores devem chamar você?", style = MaterialTheme.typography.titleMedium)
    OutlinedTextField(name, { name = it }, label = { Text("Seu nome") }, singleLine = true)
    Button({ onName(name) }, enabled = name.isNotBlank()) { Text("Continuar") }
}

@Composable
private fun ColumnScope.Campaigns(home: Home, onOpen: (String) -> Unit, onCreate: (String) -> Unit) {
    var creating by rememberSaveable { mutableStateOf(false) }
    Text("Campanhas de ${home.name}", style = MaterialTheme.typography.titleLarge)
    LazyColumn(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        items(home.campaigns, key = { it.id }) {
            Text(it.name, Modifier.fillMaxWidth().clickable { onOpen(it.id) }.padding(vertical = 12.dp))
        }
    }
    Button({ creating = true }) { Text("Nova campanha") }
    if (creating) {
        var name by rememberSaveable { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { creating = false },
            title = { Text("Nova campanha") },
            text = { OutlinedTextField(name, { name = it }, label = { Text("Nome") }, singleLine = true) },
            confirmButton = {
                TextButton(
                    { onCreate(name); creating = false },
                    enabled = name.isNotBlank(),
                ) { Text("Criar") }
            },
            dismissButton = { TextButton({ creating = false }) { Text("Cancelar") } },
        )
    }
}
