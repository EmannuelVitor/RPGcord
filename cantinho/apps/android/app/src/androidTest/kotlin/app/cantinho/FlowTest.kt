package app.cantinho

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.pinch
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeRight
import org.junit.Assert.assertEquals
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

    /** Um botão só de ícone, como o que abre um menu de ações. */
    private fun press(label: String) {
        screen.waitUntilAtLeastOneExists(hasContentDescription(label), 10_000)
        screen.onNodeWithContentDescription(label).performClick()
    }

    /** Para o que fica abaixo no painel da cena. */
    private fun scrollTap(text: String) {
        screen.waitUntilAtLeastOneExists(hasText(text), 10_000)
        screen.onNodeWithText(text).performScrollTo().performClick()
    }

    private fun type(text: String) = screen.onNode(hasSetTextAction()).performTextInput(text)

    private fun field(label: String) = screen.onNode(hasSetTextAction() and hasText(label))

    /** Como girar o aparelho: a Activity é refeita. */
    private fun recreate() = screen.activityRule.scenario.recreate()

    /** O que está gravado na única campanha do teste. */
    private fun board(): Board {
        val campaign = parseHome(unwrap(Core.state(null))).campaigns.single().id
        return parseBoard(unwrap(Core.state(campaign)))!!
    }

    private fun scene() = board().scene!!

    private fun revealed() = scene().revealed.size

    @Test
    fun nameCampaignAndMap() {
        see("Como você quer ser chamado na mesa?")
        type("Ana")
        tap("Começar")
        // o nome trocado vale para as mesas criadas depois
        press("Mais opções")
        tap("Trocar nome")
        screen.onNode(hasSetTextAction()).performTextReplacement("Lia")
        tap("Salvar")
        see("Campanhas de Lia")
        tap("Nova campanha")
        field("Nome").performTextInput("Torre")
        field("Descrição (opcional)").performTextInput("No alto da serra")
        tap("Criar")

        // a pergunta aberta sobrevive ao giro
        press("Mais ações de Torre")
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
        press("Fechar")

        // névoa: escolher o pincel volta ao mapa com a barra, e "Mover" a recolhe
        tap("Cena")
        scrollTap("Cobrir o mapa com névoa")
        scrollTap("Revelar")
        see("Pincel (10%)")
        // com o pincel na mão, dois dedos ainda dão zoom
        screen.onNodeWithTag("mapa").performTouchInput {
            val near = Offset(20f, 0f)
            val apart = Offset(300f, 0f)
            pinch(center - near, center - apart, center + near, center + apart)
        }
        // e o traço começado pelo primeiro dedo é jogado fora
        screen.waitUntilDoesNotExist(hasText("120%"), 10_000)
        assertEquals(0, revealed())
        // tocar na porcentagem reenquadra
        screen.onNode(hasText("%", substring = true) and hasClickAction()).performClick()
        tap("+")
        // um dedo só pinta, e o traço é gravado ao soltar
        screen.onNodeWithTag("mapa").performTouchInput { swipeRight() }
        screen.waitUntil(10_000) { revealed() > 0 }
        // no tablet o painel ao lado também tem "Mover"
        screen.onAllNodesWithText("Mover").onFirst().performClick()
        screen.waitUntilDoesNotExist(hasText("Pincel (10%)"), 10_000)

        // luz: um toque no mapa abre o editor, que sobrevive ao giro; só "Salvar" grava
        tap("Cena")
        scrollTap("Colocar luz")
        see("Toque no mapa para colocar a luz")
        screen.onNodeWithTag("mapa").performClick()
        see("Salvar")
        recreate()
        assertEquals(0, scene().lights.size)
        tap("Salvar")
        screen.waitUntil(10_000) { scene().lights.size == 1 }

        tap("Mesa")
        recreate()
        see("Rede local")
        scrollTap("Renomear campanha")
        field("Nome").performTextReplacement("Farol")
        field("Descrição (opcional)").performTextReplacement("À beira-mar")
        tap("Salvar")
        screen.waitUntil(10_000) { board().name == "Farol" }
        assertEquals("À beira-mar", board().description)
        // no tablet o mapa continua ao lado; no celular, volta-se a ele
        var tablet = false
        screen.activityRule.scenario.onActivity { tablet = it.resources.configuration.smallestScreenWidthDp >= 600 }
        if (!tablet) tap("Voltar")
        see("120%")

        tap("Ficha")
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

        // bestiário: a criatura vira pino, e apagá-la não tira o pino
        if (!tablet) tap("Voltar")
        screen.onNodeWithText("Preparar").performScrollTo().performClick()
        tap("Nova criatura")
        screen.waitUntil(10_000) { board().creatures!!.size == 1 }
        scrollTap("Pôr no mapa")
        screen.waitUntil(10_000) { board().tokens.size == 2 }
        scrollTap("Apagar criatura")
        tap("Apagar")
        screen.waitUntil(10_000) { board().creatures!!.isEmpty() }
        assertEquals(2, board().tokens.size)

        // modelo pronto: só troca depois de confirmar
        scrollTap("Modelo de ficha")
        val before = board().sheets.systemId
        val preset = parsePresets(unwrap(Core.catalog())).first { it.id != before }
        scrollTap(preset.name)
        scrollTap("Aplicar à campanha")
        tap("Cancelar")
        assertEquals(before, board().sheets.systemId)
        scrollTap("Aplicar à campanha")
        tap("Substituir")
        screen.waitUntil(10_000) { board().sheets.systemId == preset.id }
        scrollTap("Voltar ao bestiário")

        // diário e NPCs: sair do painel grava o que foi digitado
        if (!tablet) tap("Voltar")
        screen.onNodeWithText("Diário").performScrollTo().performClick()
        screen.onNode(hasSetTextAction()).performTextInput("Chegamos à torre.")
        if (!tablet) tap("Voltar") else tap("Mesa")
        screen.waitUntil(10_000) { board().journal == "Chegamos à torre." }
        screen.onNodeWithText("NPCs").performScrollTo().performClick()
        tap("Nenhum NPC ainda.")
        // o botão; depois de criado, a lista tem um item com o mesmo texto
        screen.onNode(hasText("Novo NPC") and hasClickAction()).performClick()
        screen.waitUntil(10_000) { board().npcs!!.size == 1 }
        screen.waitUntilAtLeastOneExists(hasText("Tags, separadas por vírgula"), 10_000)
        screen.onNode(hasSetTextAction() and hasText("Tags, separadas por vírgula")).performScrollTo().performTextInput("vila, aliada")
        if (!tablet) tap("Voltar") else tap("Mesa")
        screen.waitUntil(10_000) { board().npcs!!.single().tags == listOf("vila", "aliada") }
        screen.onNodeWithText("NPCs").performScrollTo().performClick()
        screen.waitUntilAtLeastOneExists(hasText("Novo NPC") and isSelectable(), 10_000)
        screen.onNode(hasText("Novo NPC") and isSelectable()).performClick()
        scrollTap("Apagar NPC")
        tap("Apagar")
        screen.waitUntil(10_000) { board().npcs!!.isEmpty() }
    }
}
