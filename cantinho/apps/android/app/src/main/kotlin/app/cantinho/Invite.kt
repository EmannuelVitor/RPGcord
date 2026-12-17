package app.cantinho

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray

/** O convite da mesa pela internet e quem o mestre bloqueou, como Invite.tsx no PC. */
@Composable
fun Invite(campaign: String, members: Int, ask: Ask) {
    var code by remember(campaign) { mutableStateOf<String?>(null) }
    var unblocked by remember { mutableStateOf(0) }
    val scope = rememberCoroutineScope()
    fun show(arg: String) {
        scope.launch {
            val reply = withContext(Dispatchers.IO) { Core.cloud("invite", campaign, arg) }
            // o erro segue pelo caminho de sempre, para aparecer no aviso
            try {
                code = unwrap(reply) as String
            } catch (_: CoreException) {
                ask { reply }
            }
        }
    }
    val current = code
    if (current == null) {
        MainButton({ show("") }) { Labeled(Lucide.Users, "Convidar") }
    } else {
        val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
        OutlinedTextField(
            current,
            {},
            readOnly = true,
            label = { Text("Código de convite") },
            singleLine = true,
            textStyle = LocalTextStyle.current.copy(fontFamily = FontFamily.Monospace),
            trailingIcon = {
                TextButton({ clipboard.setPrimaryClip(ClipData.newPlainText("Convite", current)) }) { Labeled(Lucide.Copy, "Copiar") }
            },
        )
        QuietButton({ show("fresh") }) { Labeled(Lucide.RefreshCw, "Gerar novo") }
        Text("Ao gerar um novo, este para de valer. Quem já entrou continua.", style = MaterialTheme.typography.bodySmall)
    }
    // quem entra ou sai da mesa pode ter mudado a lista
    val blocked by produceState(emptyList<Pair<String, String>>(), campaign, members, unblocked) {
        value = withContext(Dispatchers.IO) {
            try {
                val list = unwrap(Core.cloud("blocked", campaign, "")) as JSONArray
                List(list.length()) { list.getJSONObject(it).run { getString("account") to getString("name") } }
            } catch (_: CoreException) {
                value
            }
        }
    }
    if (blocked.isNotEmpty()) Text("Bloqueados", style = MaterialTheme.typography.titleSmall)
    blocked.forEach { (account, name) ->
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(name, Modifier.weight(1f))
            TextButton({
                scope.launch {
                    val reply = withContext(Dispatchers.IO) { Core.cloud("unblock", campaign, account) }
                    ask { reply }
                    unblocked++
                }
            }) { Text("Desbloquear") }
        }
    }
}
