package app.cantinho

import android.content.ContentResolver
import android.net.Uri
import android.provider.OpenableColumns
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import java.io.IOException

// Os arquivos de fora do app passam pelo seletor do Android; o Rust só vê os bytes.

/** Grava em `to` o arquivo que o núcleo der. */
typealias Export = (to: Uri, file: () -> String) -> Unit

/** Pergunta onde salvar o arquivo de uma campanha; desistir não é erro. */
@Composable
fun rememberExport(name: String, file: (String) -> String, export: Export): (String) -> Unit {
    var campaign by rememberSaveable { mutableStateOf("") }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { to ->
        val chosen = campaign
        if (to != null) export(to) { file(chosen) }
    }
    return {
        campaign = it
        picker.launch(name)
    }
}

/** A falha do Android vira o mesmo código que a do núcleo. Chamar fora da tela. */
private fun <T> stored(act: () -> T?): T = try {
    act()
} catch (e: IOException) {
    null
} catch (e: SecurityException) {
    null
} ?: throw CoreException("storage")

fun ContentResolver.read(from: Uri): ByteArray = stored { openInputStream(from)?.use { it.readBytes() } }

fun ContentResolver.write(to: Uri, bytes: ByteArray) = stored { openOutputStream(to, "wt")?.use { it.write(bytes) } }

/** O nome que o seletor mostrou. */
fun ContentResolver.name(of: Uri): String = stored {
    query(of, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
}
