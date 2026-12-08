package app.cantinho

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

// Como apps/desktop/src/map/Tokens.tsx (TokenCard e AddToken).

/** O cartão de um pino. */
@Composable
fun PinCard(board: Board, token: Token, drafts: Drafts, change: Change, execute: Execute, onClose: () -> Unit, modifier: Modifier = Modifier) {
    var removing by rememberSaveable(token.id) { mutableStateOf(false) }
    val focus = LocalFocusManager.current

    // sai do campo antes: o que foi digitado é gravado antes do comando
    fun send(command: org.json.JSONObject) {
        focus.clearFocus()
        execute(command) {}
    }

    Column(modifier.verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(token.name, style = MaterialTheme.typography.titleMedium)
                Text(
                    if (token.hero) token.players.ifEmpty { "Herói" } else "Criatura do mestre",
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            TextButton(onClose) { Text("Fechar") }
        }
        if (board.handles(token)) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton({ send(lockToken(token.id, !token.locked)) }) { Text(if (token.locked) "Liberar" else "Fixar") }
                if (board.gm) {
                    OutlinedButton({
                        focus.clearFocus()
                        change({ editToken(it.view, token.id) { put("hidden", !getBoolean("hidden")) } }) {}
                    }) { Text(if (token.hidden) "Mostrar" else "Ocultar") }
                }
                OutlinedButton({ removing = true }) { Text("Tirar do mapa") }
            }
        }
        val sheet = token.sheet
        if (board.gm && sheet != null) {
            MonsterSheetEditor(
                sheet,
                drafts,
                "${board.campaign}/pino/${token.id}",
                Reveal(token.revealed) { key -> change({ toggleReveal(it.view, token.id, key) }) {} },
            ) { edit, done -> change({ editPinSheet(it.view, token.id, edit) }, done) }
        }
    }
    if (removing) {
        Confirm("Tirar “${token.name}” do mapa?", "Tirar", { send(deleteToken(token.id)) }, { removing = false }) {
            Text("O pino sai do mapa e da iniciativa.")
        }
    }
}

/** O botão de pôr um pino: o mestre cria criaturas, o jogador sem pino coloca o seu. */
@Composable
fun AddPin(board: Board, onCreate: (name: String, color: String, image: Uri?) -> Unit, onPlaceMine: (done: () -> Unit) -> Unit, modifier: Modifier) {
    if (board.gm) {
        NewMonster(onCreate, modifier)
    } else if (board.missingPin) {
        var placing by remember { mutableStateOf(false) }
        Button(
            {
                placing = true
                onPlaceMine { placing = false }
            },
            modifier,
            enabled = !placing,
        ) { Labeled(Lucide.UserRound, "Colocar meu pino") }
    }
}

@Composable
private fun NewMonster(onCreate: (name: String, color: String, image: Uri?) -> Unit, modifier: Modifier) {
    var asking by rememberSaveable { mutableStateOf(false) }
    var name by rememberSaveable { mutableStateOf("") }
    var color by rememberSaveable { mutableStateOf(PIN_COLORS.first()) }
    var image by rememberSaveable { mutableStateOf<String?>(null) }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { from -> from?.let { image = it.toString() } }

    // o mestre põe pinos com frequência, mas o botão não deve brigar com o mapa: tom secundário, como no PC
    FilledTonalButton(
        {
            name = ""
            image = null
            asking = true
        },
        modifier,
    ) { Labeled(Lucide.Plus, "Pino de criatura") }
    if (asking) {
        Confirm("Pino de criatura", "Colocar", { onCreate(name, color, image?.let(Uri::parse)) }, { asking = false }, enabled = name.isNotBlank()) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedTextField(name, { name = it.take(100) }, Modifier.fillMaxWidth(), label = { Text("Nome") }, singleLine = true)
                ColorRow(PIN_COLORS, color) { color = it }
                OutlinedButton({ picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }) {
                    Text(if (image == null) "Imagem (opcional)" else "Imagem escolhida · trocar")
                }
            }
        }
    }
}

/** As cores dos pinos; a primeira é a inicial do PC. */
val PIN_COLORS = listOf("#b75252", "#c97a2f", "#a8902c", "#30a060", "#2f8f9d", "#3070d0", "#8b73d8", "#c0558e", "#6b7280")

/** Uma fileira de cores prontas. */
@Composable
fun ColorRow(colors: List<String>, selected: String, onPick: (String) -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        colors.forEachIndexed { index, hex ->
            val ring = if (hex == selected) Ink else Color.Transparent
            Box(
                Modifier.size(40.dp)
                    .border(3.dp, ring, CircleShape)
                    .selectable(hex == selected) { onPick(hex) }
                    .semantics { contentDescription = "Cor ${index + 1}" }
                    .padding(6.dp)
                    .background(color(hex), CircleShape),
            )
        }
    }
}
