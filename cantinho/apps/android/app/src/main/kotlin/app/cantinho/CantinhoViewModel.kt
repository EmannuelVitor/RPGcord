package app.cantinho

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.onStart
import kotlinx.coroutines.launch

class CantinhoViewModel(app: Application) : AndroidViewModel(app) {
    private val _home = MutableStateFlow<Home?>(null)
    val home: StateFlow<Home?> = _home

    private val _error = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = _error

    private val changes = Changes()

    init {
        // o Rust só avisa que mudou; a lista é relida aqui, fora da tela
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

    private fun load() {
        _home.value = parseHome(unwrap(Core.state(null)))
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

    override fun onCleared() {
        Core.close()
    }
}
