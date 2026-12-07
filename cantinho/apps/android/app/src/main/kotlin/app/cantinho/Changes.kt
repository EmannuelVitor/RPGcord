package app.cantinho

import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow

/** Quem o Rust chama, de qualquer thread, quando algo muda; avisos em rajada viram um só. */
class Changes : CoreListener {
    private val _flow = MutableSharedFlow<Unit>(extraBufferCapacity = 1, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    val flow: SharedFlow<Unit> = _flow

    override fun changed() {
        _flow.tryEmit(Unit)
    }
}
