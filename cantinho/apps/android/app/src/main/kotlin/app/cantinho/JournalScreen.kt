package app.cantinho

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

@Composable
fun JournalScreen(campaign: String, journal: String, gm: Boolean, drafts: Drafts, change: Change) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp)) {
        if (!gm) {
            Text(journal.ifEmpty { "O diário ainda está em branco." })
        } else {
            CommitField(
                drafts,
                "$campaign/diario",
                journal,
                "Diário",
                { content, done -> change({ setJournal(content) }, done) },
                Modifier.fillMaxWidth(),
                placeholder = "Sessão 1: o grupo chegou à cidade...",
                supporting = "Todos os jogadores podem ler. Grava ao sair do texto.",
                maxChars = 20000,
                lines = 12,
            )
        }
    }
}
