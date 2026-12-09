package app.cantinho

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp

// Como apps/desktop/src/game/InitiativePanel.tsx; só o mestre mexe.
@Composable
fun InitiativeScreen(campaign: String, initiative: Initiative, gm: Boolean, drafts: Drafts, change: Change, execute: Execute) {
    // "rolar" ou "limpar", esperando a confirmação
    var asking by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    val focus = LocalFocusManager.current
    val entries = initiative.entries

    // sai do campo antes: o valor digitado é gravado antes do comando
    fun send(command: org.json.JSONObject) {
        focus.clearFocus()
        execute(command) {}
    }

    // uma coluna comum: numa LazyColumn o campo seria descartado ao rolar
    Column(
        Modifier.fillMaxSize().scrollWithBar(rememberScrollState()).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text("Rodada ${initiative.round}", style = MaterialTheme.typography.titleMedium)
        Text(initiative.status)
        if (entries.isEmpty()) Empty("Ninguém na ordem de iniciativa.")
        entries.forEach { entry ->
            key(entry.id) {
                val turn = entry.id == initiative.current?.id
                val colors = if (turn) CardDefaults.cardColors(MaterialTheme.colorScheme.primaryContainer) else CardDefaults.cardColors()
                Card(Modifier.fillMaxWidth(), colors = colors) {
                    Row(Modifier.padding(horizontal = 12.dp, vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Box(Modifier.size(8.dp).background(entry.color?.let(::color) ?: MaterialTheme.colorScheme.outline, CircleShape))
                        Text(entry.name, Modifier.weight(1f))
                        if (gm) {
                            CommitField(
                                drafts,
                                "$campaign/iniciativa/${entry.id}",
                                "${entry.value}",
                                "Valor",
                                { text, done -> change({ setValue(it.view, entry.id, typedValue(text)) }, done) },
                                Modifier.width(88.dp),
                                keyboard = KeyboardType.Number,
                            )
                            IconAction(Lucide.Trash, "Tirar ${entry.name}", danger = true) {
                                focus.clearFocus()
                                change({ removeEntry(it.view, entry.id) }) {}
                            }
                        } else {
                            Text("${entry.value}", style = MaterialTheme.typography.titleMedium)
                        }
                    }
                }
            }
        }

        if (initiative.enemies.isNotEmpty()) {
            Text("Inimigos", style = MaterialTheme.typography.titleMedium)
            initiative.enemies.forEach { EnemyCard(it) }
        }

        if (gm) {
            // as ações de menos uso do combate ficam no menu, ao lado do avanço de turno
            val more = listOfNotNull(
                // há pinos: ou na ordem ou fora dela
                Action("Rolar todos os pinos", Lucide.Dices) { if (entries.isEmpty()) send(rollInitiative()) else asking = "rolar" }
                    .takeIf { initiative.free.isNotEmpty() || entries.any { it.color != null } },
                Action("Limpar combate", Lucide.RotateCcw, danger = true) { asking = "limpar" }.takeIf { entries.isNotEmpty() },
            )
            ButtonRow {
                if (initiative.running) {
                    QuietButton({ send(advanceInitiative(false)) }) { Labeled(Lucide.ChevronLeft, "Anterior") }
                    MainButton({ send(advanceInitiative(true)) }) { Labeled(Lucide.ChevronRight, "Próximo") }
                } else {
                    MainButton({ send(advanceInitiative(true)) }, enabled = entries.isNotEmpty()) { Labeled(Lucide.Swords, "Iniciar combate") }
                }
                if (more.isNotEmpty()) MoreMenu("Mais ações do combate", more)
            }
            AddEntry(campaign, initiative.free, change)
        }
    }
    asking?.let { what ->
        val roll = what == "rolar"
        Confirm(
            if (roll) "Rolar todos os pinos?" else "Limpar o combate?",
            if (roll) "Rolar" else "Limpar",
            { send(if (roll) rollInitiative() else clearInitiative()) },
            { asking = null },
            danger = !roll,
        ) { Text("A ordem atual se perde.") }
    }
}

@Composable
private fun AddEntry(campaign: String, free: List<Token>, change: Change) {
    var token by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    var name by rememberSaveable(campaign) { mutableStateOf("") }
    var value by rememberSaveable(campaign) { mutableStateOf("10") }
    var adding by remember { mutableStateOf(false) }
    val focus = LocalFocusManager.current
    val chosen = free.find { it.id == token }

    Text("Adicionar à ordem", style = MaterialTheme.typography.titleMedium)
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        FilterChip(chosen == null, { token = null }, { Text("Participante avulso") })
        free.forEach { FilterChip(it.id == token, { token = it.id }, { Text(it.name) }) }
    }
    if (chosen == null) {
        OutlinedTextField(name, { name = it.take(80) }, Modifier.fillMaxWidth(), label = { Text("Nome") }, singleLine = true)
    }
    // o valor e o botão que o usa, lado a lado
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        NumberField("Valor inicial", value) { value = it }
        QuietButton(
            {
                focus.clearFocus()
                adding = true
                val id = newId()
                val entry = chosen?.name ?: name
                val typed = typedValue(value)
                val pin = chosen?.id
                change({ addEntry(it.view, id, pin, entry, typed) }) { ok ->
                    adding = false
                    if (ok) {
                        token = null
                        name = ""
                    }
                }
            },
            Modifier.weight(1f),
            enabled = !adding && (chosen != null || name.isNotBlank()),
        ) { Labeled(Lucide.Plus, "Adicionar") }
    }
}

@Composable
private fun EnemyCard(enemy: Enemy) = Card(Modifier.fillMaxWidth()) {
    Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Row {
            Text(enemy.name, Modifier.weight(1f), style = MaterialTheme.typography.titleSmall)
            enemy.level?.let { Text("Nível $it") }
        }
        enemy.health?.let { (hp, max) ->
            Text("Vida $hp/$max")
            Bar(hp.toDouble(), max.toDouble())
        }
        enemy.lists.forEach { (title, details) ->
            Text(title, style = MaterialTheme.typography.labelMedium)
            details.forEach { (label, value) -> Text("$label: $value") }
        }
    }
}
