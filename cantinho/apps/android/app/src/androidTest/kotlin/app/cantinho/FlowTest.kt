package app.cantinho

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import org.junit.Rule
import org.junit.Test

/** O caminho básico no núcleo de verdade. Precisa do app sem dados, como o `connectedDebugAndroidTest` deixa. */
@OptIn(ExperimentalTestApi::class)
class FlowTest {
    @get:Rule
    val screen = createAndroidComposeRule<MainActivity>()

    private fun see(text: String) {
        screen.waitUntilAtLeastOneExists(hasText(text), 10_000)
        screen.onNodeWithText(text).assertIsDisplayed()
    }

    private fun tap(text: String) {
        see(text)
        screen.onNodeWithText(text).performClick()
    }

    private fun type(text: String) = screen.onNode(hasSetTextAction()).performTextInput(text)

    /** Como girar o aparelho: a Activity é refeita. */
    private fun recreate() = screen.activityRule.scenario.recreate()

    @Test
    fun nameCampaignAndMap() {
        see("Como você quer ser chamado na mesa?")
        type("Ana")
        tap("Começar")
        tap("Nova campanha")
        type("Torre")
        tap("Criar")

        // a pergunta aberta sobrevive ao giro
        tap("Apagar")
        recreate()
        tap("Cancelar")

        tap("Torre")
        tap("+")
        recreate()
        see("120%")

        // o pino novo nasce no meio do mapa; um toque abre o cartão
        tap("Pino de criatura")
        type("Lobo")
        tap("Colocar")
        screen.waitUntil(10_000) {
            screen.onNodeWithTag("mapa").performClick()
            screen.onAllNodesWithText("Criatura do mestre").fetchSemanticsNodes().isNotEmpty()
        }
        tap("Fechar")

        tap("Mesa")
        recreate()
        see("Rede local")
        // no tablet o mapa continua ao lado; no celular, volta-se a ele
        var tablet = false
        screen.activityRule.scenario.onActivity { tablet = it.resources.configuration.smallestScreenWidthDp >= 600 }
        if (!tablet) tap("Voltar")
        see("120%")

        // no tablet a Mesa, ao lado, também tem um título "Ficha"
        screen.onNode(hasText("Ficha") and hasClickAction()).performClick()
        tap("Nova ficha")
        see("Nome do personagem")
        if (!tablet) tap("Voltar")

        tap("Dados")
        tap("Rolar 1d20")
        // o histórico fica abaixo dos controles: rola até a rolagem aparecer
        val rolled = hasText("1d20 · Somar todos")
        screen.waitUntil(10_000) { runCatching { screen.onNode(hasScrollToNodeAction()).performScrollToNode(rolled) }.isSuccess }
        screen.onNode(rolled).assertIsDisplayed()

        if (!tablet) tap("Voltar")
        // o último botão da linha pode estar fora da tela no celular
        screen.onNodeWithText("Iniciativa").performScrollTo().performClick()
        see("Ninguém na ordem de iniciativa.")
        screen.onNode(hasSetTextAction() and hasText("Nome")).performScrollTo().performTextInput("Orc")
        screen.onNodeWithText("Adicionar").performScrollTo().performClick()
        screen.waitUntilDoesNotExist(hasText("Ninguém na ordem de iniciativa."), 10_000)
        screen.onNode(hasText("Orc")).performScrollTo().assertIsDisplayed()
    }
}
