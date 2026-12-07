package app.cantinho

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import org.json.JSONObject

/** Muda a nota como estiver gravada na hora; `done` diz se gravou. */
typealias EditNote = (change: (JSONObject) -> JSONObject, done: (Boolean) -> Unit) -> Unit

private const val MAX_CHARS = 20000

// Como apps/desktop/src/prep/NotesPanel.tsx.
@Composable
fun NotesScreen(notes: Notes, gm: Boolean, edit: EditNote) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        MyNote(notes.content, edit)
        if (!gm) Check("O mestre pode ler", notes.withGm) { on -> edit({ it.put("with_gm", on) }) {} }
        notes.players.forEach { player ->
            Check("Compartilhar com ${player.name}", player.on) { on -> edit({ it.share(player.id, on) }) {} }
        }
        if (notes.waiting) Text("A partilha da nota aguarda o mestre.", color = MaterialTheme.colorScheme.tertiary)
        Text("Compartilhadas comigo", style = MaterialTheme.typography.titleMedium)
        if (notes.shared.isEmpty()) Text("Ninguém compartilhou uma nota com você.")
        notes.shared.forEach { (author, content) ->
            Card(Modifier.fillMaxWidth()) {
                Column(Modifier.padding(12.dp)) {
                    Text(author, style = MaterialTheme.typography.titleSmall)
                    Text(content)
                }
            }
        }
    }
}

/**
 * Grava só quando a pessoa termina: ao sair do campo, da tela ou do aplicativo. Enquanto ela digita,
 * o que chega de fora não apaga o rascunho (como ui/Commit.tsx).
 */
@Composable
private fun MyNote(value: String, edit: EditNote) {
    var draft by rememberSaveable { mutableStateOf(value) }
    var typing by rememberSaveable { mutableStateOf(false) }
    var saved by remember { mutableIntStateOf(0) }
    LaunchedEffect(value, saved) { if (!typing) draft = value }
    val stored by rememberUpdatedState(value)
    fun commit() {
        if (!typing) return
        typing = false
        val content = draft
        if (content == stored) return
        // gravou: mostra o que ficou; não gravou: o texto fica, para tentar de novo
        edit({ it.put("content", content) }) { done -> if (done) saved++ else typing = true }
    }
    val leave by rememberUpdatedState(::commit)
    DisposableEffect(Unit) { onDispose { leave() } }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { commit() }
    OutlinedTextField(
        draft,
        {
            typing = true
            draft = it.take(MAX_CHARS)
        },
        Modifier.fillMaxWidth().onFocusChanged { if (!it.isFocused) commit() },
        label = { Text("Minha nota") },
        placeholder = { Text("Pistas, suspeitas, objetivos...") },
        supportingText = { Text("Sem compartilhar, não sai deste aparelho.") },
        minLines = 8,
    )
}

@Composable
private fun Check(label: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().toggleable(checked, onValueChange = onChange), verticalAlignment = Alignment.CenterVertically) {
        Checkbox(checked, null, Modifier.padding(12.dp))
        Text(label)
    }
}
