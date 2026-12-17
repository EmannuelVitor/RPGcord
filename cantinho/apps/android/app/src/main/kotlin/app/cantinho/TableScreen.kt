package app.cantinho

import android.content.ClipData
import android.content.ClipboardManager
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
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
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

// A conexão e quem está na mesa, como apps/desktop/src/table (NetworkSection, TablePanel e Joining).

/** Pede algo ao núcleo; a resposta é o JSON de sempre. */
typealias Ask = (() -> String) -> Unit

/** Roda a ação, perguntando antes se ela for fechar a conexão aberta. */
typealias Guard = (() -> Unit) -> Unit

/** Volta a uma mesa de jogador pelo caminho por onde entrei. */
fun reconnect(item: Campaign): String =
    if (item.internet) Core.cloud("reconnect_online", item.id, "") else Core.reconnect(item.id)

/** A pergunta antes de agir (ui/Dialog.tsx no PC); `danger` quando a ação apaga ou desfaz algo. */
@Composable
fun Confirm(title: String, confirm: String, onConfirm: () -> Unit, onDismiss: () -> Unit, enabled: Boolean = true, danger: Boolean = false, content: @Composable () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = content,
        confirmButton = { MainButton({ onConfirm(); onDismiss() }, enabled = enabled, danger = danger) { Text(confirm) } },
        dismissButton = { QuietButton(onDismiss) { Text("Cancelar") } },
        shape = MaterialTheme.shapes.large,
    )
}

@Composable
fun CodeField(code: String, label: String, action: (@Composable () -> Unit)? = null, onChange: (String) -> Unit) {
    OutlinedTextField(
        code,
        onChange,
        Modifier.fillMaxWidth(),
        label = { Text(label) },
        trailingIcon = action,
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
        Text(statusText(player?.status ?: "connecting", player?.internet == true), style = MaterialTheme.typography.headlineSmall)
        if (player != null && !player.internet) {
            Text("Seu número de conferência. O mestre vê o mesmo antes de aceitar.")
            BigNumber(player.number)
        }
        QuietButton(onCancel) { Labeled(Lucide.X, "Cancelar") }
    }
}

/** `busy`: a última tentativa de abrir achou a porta ocupada. */
@Composable
fun TableScreen(home: Home, item: Campaign, board: Board?, busy: Boolean, ask: Ask, guard: Guard) {
    Column(Modifier.fillMaxSize().scrollWithBar(rememberScrollState()).padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Text("Conexão", style = MaterialTheme.typography.titleMedium)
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
    QuietButton({ open = true }) { Labeled(Lucide.Pencil, "Renomear campanha") }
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
        MainButton({ ask { Core.cloud("open_online", item.id, "") } }) { Labeled(Lucide.Wifi, "Abrir pela internet") }
        QuietButton({ ask { Core.openNetwork(item.id) } }) { Labeled(Lucide.Wifi, "Abrir na rede local") }
        if (busy) {
            Warning("Dá para usar outra porta, mas o código muda e os jogadores precisam do novo.")
            QuietButton({
                ask {
                    unwrap(Core.forgetPort(item.id))
                    Core.openNetwork(item.id)
                }
            }) { Text("Abrir com outra porta") }
        }
        return
    }
    if (net.internet) {
        Text("Aberta pela internet", style = MaterialTheme.typography.titleSmall, color = Ok)
        Text("Mantenha o Cantinho aberto na tela enquanto durar a sessão.", style = MaterialTheme.typography.bodySmall)
        Invite(item.id, net.connected.size, ask)
        QuietButton({ ask(Core::disconnect) }) { Labeled(Lucide.WifiOff, "Fechar a mesa") }
        return
    }
    if (net.localOnly) Warning("Sem rede local neste aparelho: só ele mesmo consegue entrar com este código.")
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    // o código num campo só de leitura (dá para selecionar), com o Copiar grudado nele
    OutlinedTextField(
        net.code,
        {},
        Modifier.fillMaxWidth(),
        readOnly = true,
        label = { Text("Código de entrada") },
        singleLine = true,
        textStyle = LocalTextStyle.current.copy(fontFamily = FontFamily.Monospace),
        trailingIcon = {
            TextButton({ clipboard.setPrimaryClip(ClipData.newPlainText("Código da mesa", net.code)) }) { Labeled(Lucide.Copy, "Copiar") }
        },
    )
    Text("Os jogadores só alcançam a mesa com o Cantinho aberto na tela.", style = MaterialTheme.typography.bodySmall)
    QuietButton({ ask(Core::disconnect) }) { Labeled(Lucide.WifiOff, "Fechar na rede") }
    net.waiting.forEach { who ->
        Card(Modifier.fillMaxWidth()) {
            Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                Text("${who.name} quer entrar", style = MaterialTheme.typography.titleSmall)
                Text("Confira o número:")
                BigNumber(who.number)
                ButtonRow {
                    MainButton({ ask { Core.accept(who.id) } }) { Labeled(Lucide.Check, "Aceitar") }
                    QuietButton({ ask { Core.reject(who.id) } }) { Labeled(Lucide.X, "Recusar") }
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
        Text(statusText(net?.status.orEmpty(), net?.internet == true), style = MaterialTheme.typography.titleSmall, color = tone)
    }
    if (net?.status == "waiting") BigNumber(net.number)
    if (net?.online != null) {
        QuietButton({ ask(Core::disconnect) }) { Labeled(Lucide.Unplug, "Desconectar") }
        return
    }
    if (home.pending > 0) Warning("O que você fez está na fila e vai quando a conexão voltar (${home.pending}).")
    if (item.hasCode || item.internet) {
        MainButton({ connect { reconnect(item) } }) { Labeled(Lucide.RefreshCw, if (net?.status == "elsewhere") "Jogar aqui" else "Reconectar") }
    }
    if (item.internet) return
    // o botão fica dentro do campo do código que ele usa
    CodeField(code, "Código novo, se o endereço do mestre mudou", {
        TextButton({ connect { Core.join(code) } }, enabled = code.isNotBlank()) { Labeled(Lucide.Plug, "Conectar") }
    }) { code = it }
}

/** `net`: a mesa aberta por mim, para dizer quem está conectado. */
@Composable
private fun Members(net: Net.Master?, item: Campaign, members: List<Member>, ask: Ask) {
    var removing by rememberSaveable { mutableStateOf<String?>(null) }
    var block by rememberSaveable { mutableStateOf(false) }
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
                IconAction(Lucide.UserMinus, "Remover ${member.name}", danger = true) {
                    block = false
                    removing = member.id
                }
            }
        }
    }
    members.find { it.id == removing }?.let { member ->
        Confirm("Remover ${member.name}?", "Remover", { ask { Core.cloud(if (block) "block" else "remove", item.id, member.id) } }, { removing = null }, danger = true) {
            Column {
                Text("A pessoa perde o acesso à mesa. Para voltar, precisa entrar de novo.")
                Row(Modifier.toggleable(block) { block = it }.heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
                    Checkbox(block, null)
                    Text("Remover e bloquear (só vale para quem entrou pela internet)", Modifier.padding(start = 8.dp))
                }
            }
        }
    }
}
