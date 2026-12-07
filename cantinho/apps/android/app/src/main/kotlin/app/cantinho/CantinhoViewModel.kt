package app.cantinho

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.onStart
import kotlinx.coroutines.launch

/** A campanha aberta; `reading` conta as leituras, para a tela tentar de novo o que faltava. */
data class Opened(val campaign: String, val board: Board?, val reading: Int)

class CantinhoViewModel(app: Application) : AndroidViewModel(app) {
    private val _home = MutableStateFlow<Home?>(null)
    val home: StateFlow<Home?> = _home

    private val _error = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = _error

    private val _opened = MutableStateFlow<Opened?>(null)
    val opened: StateFlow<Opened?> = _opened

    @Volatile private var selected: String? = null
    private var reading = 0

    private val changes = Changes()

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
        val campaign = selected
        val state = unwrap(Core.state(campaign))
        _home.value = parseHome(state)
        _opened.value = campaign?.let { Opened(it, parseBoard(state), ++reading) }
    }

    private fun reload() = attempt(::load)

    private fun attempt(step: () -> Unit) {
        try {
            step()
            _error.value = null
        } catch (e: CoreException) {
            _error.value = e.code
        }
    }

    /** Roda a ação fora da tela; a lista se atualiza pelo aviso do núcleo ou, se ele não vier, aqui. */
    private fun run(action: () -> Unit) {
        viewModelScope.launch(Dispatchers.IO) {
            attempt {
                action()
                load()
            }
        }
    }

    fun setName(name: String) = run { unwrap(Core.setName(name)) }

    fun createCampaign(name: String) = run { unwrap(Core.createCampaign(name, "")) }

    /** Abre uma campanha, ou volta à lista com `null`. */
    fun select(campaign: String?) {
        selected = campaign
        changes.changed()
    }

    override fun onCleared() {
        Core.close()
    }
}
