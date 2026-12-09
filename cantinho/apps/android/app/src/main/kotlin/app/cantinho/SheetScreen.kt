package app.cantinho

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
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
import org.json.JSONObject

/** Manda o comando montado sobre o que está gravado agora; `done` diz se gravou. */
typealias Change = (command: (snapshot: JSONObject) -> JSONObject, done: (Boolean) -> Unit) -> Unit

val JSONObject.view: JSONObject get() = getJSONObject("view")

// Como apps/desktop/src/game/SheetPanel.tsx.
@Composable
fun SheetScreen(campaign: String, sheets: Sheets, drafts: Drafts, change: Change, execute: Execute) {
    var selected by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    var onScreen by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    // o alvo é guardado: a ficha mostrada pode mudar com a pergunta aberta
    var deleting by rememberSaveable(campaign) { mutableStateOf<String?>(null) }
    var creating by remember { mutableStateOf(false) }
    val focus = LocalFocusManager.current
    val character = sheets.shown(selected, onScreen)
    // a que apareceu fica, para a ficha de outra pessoa não tomar o lugar dela
    SideEffect { onScreen = character?.id }
    // uma coluna comum: numa LazyColumn o campo seria descartado ao rolar
    Column(
        Modifier.fillMaxSize().scrollWithBar(rememberScrollState()).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        // as fichas e o botão de criar dividem a linha
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), itemVerticalAlignment = Alignment.CenterVertically) {
            sheets.characters.forEach {
                FilterChip(it.id == character?.id, { selected = it.id }, { Text(it.title) })
            }
            if (sheets.canCreate) MainButton(
                {
                    val id = newId()
                    val name = if (sheets.gm) "Novo personagem" else sheets.players.find { it.id == sheets.you }?.name ?: "Herói"
                    creating = true
                    selected = id
                    execute(createCharacter(id, name)) { creating = false }
                },
                enabled = !creating,
            ) { Labeled(Lucide.Plus, if (sheets.gm) "Nova ficha" else "Criar minha ficha") }
        }
        if (sheets.waiting) Text("Há mudanças na ficha aguardando o mestre.", color = MaterialTheme.colorScheme.tertiary)
        if (character == null) {
            Empty("Nenhuma ficha ainda.")
            return@Column
        }

        val editable = sheets.canEdit(character)
        key(character.id) {
            Text(sheets.template, style = MaterialTheme.typography.bodySmall)
            CommitField(
                drafts,
                "$campaign/${character.id}",
                character.name,
                "Nome do personagem",
                { name, done -> change({ renameCharacter(character.id, name) }, done) },
                Modifier.fillMaxWidth(),
                enabled = editable,
                maxChars = 100,
            )
            CATEGORIES.forEach { (category, title) ->
                val fields = sheets.fields.filter { it.category == category }
                if (fields.isEmpty()) return@forEach
                Text(title, style = MaterialTheme.typography.titleMedium)
                // os números ficam lado a lado; texto e caixas tomam a linha toda
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    fields.forEach { field ->
                        key(field.id, field.type) {
                            SheetField(field, character.values[field.id], editable, drafts, "$campaign/${character.id}/${field.id}") { next, done ->
                                change({ fieldCommand(it.view, character.id, field.id, next) }, done)
                            }
                        }
                    }
                }
            }
        }

        if (sheets.gm) {
            Text("Quem joga", style = MaterialTheme.typography.titleMedium)
            sheets.players.forEach { player ->
                Check(player.name, player.character == character.id) { on ->
                    execute(linkCharacter(player.id, character.id.takeIf { on })) {}
                }
            }
        }
        if (sheets.canDelete(character)) {
            QuietButton({
                // sai do campo antes: o que foi digitado é gravado antes de apagar
                focus.clearFocus()
                deleting = character.id
            }, danger = true) { Labeled(Lucide.Trash, "Apagar ficha") }
        }
    }
    sheets.characters.find { it.id == deleting }?.let { doomed ->
        Confirm("Apagar a ficha “${doomed.title}”?", "Apagar", { execute(deleteCharacter(doomed.id)) {} }, { deleting = null }, danger = true) {
            Text("O pino desta ficha sai do mapa. Não dá para desfazer.")
        }
    }
}

/** Grava um campo; a mudança se calcula sobre o valor que estiver gravado na hora. */
private typealias SetField = (change: (now: Any?) -> Any, done: (Boolean) -> Unit) -> Unit

@Composable
private fun SheetField(field: Field, value: Any?, enabled: Boolean, drafts: Drafts, key: String, set: SetField) {
    @Composable
    fun Input(key: String, label: String, shown: String, modifier: Modifier, lines: Int = 1, maxChars: Int = 500, keyboard: KeyboardType = KeyboardType.Text, write: Write) =
        CommitField(drafts, key, shown, label, write, modifier, enabled, field.placeholder, maxChars = maxChars, lines = lines, keyboard = keyboard)

    fun writeNumber(next: (now: Any?, typed: Double) -> Any): Write = { text, done ->
        val typed = typedNumber(text)
        // não é número: o rascunho sai e o valor gravado volta
        if (typed == null) done(true) else set({ next(it, typed) }, done)
    }
    val plain = writeNumber { _, typed -> typed }

    @Composable
    fun NumberInput(key: String, label: String, shown: Any?, modifier: Modifier, write: Write) =
        Input(key, label, shownNumber(shown), modifier, keyboard = KeyboardType.Number, write = write)

    Column {
        when (field.type) {
            "checkbox" -> Check(field.label, value == true, enabled) { on -> set({ on }) {} }
            "number" -> NumberInput(key, field.label, value, Modifier, plain)
            "counter" -> Row(verticalAlignment = Alignment.CenterVertically) {
                fun step(by: Int) {
                    // o que está digitado vale antes do passo
                    drafts.commit(key, plain)
                    set({ number(it) + by }) {}
                }
                // o contador numa peça só, como no PC: menos, o valor e mais
                IconAction(Lucide.Minus, "Diminuir ${field.label}", enabled = enabled) { step(-1) }
                NumberInput(key, field.label, value, Modifier, plain)
                IconAction(Lucide.Plus, "Aumentar ${field.label}", enabled = enabled) { step(1) }
            }
            "status" -> {
                val status = value as? JSONObject
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    NumberInput("$key/current", field.label, status?.opt("current"), Modifier, writeNumber { now, typed -> statusWith(now, "current", typed) })
                    NumberInput("$key/max", "Máximo", status?.opt("max"), Modifier, writeNumber { now, typed -> statusWith(now, "max", typed) })
                }
                Bar(number(status?.opt("current")), number(status?.opt("max")))
            }
            else -> {
                val long = field.type == "richtext"
                Input(key, field.label, value as? String ?: "", Modifier.fillMaxWidth(), if (long) 4 else 1, if (long) 20000 else 500) { text, done ->
                    set({ text }, done)
                }
            }
        }
        field.formula?.let { Text("Fórmula: $it", style = MaterialTheme.typography.bodySmall) }
    }
}
