package app.cantinho

import android.content.ClipData
import android.content.ClipboardManager
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.Checkbox
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray

/** Conta sem acesso: só o convite abre o app. */
@Composable
fun InviteStep(redeem: (String) -> Unit, signOut: () -> Unit) {
    var code by rememberSaveable { mutableStateOf("") }
    Column(
        Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BrandMark(72.dp)
        Text("Cantinho do RPG da Yoru", style = MaterialTheme.typography.headlineSmall)
        CodeField(code, "Código de convite") { code = it }
        MainButton({ redeem(code.filter(Char::isLetterOrDigit).uppercase()) }, Modifier.fillMaxWidth(), enabled = code.isNotBlank()) { Text("Liberar acesso") }
        QuietButton(signOut) { Text("Sair da conta") }
    }
}

private data class Person(val account: String, val name: String, val canInvite: Boolean, val admin: Boolean)

/** Convites do app, como Invites.tsx no PC. */
@Composable
fun AppInvites(admin: Boolean) {
    var code by rememberSaveable { mutableStateOf("") }
    var people by remember { mutableStateOf(emptyList<Person>()) }
    var failure by remember { mutableStateOf<String?>(null) }
    var changes by remember { mutableStateOf(0) }
    val scope = rememberCoroutineScope()
    suspend fun ask(action: String, arg: String = ""): Any? = try {
        failure = null
        withContext(Dispatchers.IO) { unwrap(Core.account(action, arg)) }
    } catch (e: CoreException) {
        failure = e.code
        null
    }
    LaunchedEffect(admin, changes) {
        val list = if (admin) ask("people") as? JSONArray else null
        if (list != null) {
            people = List(list.length()) {
                list.getJSONObject(it).run { Person(getString("account"), getString("name"), getBoolean("can_invite"), getBoolean("admin")) }
            }
        }
    }
    Column(Modifier.scrollWithBar(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        MainButton({ scope.launch { code = ask("new_invite") as? String ?: code } }) { Labeled(Lucide.Users, "Gerar convite") }
        if (code.isNotEmpty()) {
            val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
            OutlinedTextField(
                code,
                {},
                Modifier.fillMaxWidth(),
                readOnly = true,
                label = { Text("Convite para uma pessoa") },
                trailingIcon = {
                    TextButton({ clipboard.setPrimaryClip(ClipData.newPlainText("Convite", code)) }) { Labeled(Lucide.Copy, "Copiar") }
                },
            )
            Text("Vale uma vez. Para outra pessoa, gere outro.", style = MaterialTheme.typography.bodySmall)
        }
        if (people.isNotEmpty()) Text("Quem pode convidar", style = MaterialTheme.typography.titleSmall)
        people.forEach { who ->
            val set = { allow: Boolean ->
                scope.launch {
                    ask(if (allow) "allow" else "deny", who.account)
                    changes++
                }
                Unit
            }
            Row(Modifier.toggleable(who.canInvite, enabled = !who.admin, onValueChange = set).heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically) {
                Checkbox(who.canInvite, null, enabled = !who.admin)
                Text(who.name)
            }
        }
        failure?.let { Text(message(it), color = MaterialTheme.colorScheme.error) }
    }
}
