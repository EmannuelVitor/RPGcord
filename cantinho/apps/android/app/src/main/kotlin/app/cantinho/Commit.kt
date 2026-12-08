package app.cantinho

import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect

/** Grava o texto; `done` diz se gravou. */
typealias Write = (text: String, done: (Boolean) -> Unit) -> Unit

private class Draft(val text: String, val sent: Boolean)

/**
 * Os textos digitados e ainda não gravados, por campo. Ficam no ViewModel: sobrevivem ao giro, à
 * troca de painel e à gravação que falha.
 */
class Drafts {
    private val drafts = mutableStateMapOf<String, Draft>()

    fun text(key: String) = drafts[key]?.text

    fun type(key: String, text: String) {
        drafts[key] = Draft(text, sent = false)
    }

    fun commit(key: String, write: Write) {
        val text = drafts[key]?.takeUnless { it.sent }?.text ?: return
        val sent = Draft(text, sent = true)
        drafts[key] = sent
        write(text) { saved ->
            // se a pessoa voltou a digitar, o rascunho já é outro
            if (drafts[key] !== sent) return@write
            // gravou: mostra o que ficou; não gravou: o texto fica, para tentar de novo
            if (saved) drafts.remove(key) else type(key, text)
        }
    }
}

/**
 * Campo que só grava quando a pessoa termina: ao sair do campo, da tela ou do aplicativo. Enquanto
 * houver rascunho, o que chega de fora não o apaga (como ui/Commit.tsx).
 */
@Composable
fun CommitField(
    drafts: Drafts,
    key: String,
    value: String,
    label: String,
    write: Write,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    placeholder: String? = null,
    supporting: String? = null,
    maxChars: Int = 500,
    lines: Int = 1,
    keyboard: KeyboardType = KeyboardType.Text,
) {
    val latest by rememberUpdatedState(write)
    fun commit() = drafts.commit(key, latest)
    DisposableEffect(key) { onDispose { commit() } }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { commit() }
    val focus = LocalFocusManager.current
    // número é curto: o campo tem o tamanho do que cabe nele, com o valor no meio (como no PC)
    val number = keyboard == KeyboardType.Number || keyboard == KeyboardType.Decimal
    OutlinedTextField(
        drafts.text(key) ?: value,
        { drafts.type(key, it.take(maxChars)) },
        (if (number) Modifier.widthIn(max = numberWidth(label)).then(modifier) else modifier).onFocusChanged { if (!it.isFocused) commit() },
        textStyle = if (number) numberStyle() else LocalTextStyle.current,
        enabled = enabled,
        label = { Text(label) },
        placeholder = placeholder?.let { { Text(it) } },
        supportingText = supporting?.let { { Text(it) } },
        singleLine = lines == 1,
        minLines = lines,
        keyboardOptions = KeyboardOptions(keyboardType = keyboard, imeAction = if (lines == 1) ImeAction.Done else ImeAction.Default),
        keyboardActions = KeyboardActions(onDone = { focus.clearFocus() }),
    )
}
