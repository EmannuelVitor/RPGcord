package app.cantinho

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.onStart
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject

/** A campanha aberta; `reading` conta as leituras, para a tela tentar de novo o que faltava. */
data class Opened(val campaign: String, val board: Board?, val reading: Int)

class CantinhoViewModel(app: Application) : AndroidViewModel(app) {
    private val _home = MutableStateFlow<Home?>(null)
    val home: StateFlow<Home?> = _home

    private val _error = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = _error

    private val _opened = MutableStateFlow<Opened?>(null)
    val opened: StateFlow<Opened?> = _opened

    /** Entre mandar o código e ser aceito. */
    private val _joining = MutableStateFlow(false)
    val joining: StateFlow<Boolean> = _joining

    /** A cópia escolhida que espera confirmação para substituir uma campanha. */
    private val _replacing = MutableStateFlow<ByteArray?>(null)
    val replacing: StateFlow<ByteArray?> = _replacing

    /** A ação que espera a pessoa aceitar fechar a conexão aberta; aqui para a pergunta sobreviver ao giro. */
    var switching by mutableStateOf<(() -> Unit)?>(null)

    /** O modelo de ficha que espera confirmação; aqui pelo mesmo motivo. */
    var replacingTemplate by mutableStateOf<TemplateChange?>(null)

    /** O código de um link de convite, até a lista de campanhas o mostrar. */
    var invited by mutableStateOf<String?>(null)

    /** Um link só preenche o código; entrar é a pessoa que decide. */
    fun invitedBy(link: String) {
        invited = inviteFromLink(link) ?: return
        select(null)
    }

    val drafts = Drafts()

    private val files = app.contentResolver

    @Volatile private var selected: String? = null
    private var reading = 0

    private val changes = Changes()

    // uma gravação por vez, na ordem em que foram pedidas
    private val writes = Dispatchers.IO.limitedParallelism(1)

    init {
        // o Rust só avisa que mudou; o estado é relido aqui, fora da tela
        viewModelScope.launch(Dispatchers.IO) {
            try {
                unwrap(Core.open(app.filesDir.path, changes))
            } catch (e: CoreException) {
                _error.value = e.code
                return@launch
            }
            changes.flow.onStart { emit(Unit) }.collect { reload() }
        }
    }

    // uma leitura por vez: a mais velha não passa por cima da mais nova
    @Synchronized
    private fun load() {
        var campaign = selected
        var state = unwrap(Core.state(campaign))
        // aceito: da espera direto para a mesa
        val accepted = if (_joining.value) (parseHome(state).net as? Net.Player)?.online else null
        if (accepted != null) {
            selected = accepted
            campaign = accepted
            state = unwrap(Core.state(accepted))
        }
        _home.value = parseHome(state)
        _opened.value = campaign?.let { Opened(it, parseBoard(state), ++reading) }
        if (accepted != null) _joining.value = false
    }

    private fun reload() {
        attempt(::load)
    }

    /** O erro fica na tela até a próxima ação, como no PC. */
    private fun attempt(step: () -> Unit): Boolean = try {
        step()
        true
    } catch (e: CoreException) {
        _error.value = e.code
        false
    }

    /**
     * Roda a ação fora da tela e relê o estado (o aviso do núcleo pode não vir).
     * `done` roda na tela, já com o estado novo, e diz se a ação deu certo.
     */
    private fun run(done: (Boolean) -> Unit = {}, action: () -> Unit) {
        viewModelScope.launch {
            val ok = withContext(writes) {
                _error.value = null
                attempt(action).also { reload() }
            }
            done(ok)
        }
    }

    /** Fora da fila de gravações: a rede pode demorar. */
    fun cloud(campaign: String, action: CloudAction) {
        viewModelScope.launch(Dispatchers.IO) {
            _error.value = null
            attempt { unwrap(Core.cloud(action.action, campaign, action.arg)) }
            reload()
        }
    }

    /** Sem internet, ou com um problema numa campanha, a próxima volta tenta de novo: não vira aviso. */
    suspend fun sync() = withContext(Dispatchers.IO) {
        try {
            unwrap(Core.cloud("sync", "", ""))
        } catch (_: CoreException) {
        }
        if (_home.value != null) reload()
    }

    fun setName(name: String) = run { unwrap(Core.setName(name)) }

    fun createCampaign(name: String, description: String) = run { unwrap(Core.createCampaign(name, description)) }

    /** `to` em % do mapa. Se o núcleo recusar, o estado relido mostra o pino onde estava. */
    fun moveToken(campaign: String, id: String, to: Offset, done: () -> Unit) = run({ done() }) {
        val command = JSONObject().put("type", "move_token").put("id", id)
            .put("x", to.x.toDouble()).put("y", to.y.toDouble())
        unwrap(Core.execute(campaign, command.toString()))
    }

    /** Um comando que não depende do que está gravado; `done` quando o núcleo responde. */
    fun execute(campaign: String, command: JSONObject, done: () -> Unit) = run({ done() }) {
        unwrap(Core.execute(campaign, command.toString()))
    }

    /** A mudança é aplicada sobre a nota gravada agora, não sobre a que a tela desenhou. */
    fun editNote(campaign: String, change: (JSONObject) -> JSONObject, done: (Boolean) -> Unit) = run(done) {
        val state = unwrap(Core.state(campaign)) as JSONObject
        val snapshot = state.optJSONObject("snapshot") ?: throw CoreException("not_found")
        unwrap(Core.saveNote(campaign, change(snapshot.getJSONObject("note")).toString()))
    }

    /** Guarda a imagem escolhida (`null` tira) e grava onde `command` a puser. */
    fun setImage(campaign: String, from: Uri?, command: (snapshot: JSONObject, image: Any) -> JSONObject) = run {
        val image: Any = from?.let { files.upload(it) } ?: JSONObject.NULL
        rewrite(campaign) { command(it, image) }
    }

    /** O comando é montado sobre o que está gravado agora, não sobre o que a tela desenhou. */
    fun change(campaign: String, command: (snapshot: JSONObject) -> JSONObject, done: (Boolean) -> Unit) = run(done) {
        rewrite(campaign, command)
    }

    private fun rewrite(campaign: String, command: (snapshot: JSONObject) -> JSONObject) {
        unwrap(Core.execute(campaign, command(snapshot(campaign)).toString()))
    }

    /** O que está gravado agora, com a visão. */
    private fun snapshot(campaign: String): JSONObject {
        val state = unwrap(Core.state(campaign)) as JSONObject
        return state.optJSONObject("snapshot")?.takeIf { it.optJSONObject("view") != null } ?: throw CoreException("not_found")
    }

    fun createPin(campaign: String, name: String, color: String, from: Uri?) = run {
        val image = from?.let { files.upload(it) }
        unwrap(Core.execute(campaign, monsterPin(newId(), name, color, image).toString()))
    }

    fun placeMyPin(campaign: String, done: () -> Unit) = run({ done() }) {
        placeMine(snapshot(campaign).view, newId(), newId()).forEach { unwrap(Core.execute(campaign, it.toString())) }
    }

    fun ask(action: () -> String) = run { unwrap(action()) }

    fun join(code: String) {
        select(null)
        // só espera depois de a conexão antiga ter sido trocada
        run({ ok ->
            _joining.value = ok
            changes.changed()
        }) {
            unwrap(if (kindOfCode(code) == CodeKind.INTERNET) Core.cloud("join_online", "", code.filter(Char::isLetterOrDigit).uppercase()) else Core.join(code))
        }
    }

    fun cancelJoining() {
        _joining.value = false
        ask(Core::disconnect)
    }

    // espera o mestre confirmar, por isso roda fora da tela como as outras
    fun leave(campaign: String) = ask { Core.leave(campaign) }

    fun export(to: Uri, file: () -> String) = run { files.write(to, (unwrap(file()) as String).toByteArray()) }

    fun restore(from: Uri) = run {
        val copy = files.read(from)
        try {
            unwrap(Core.restore(copy, false))
        } catch (e: CoreException) {
            if (e.code != "exists") throw e
            _replacing.value = copy
        }
    }

    fun pickTemplate(campaign: String, from: Uri) = run {
        val command = importTemplate(files.read(from))
        replacingTemplate = TemplateChange(campaign, "Importar “${files.name(from)}”?", command)
    }

    fun confirmRestore() {
        val copy = _replacing.value ?: return
        ask { Core.restore(copy, true) }
    }

    fun cancelRestore() {
        _replacing.value = null
    }

    fun clearError() {
        _error.value = null
    }

    /** Abre uma campanha, ou volta à lista com `null`. */
    fun select(campaign: String?) {
        clearError()
        selected = campaign
        changes.changed()
    }

    override fun onCleared() {
        Core.close()
    }
}
