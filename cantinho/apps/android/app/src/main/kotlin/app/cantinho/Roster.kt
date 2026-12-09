package app.cantinho

import androidx.compose.foundation.layout.Row
import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import java.text.Collator
import java.util.Locale

// A lista de um catálogo do mestre: busca, novo item e escolha (como apps/desktop/src/prep/Roster.tsx).

/** `terms`: o que a busca olha além do nome e do detalhe. */
data class RosterItem(val id: String, val name: String, val detail: String, val terms: List<String> = emptyList())

private val PORTUGUESE = Locale("pt", "BR")

fun List<RosterItem>.matching(query: String): List<RosterItem> {
    val term = query.trim().lowercase(PORTUGUESE)
    val order = Collator.getInstance(PORTUGUESE)
    return filter { item -> (listOf(item.name, item.detail) + item.terms).any { term in it.lowercase(PORTUGUESE) } }
        .sortedWith { a, b -> order.compare(a.name, b.name) }
}

/** Para usar dentro de uma coluna rolável: a lista tem altura limitada e rola por dentro. */
@Composable
fun Roster(items: List<RosterItem>, selected: String?, create: String, empty: String, onSelect: (String) -> Unit, onCreate: () -> Unit) {
    var query by rememberSaveable { mutableStateOf("") }
    val shown = items.matching(query)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        OutlinedTextField(query, { query = it }, Modifier.weight(1f), label = { Text("Buscar") }, singleLine = true)
        MainButton(onCreate) { Labeled(Lucide.Plus, create) }
    }
    if (shown.isEmpty()) Empty(if (items.isEmpty()) empty else "Nada corresponde à busca.")
    Column(Modifier.heightIn(max = 220.dp).scrollWithBar(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        shown.forEach { item ->
            val picked = item.id == selected
            Surface(
                Modifier.fillMaxWidth().selectable(picked) { onSelect(item.id) },
                shape = MaterialTheme.shapes.medium,
                color = if (picked) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainer,
            ) {
                Column(Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) {
                    Text(item.name, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(item.detail, style = MaterialTheme.typography.bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}
