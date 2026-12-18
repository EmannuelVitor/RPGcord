package app.cantinho

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

@Composable
private fun Providers(signIn: (String) -> Unit) {
    MainButton({ signIn("google") }, Modifier.fillMaxWidth()) { Text("Entrar com Google") }
    QuietButton({ signIn("discord") }) { Text("Entrar com Discord") }
}

/** A entrada: o app é só para convidados, então primeiro a conta. */
@Composable
fun SignInStep(state: AccountState, signIn: (String) -> Unit, cancel: () -> Unit) {
    Column(
        Modifier.fillMaxSize(),
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        BrandMark(72.dp)
        Text("Cantinho do RPG da Yoru", style = MaterialTheme.typography.headlineSmall)
        if (state is AccountState.Waiting) {
            Text("Termine o login no navegador.", color = MaterialTheme.colorScheme.onSurfaceVariant)
            QuietButton(cancel) { Text("Cancelar") }
        } else {
            Text("O Cantinho é só para convidados. Entre para continuar.", color = MaterialTheme.colorScheme.onSurfaceVariant)
            Providers(signIn)
        }
    }
}

/** O que o menu do início oferece, conforme a conta. */
fun accountActions(state: AccountState, model: AccountViewModel): List<Action> = when (state) {
    AccountState.Unavailable -> emptyList()
    AccountState.SignedOut -> listOf(Action("Entrar na conta", Lucide.LogIn) { model.choosing = true })
    AccountState.Waiting -> listOf(Action("Cancelar login", Lucide.LogIn) { model.cancel() })
    is AccountState.SignedIn -> listOfNotNull(
        Action("Convites", Lucide.Users) { model.inviting = true }.takeIf { state.access.canInvite },
        Action("Sair da conta", Lucide.LogOut) { model.signOut() },
        Action("Excluir conta", Lucide.Trash, danger = true) { model.deleting = true },
    )
}

@Composable
fun AccountDialogs(model: AccountViewModel) {
    if (model.choosing) {
        Confirm("Entrar na sua conta", "Fechar", { model.choosing = false }, { model.choosing = false }) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Providers {
                    model.choosing = false
                    model.signIn(it)
                }
            }
        }
    }
    if (model.inviting) {
        val signed = model.state.collectAsState().value as? AccountState.SignedIn
        Confirm("Convites", "Fechar", { model.inviting = false }, { model.inviting = false }) {
            AppInvites(signed?.access?.admin == true)
        }
    }
    if (model.deleting) {
        Confirm("Excluir a conta?", "Excluir", { model.deleting = false; model.delete() }, { model.deleting = false }, danger = true) {
            Text("Sua conta será apagada. As campanhas deste aparelho continuam aqui.")
        }
    }
}
