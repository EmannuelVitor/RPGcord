package app.cantinho

import org.junit.Assert.assertEquals
import org.junit.Test

class CloudTest {
    private fun check(code: String, label: String, vararg actions: String) {
        val state = cloudOf(code)!!
        assertEquals(label, state.label)
        assertEquals(actions.toList(), state.actions.map { it.label })
    }

    @Test fun local() = check("local", "Só neste aparelho", "Enviar para minha conta")
    @Test fun synced() = check("synced", "Na nuvem")
    @Test fun pending() = check("pending", "Enviando…")
    @Test fun conflict() = check("conflict", "Mudou em dois aparelhos", "Manter a deste aparelho", "Manter a da nuvem")
    @Test fun remoteOnly() = check("remote_only", "Na sua conta", "Baixar")
    @Test fun gone() = check("gone", "Apagada da nuvem", "Enviar de novo")

    @Test fun onlyWhatIsThereCanBeDeletedThere() {
        assertEquals(listOf("synced", "pending", "conflict"), CloudState.entries.filter { it.inCloud }.map { it.name.lowercase() })
    }
}
