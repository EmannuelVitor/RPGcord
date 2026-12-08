package app.cantinho

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.FilterChip
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import org.json.JSONObject
import java.text.DateFormat
import java.util.Date
import java.util.Locale

/** Manda o comando ao núcleo; `done` roda quando ele responde, com ou sem sucesso. */
typealias Execute = (command: JSONObject, done: () -> Unit) -> Unit

// Como apps/desktop/src/game/DicePanel.tsx.
@Composable
fun DiceScreen(dice: Dice, gm: Boolean, execute: Execute) {
    val faces = remember { parseFaces(unwrap(Core.catalog())) }
    var sides by rememberSaveable { mutableIntStateOf(20) }
    var quantity by rememberSaveable { mutableStateOf("1") }
    var modifier by rememberSaveable { mutableStateOf("0") }
    var mode by rememberSaveable { mutableStateOf("sum") }
    var rolling by remember { mutableStateOf(false) }
    val spec = Spec(sides, quantity.toIntOrNull() ?: 1, modifier.toIntOrNull() ?: 0, mode)
    val time = remember { DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.SHORT, Locale.forLanguageTag("pt-BR")) }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                dice.character?.let { Mine(it, dice.status) }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    faces.forEach { FilterChip(it == sides, { sides = it }, { Text("d$it") }) }
                }
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    NumberField("Quantidade", quantity, Modifier.weight(1f)) { quantity = it }
                    NumberField("Modificador", modifier, Modifier.weight(1f)) { modifier = it }
                }
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    MODES.forEach { (key, label) -> FilterChip(key == mode, { mode = key }, { Text(label) }) }
                }
                Button(
                    {
                        rolling = true
                        execute(rollCommand(spec)) { rolling = false }
                    },
                    Modifier.fillMaxWidth(),
                    enabled = !rolling,
                ) { Text("Rolar ${spec.formula}") }
                if (dice.waiting > 0) {
                    Text("Rolagens aguardando o mestre: ${dice.waiting}", color = MaterialTheme.colorScheme.tertiary)
                }
                Text("Histórico", style = MaterialTheme.typography.titleMedium)
                if (dice.rolls.isEmpty()) Empty("Nenhuma rolagem ainda.")
            }
        }
        items(dice.rolls, key = { it.id }) { roll ->
            Card(Modifier.fillMaxWidth()) {
                Row(Modifier.padding(12.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Column(Modifier.weight(1f)) {
                        Text(roll.who, style = MaterialTheme.typography.titleSmall)
                        Text("${roll.spec.formula} · ${MODES[roll.spec.mode]}", color = MaterialTheme.colorScheme.onSurfaceVariant)
                        if (roll.results.size > 1) Text(roll.results.joinToString(prefix = "[", postfix = "]"), color = MaterialTheme.colorScheme.onSurfaceVariant)
                        Text(time.format(Date(roll.at)), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    // o resultado em destaque, como no PC
                    Surface(shape = MaterialTheme.shapes.small, color = MaterialTheme.colorScheme.secondaryContainer) {
                        Text(
                            "${roll.total}",
                            Modifier.widthIn(min = 56.dp).padding(horizontal = 10.dp, vertical = 4.dp),
                            style = MaterialTheme.typography.headlineMedium,
                            color = MaterialTheme.colorScheme.onSecondaryContainer,
                            fontFamily = FontFamily.Monospace,
                            textAlign = TextAlign.Center,
                        )
                    }
                    if (gm) TextButton({ execute(deleteRoll(roll.id)) {} }) { Text("Apagar") }
                }
            }
        }
    }
}

@Composable
private fun Mine(name: String, status: List<Status>) {
    Text(name, style = MaterialTheme.typography.titleMedium)
    status.forEach {
        Row {
            Text(it.label, Modifier.weight(1f))
            Text("${it.current}/${it.max}")
        }
        Bar(it.current.toDouble(), it.max.toDouble())
    }
}

@Composable
fun Bar(current: Double, max: Double) = LinearProgressIndicator(
    { if (max > 0) (current / max).toFloat() else 0f },
    Modifier.fillMaxWidth(),
    drawStopIndicator = {},
)

@Composable
private fun NumberField(label: String, value: String, modifier: Modifier, onChange: (String) -> Unit) = OutlinedTextField(
    value,
    onChange,
    modifier,
    label = { Text(label) },
    singleLine = true,
    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
)
