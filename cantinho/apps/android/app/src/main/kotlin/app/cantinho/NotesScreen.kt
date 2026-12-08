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
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.json.JSONObject

/** Muda a nota como estiver gravada na hora; `done` diz se gravou. */
typealias EditNote = (change: (JSONObject) -> JSONObject, done: (Boolean) -> Unit) -> Unit

private const val MAX_CHARS = 20000

// Como apps/desktop/src/prep/NotesPanel.tsx.
@Composable
fun NotesScreen(campaign: String, notes: Notes, gm: Boolean, drafts: Drafts, edit: EditNote) {
    Column(
        Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        CommitField(
            drafts,
            "$campaign/nota",
            notes.content,
            "Minha nota",
            { content, done -> edit({ it.put("content", content) }, done) },
            Modifier.fillMaxWidth(),
            placeholder = "Pistas, suspeitas, objetivos...",
            supporting = "Sem compartilhar, não sai deste aparelho.",
            maxChars = MAX_CHARS,
            lines = 8,
        )
        if (!gm) Check("O mestre pode ler", notes.withGm) { on -> edit({ it.put("with_gm", on) }) {} }
        notes.players.forEach { player ->
            Check("Compartilhar com ${player.name}", player.on) { on -> edit({ it.share(player.id, on) }) {} }
        }
        if (notes.waiting) Text("A partilha da nota aguarda o mestre.", color = MaterialTheme.colorScheme.tertiary)
        Text("Compartilhadas comigo", style = MaterialTheme.typography.titleMedium)
        if (notes.shared.isEmpty()) Empty("Ninguém compartilhou uma nota com você.")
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

@Composable
fun Check(label: String, checked: Boolean, enabled: Boolean = true, onChange: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().toggleable(checked, enabled, onValueChange = onChange), verticalAlignment = Alignment.CenterVertically) {
        Checkbox(checked, null, Modifier.padding(12.dp), enabled)
        Text(label)
    }
}
