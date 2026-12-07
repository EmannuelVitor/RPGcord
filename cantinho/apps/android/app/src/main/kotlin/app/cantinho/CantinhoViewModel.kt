package app.cantinho

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

class CantinhoViewModel(app: Application) : AndroidViewModel(app) {
    private val _home = MutableStateFlow<Home?>(null)
    val home: StateFlow<Home?> = _home

    private val _error = MutableStateFlow<String?>(null)
    val error: StateFlow<String?> = _error

    init {
        run { unwrap(Core.open(app.filesDir.path)) }
    }

    /** Roda o pedido fora da tela e, no fim, relê a lista. */
    private fun run(request: () -> Unit) {
        viewModelScope.launch(Dispatchers.IO) {
            try {
                request()
                _home.value = parseHome(unwrap(Core.state(null)))
                _error.value = null
            } catch (e: CoreException) {
                _error.value = e.code
            }
        }
    }

    fun setName(name: String) = run { unwrap(Core.setName(name)) }

    fun createCampaign(name: String) = run { unwrap(Core.createCampaign(name, "")) }
}
