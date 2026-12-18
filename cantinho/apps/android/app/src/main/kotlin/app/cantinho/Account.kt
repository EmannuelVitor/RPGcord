package app.cantinho

import android.app.Application
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import org.json.JSONObject

sealed interface AccountState {
    data object Unavailable : AccountState
    data object SignedOut : AccountState
    data object Waiting : AccountState
    data class SignedIn(val name: String, val access: Grant = Grant()) : AccountState
}

data class Grant(val allowed: Boolean = false, val canInvite: Boolean = false, val admin: Boolean = false)

enum class Step { CHOOSE, INVITE, NAME, DONE }

/** O que a entrada mostra, como step.ts no PC. */
fun entryStep(account: AccountState, name: String?) = when {
    account == AccountState.SignedOut || account == AccountState.Waiting -> Step.CHOOSE
    account is AccountState.SignedIn && !account.access.allowed -> Step.INVITE
    name == null -> Step.NAME
    else -> Step.DONE
}

fun parseAccount(json: JSONObject): AccountState = when (json.getString("state")) {
    "signed_out" -> AccountState.SignedOut
    "waiting" -> AccountState.Waiting
    "signed_in" -> AccountState.SignedIn(
        json.getJSONObject("profile").getString("name"),
        json.optJSONObject("access").let { Grant(it?.optBoolean("allowed") == true, it?.optBoolean("can_invite") == true, it?.optBoolean("admin") == true) },
    )
    else -> AccountState.Unavailable
}

class AccountViewModel(private val app: Application) : AndroidViewModel(app) {
    private val _state = MutableStateFlow<AccountState>(AccountState.Unavailable)
    val state: StateFlow<AccountState> = _state

    private val _error = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = _error

    /** A janela aberta pelo menu; aqui para sobreviver ao giro. */
    var choosing by mutableStateOf(false)
    var deleting by mutableStateOf(false)
    var inviting by mutableStateOf(false)

    init {
        Core.account("open", app.filesDir.path)
        refresh()
        // sem internet a pessoa continua logada; só uma sessão recusada muda a tela
        viewModelScope.launch(Dispatchers.IO) {
            Core.account("resume", "")
            refresh()
        }
    }

    fun refresh() {
        _state.value = parseAccount(unwrap(Core.account("state", "")) as JSONObject)
    }

    private fun run(action: String, arg: String = "") {
        viewModelScope.launch(Dispatchers.IO) {
            _error.value = null
            try {
                unwrap(Core.account(action, arg))
            } catch (e: CoreException) {
                _error.value = e.code
            }
            refresh()
        }
    }

    fun signIn(provider: String) {
        _error.value = null
        try {
            val url = unwrap(Core.account("begin", provider)) as String
            app.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        } catch (e: CoreException) {
            _error.value = e.code
        } catch (e: ActivityNotFoundException) {
            Core.account("cancel", "")
            _error.value = "storage"
        }
        refresh()
    }

    fun finish(url: String) = run("finish", url)
    fun cancel() = run("cancel")
    fun signOut() = run("sign_out")
    fun redeem(code: String) = run("redeem", code)
    fun delete() = run("delete")

    fun clearError() {
        _error.value = null
    }
}
