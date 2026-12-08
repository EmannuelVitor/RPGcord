package app.cantinho

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp
import org.json.JSONObject

// Como apps/desktop/src/prep/NpcPanel.tsx.

private class TextField(val key: String, val label: String, val maxChars: Int, val lines: Int = 1)

private val FIELDS = listOf(
    TextField("name", "Nome", 100),
    TextField("role", "Papel ou ocupação", 120),
    TextField("location", "Localização", 120),
    TextField("description", "Resumo narrativo", 4000, 3),
    TextField("appearance", "Aparência", 2000, 3),
    TextField("personality", "Personalidade", 2000, 3),
    TextField("goals", "Objetivos e motivações", 2000, 3),
    TextField("notes", "Anotações privadas", 10000, 3),
)

@Composable
fun NpcScreen(campaign: String, npcs: List<Npc>, drafts: Drafts, change: Change, execute: Execute) {
    var selected by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Roster(npcs.map { it.item }, selected, create = "Novo NPC", empty = "Nenhum NPC ainda.", onSelect = { selected = it }) {
            val id = newId()
            change({ newNpc(id) }) { ok -> if (ok) selected = id }
        }
        // a chave: os rascunhos de um NPC não são gravados em outro
        npcs.find { it.id == selected }?.let { key(it.id) { NpcEditor("$campaign/npc/${it.id}", it, drafts, change, execute) } }
    }
}

@Composable
private fun NpcEditor(prefix: String, npc: Npc, drafts: Drafts, change: Change, execute: Execute) {
    var deleting by rememberSaveable { mutableStateOf(false) }
    val focus = LocalFocusManager.current

    fun edit(mutation: JSONObject.() -> Unit, done: (Boolean) -> Unit) = change({ editNpc(it, npc.id, mutation) }, done)

    FIELDS.forEach { field ->
        CommitField(
            drafts, "$prefix/${field.key}", npc.text(field.key), field.label,
            { text, done -> edit({ put(field.key, text) }, done) },
            Modifier.fillMaxWidth(), maxChars = field.maxChars, lines = field.lines,
        )
    }
    CommitField(
        drafts, "$prefix/tags", npc.tags.joinToString(", "), "Tags, separadas por vírgula",
        { text, done -> edit({ putTags(text) }, done) },
        // cabem as 20 tags de 40 letras que o núcleo guarda
        Modifier.fillMaxWidth(), maxChars = 1000,
    )
    OutlinedButton({ deleting = true }) { Text("Apagar NPC") }
    if (deleting) {
        Confirm("Apagar “${npc.name}”?", "Apagar", {
            focus.clearFocus()
            execute(deleteNpc(npc.id)) {}
        }, { deleting = false }) { Text("Não dá para desfazer.") }
    }
}
