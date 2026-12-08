package app.cantinho

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.unit.dp

// O bestiário de apps/desktop/src/prep/PreparePanel.tsx.

@Composable
fun BestiaryScreen(campaign: String, creatures: List<Creature>, drafts: Drafts, change: Change, execute: Execute, setImage: SetImage, template: @Composable (back: () -> Unit) -> Unit) {
    var selected by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    var modelling by rememberSaveable(campaign) { mutableStateOf(false) }
    if (modelling) return template { modelling = false }
    Column(Modifier.fillMaxSize().scrollWithBar(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        QuietButton({ modelling = true }) { Labeled(Lucide.SlidersHorizontal, "Modelo de ficha") }
        Text("Bestiário", style = MaterialTheme.typography.titleMedium)
        Roster(
            creatures.map { RosterItem(it.id, it.name, "Nível ${it.sheet.level} · ${it.sheet.hp} PV") },
            selected,
            create = "Nova criatura",
            empty = "O bestiário está vazio.",
            onSelect = { selected = it },
        ) {
            val id = newId()
            change({ newCreature(id) }) { ok -> if (ok) selected = id }
        }
        // a chave: os rascunhos de uma criatura não são gravados em outra
        creatures.find { it.id == selected }?.let { key(it.id) { CreatureEditor(campaign, it, drafts, change, execute, setImage) } }
    }
}

@Composable
private fun CreatureEditor(campaign: String, creature: Creature, drafts: Drafts, change: Change, execute: Execute, setImage: SetImage) {
    val prefix = "$campaign/criatura/${creature.id}"
    var placed by remember { mutableStateOf(false) }
    var deleting by rememberSaveable { mutableStateOf(false) }
    val focus = LocalFocusManager.current

    fun edit(mutation: org.json.JSONObject.() -> Unit, done: (Boolean) -> Unit = {}) =
        change({ editCreature(it, creature.id, mutation) }, done)

    fun image(from: android.net.Uri?) = setImage(from) { snapshot, image -> editCreature(snapshot, creature.id) { put("image", image) } }

    val picker = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { from -> from?.let(::image) }

    CommitField(
        drafts, "$prefix/nome", creature.name, "Nome",
        { name, done -> edit({ put("name", name) }, done) },
        Modifier.fillMaxWidth(), maxChars = 100,
    )
    Text("Cor do pino")
    ColorRow(PIN_COLORS, creature.color) { edit({ put("color", it) }) }
    ButtonRow {
        QuietButton({ picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }) {
            Labeled(Lucide.Image, if (creature.hasImage) "Trocar a imagem" else "Imagem (opcional)")
        }
        if (creature.hasImage) QuietButton({ image(null) }) { Labeled(Lucide.ImageOff, "Tirar a imagem") }
    }
    MainButton({
        // sai do campo antes: o pino leva o que foi digitado
        focus.clearFocus()
        placed = false
        change({ placeCreature(it, newId(), creature.id) }) { placed = it }
    }) { Labeled(Lucide.MapPin, "Pôr no mapa") }
    if (placed) Text("Pino no centro do mapa.")
    MonsterSheetEditor(creature.sheet, drafts, prefix) { mutation, done ->
        change({ editCreatureSheet(it, creature.id, mutation) }, done)
    }
    QuietButton({ deleting = true }, danger = true) { Labeled(Lucide.Trash, "Apagar criatura") }
    if (deleting) {
        Confirm("Apagar “${creature.name}”?", "Apagar", {
            focus.clearFocus()
            execute(deleteCreature(creature.id)) {}
        }, { deleting = false }, danger = true) { Text("Não dá para desfazer.") }
    }
}
