package app.cantinho

import android.content.ClipData
import android.content.ClipboardManager
import org.json.JSONObject
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.unit.dp

// A rede local e quem está na mesa, como apps/desktop/src/table (NetworkSection, TablePanel e Joining).

/** Pede algo ao núcleo; a resposta é o JSON de sempre. */
typealias Ask = (() -> String) -> Unit

/** Roda a ação, perguntando antes se ela for fechar a conexão aberta. */
typealias Guard = (() -> Unit) -> Unit

@Composable
fun Confirm(title: String, confirm: String, onConfirm: () -> Unit, onDismiss: () -> Unit, enabled: Boolean = true, content: @Composable () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = content,
        confirmButton = { TextButton({ onConfirm(); onDismiss() }, enabled = enabled) { Text(confirm) } },
        dismissButton = { TextButton(onDismiss) { Text("Cancelar") } },
    )
}

@Composable
fun CodeField(code: String, label: String, onChange: (String) -> Unit) {
    OutlinedTextField(
        code,
        onChange,
        Modifier.fillMaxWidth(),
        label = { Text(label) },
        keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Characters, autoCorrectEnabled = false),
    )
}

@Composable
private fun BigNumber(number: String) =
    Text(number, style = MaterialTheme.typography.headlineMedium, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSecondaryContainer)

@Composable
private fun Warning(text: String) = Text(text, color = MaterialTheme.colorScheme.tertiary)

/** Entre mandar o código e ser aceito. */
@Composable
fun Joining(net: Net?, onCancel: () -> Unit) {
    BackHandler(onBack = onCancel)
    val player = net as? Net.Player
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically), horizontalAlignment = Alignment.CenterHorizontally) {
        BrandMark(72.dp)
        Text(statusText(player?.status ?: "connecting"), style = MaterialTheme.typography.headlineSmall)
        if (player != null) {
            Text("Seu número de conferência. O mestre vê o mesmo antes de aceitar.")
            BigNumber(player.number)
        }
        OutlinedButton(onCancel) { Text("Cancelar") }
    }
}

/** `busy`: a última tentativa de abrir achou a porta ocupada. */
@Composable
fun TableScreen(home: Home, item: Campaign, board: Board?, busy: Boolean, ask: Ask, guard: Guard) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text("Rede local", style = MaterialTheme.typography.titleMedium)
        if (item.gm) Hosting(home.net, item, busy, ask) else Playing(home, item, ask, guard)
        if (board != null) {
            Members(netOf(home.net, item) as? Net.Master, item, board.members, ask)
            if (item.gm) Renaming(board, ask)
        }
    }
}

@Composable
private fun Renaming(board: Board, ask: Ask) {
    var open by rememberSaveable { mutableStateOf(false) }
    OutlinedButton({ open = true }) { Text("Renomear campanha") }
    if (open) {
        CampaignDialog("Renomear campanha", "Salvar", board.name, board.description, { name, description ->
            ask { Core.execute(board.campaign, renameCampaign(name, description).toString()) }
        }) { open = false }
    }
}

@Composable
private fun Hosting(open: Net?, item: Campaign, busy: Boolean, ask: Ask) {
    val net = netOf(open, item) as? Net.Master
    if (net == null) {
        Text("A mesa está fechada: ninguém entra nem recebe mudanças.")
        if (open != null) Warning("Abrir aqui fecha a outra conexão.")
        Button({ ask { Core.openNetwork(item.id) } }) { Text("Abrir na rede") }
        if (busy) {
            Warning("Dá para usar outra porta, mas o código muda e os jogadores precisam do novo.")
            OutlinedButton({
                ask {
                    unwrap(Core.forgetPort(item.id))
                    Core.openNetwork(item.id)
                }
            }) { Text("Abrir com outra porta") }
        }
        return
    }
    if (net.localOnly) Warning("Sem rede local neste aparelho: só ele mesmo consegue entrar com este código.")
    Text("Código de entrada")
    SelectionContainer { Text(net.code, fontFamily = FontFamily.Monospace) }
    Text("Os jogadores só alcançam a mesa com o Cantinho aberto na tela.", style = MaterialTheme.typography.bodySmall)
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        OutlinedButton({ clipboard.setPrimaryClip(ClipData.newPlainText("Código da mesa", net.code)) }) { Text("Copiar") }
        OutlinedButton({ ask(Core::disconnect) }) { Text("Fechar na rede") }
    }
    net.waiting.forEach { who ->
        Card(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("${who.name} quer entrar", style = MaterialTheme.typography.titleSmall)
                Text("Confira o número:")
                BigNumber(who.number)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button({ ask { Core.accept(who.id) } }) { Text("Aceitar") }
                    OutlinedButton({ ask { Core.reject(who.id) } }) { Text("Recusar") }
                }
            }
        }
    }
}

@Composable
private fun Playing(home: Home, item: Campaign, ask: Ask, guard: Guard) {
    var code by rememberSaveable { mutableStateOf("") }
    val net = netOf(home.net, item) as? Net.Player
    // só pergunta quando a conexão aberta é de outra mesa
    fun connect(action: () -> String) = if (net == null) guard { ask(action) } else ask(action)
    val tone = if (net?.online != null) Ok else Warn
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Surface(Modifier.size(8.dp), shape = CircleShape, color = tone) {}
        Text(statusText(net?.status.orEmpty()), style = MaterialTheme.typography.titleSmall, color = tone)
    }
    if (net?.status == "waiting") BigNumber(net.number)
    if (net?.online != null) {
        OutlinedButton({ ask(Core::disconnect) }) { Text("Desconectar") }
        return
    }
    if (home.pending > 0) Warning("O que você fez está na fila e vai quando a conexão voltar (${home.pending}).")
    if (item.hasCode) Button({ connect { Core.reconnect(item.id) } }) { Text("Reconectar") }
    CodeField(code, "Código novo, se o endereço do mestre mudou") { code = it }
    OutlinedButton({ connect { Core.join(code) } }, enabled = code.isNotBlank()) { Text("Conectar") }
}

/** `net`: a mesa aberta por mim, para dizer quem está conectado. */
@Composable
private fun Members(net: Net.Master?, item: Campaign, members: List<Member>, ask: Ask) {
    var removing by rememberSaveable { mutableStateOf<String?>(null) }
    Text("Participantes", style = MaterialTheme.typography.titleMedium)
    members.forEach { member ->
        val about = listOfNotNull(
            "mestre".takeIf { member.gm },
            "você".takeIf { member.you },
            net?.takeUnless { member.gm }?.let { if (member.id in it.connected) "conectado" else "fora" },
        )
        Row(Modifier.heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
            // a inicial, como no PC; o ponto verde é quem está conectado agora
            Box {
                Surface(Modifier.size(36.dp), shape = CircleShape, color = MaterialTheme.colorScheme.secondaryContainer) {
                    Box(contentAlignment = Alignment.Center) {
                        Text(member.name.take(1).uppercase(), style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.onSecondaryContainer)
                    }
                }
                if (net != null && !member.gm) {
                    val on = member.id in net.connected
                    Surface(
                        Modifier.align(Alignment.BottomEnd).size(12.dp),
                        shape = CircleShape,
                        color = if (on) Ok else MaterialTheme.colorScheme.outline,
                        border = BorderStroke(2.dp, MaterialTheme.colorScheme.background),
                    ) {}
                }
            }
            Column(Modifier.weight(1f).padding(start = 12.dp)) {
                Text(member.name)
                if (about.isNotEmpty()) Text(about.joinToString(" · "), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (item.gm && !member.gm) {
                TextButton({ removing = member.id }, colors = ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.error)) { Text("Remover") }
            }
        }
    }
    members.find { it.id == removing }?.let { member ->
        val command = JSONObject().put("type", "remove_member").put("player", member.id).toString()
        Confirm("Remover ${member.name}?", "Remover", { ask { Core.execute(item.id, command) } }, { removing = null }) {
            Text("A pessoa perde o acesso à mesa. Para voltar, precisa pedir para entrar de novo.")
        }
    }
}
