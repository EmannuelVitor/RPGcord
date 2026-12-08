package app.cantinho

import androidx.compose.material3.Icon
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import org.json.JSONObject

// Como apps/desktop/src/prep/MonsterSheetEditor.tsx; os limites são do núcleo.

/** Muda a ficha que estiver gravada na hora; `done` diz se gravou. */
typealias EditSheet = (change: JSONObject.() -> Unit, done: (Boolean) -> Unit) -> Unit

/** Só nos pinos: o que os jogadores veem. */
class Reveal(val keys: Set<String>, val toggle: (String) -> Unit)

/** Para usar dentro de uma coluna rolável. */
@Composable
fun MonsterSheetEditor(sheet: MonsterSheet, drafts: Drafts, prefix: String, reveal: Reveal? = null, edit: EditSheet) {
    @Composable
    fun Eye(key: String, what: String) {
        if (reveal == null) return
        val shown = key in reveal.keys
        FilterChip(
            shown,
            { reveal.toggle(key) },
            { Text(if (shown) "Visível" else "Oculto") },
            Modifier.semantics { contentDescription = "${if (shown) "Ocultar" else "Revelar"} $what" },
            leadingIcon = { Icon(if (shown) Lucide.Eye else Lucide.EyeOff, null, Modifier.size(16.dp)) },
        )
    }

    @Composable
    fun NumberInput(key: String, value: Long, label: String, modifier: Modifier) = CommitField(
        drafts,
        "$prefix/$key",
        "$value",
        label,
        { text, done -> edit({ put(key, typedValue(text)) }, done) },
        modifier,
        keyboard = KeyboardType.Number,
    )

    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        NumberInput("level", sheet.level, "Nível", Modifier.weight(1f))
        Eye("level", "o nível")
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        NumberInput("hp", sheet.hp, "Vida atual", Modifier.weight(1f))
        NumberInput("maxHp", sheet.maxHp, "Vida máxima", Modifier.weight(1f))
        Eye("health", "a vida")
    }
    DETAIL_LISTS.forEach { list ->
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(list.title, Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
            QuietButton({
                val id = newId()
                edit({ addDetail(list, id) }) {}
            }, Modifier.semantics { contentDescription = "Adicionar em ${list.title}" }) { Labeled(Lucide.Plus, "Adicionar") }
        }
        sheet.lists[list.key].orEmpty().forEach { detail ->
            key(detail.id) {
                @Composable
                fun Input(part: String, value: String, label: String, maxChars: Int, lines: Int = 1) = CommitField(
                    drafts,
                    "$prefix/${detail.id}/$part",
                    value,
                    label,
                    { text, done -> edit({ setDetail(list.key, detail.id, part, text) }, done) },
                    Modifier.fillMaxWidth(),
                    maxChars = maxChars,
                    lines = lines,
                )
                Input("label", detail.label, "Nome", 80)
                Input("value", detail.value, "Descrição", 2000, 2)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Eye("${list.prefix}:${detail.id}", detail.label)
                    IconAction(Lucide.Trash, "Tirar ${detail.label}", danger = true) { edit({ removeDetail(list.key, detail.id) }) {} }
                }
            }
        }
    }
}
