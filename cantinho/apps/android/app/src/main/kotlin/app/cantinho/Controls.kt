package app.cantinho

import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.heightIn
import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.ui.graphics.Color
import androidx.compose.foundation.layout.RowScope
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.Spacer
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.FlowRowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

// Peças repetidas nas telas: a barra de rolagem, o campo de número, a lista de escolha e a fila de botões.

/** Largura do campo de número: a do valor (o w-24 do PC), alargada se o rótulo, que fica na borda, não couber. */
@Composable
fun numberWidth(label: String): Dp {
    val measurer = rememberTextMeasurer()
    val style = MaterialTheme.typography.bodySmall
    val text = remember(label, style) { measurer.measure(label, style).size.width }
    return maxOf(128.dp, with(LocalDensity.current) { text.toDp() } + 40.dp)
}

/** O texto do campo de número, no meio. */
@Composable
fun numberStyle() = LocalTextStyle.current.copy(textAlign = TextAlign.Center)

/** Campo de número que guarda o texto digitado (Quantidade, Modificador, Valor inicial). */
@Composable
fun NumberField(label: String, value: String, modifier: Modifier = Modifier, onChange: (String) -> Unit) = OutlinedTextField(
    value,
    onChange,
    modifier.width(numberWidth(label)),
    label = { Text(label) },
    singleLine = true,
    textStyle = numberStyle(),
    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
)

/** Lista de escolha fechada (o Select do PC): mostra a opção atual e abre as outras num menu. */
@Composable
fun <T> Choice(label: String, options: List<Pair<T, String>>, selected: T, modifier: Modifier = Modifier, onPick: (T) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box(modifier) {
        OutlinedTextField(
            options.find { it.first == selected }?.second.orEmpty(),
            {},
            readOnly = true,
            label = { Text(label) },
            singleLine = true,
            trailingIcon = { Icon(Lucide.ChevronDown, null) },
            modifier = Modifier.fillMaxWidth(),
        )
        // o campo só mostra; o toque em qualquer ponto abre o menu
        Box(Modifier.matchParentSize().clickable(role = Role.DropdownList, onClickLabel = "Escolher $label") { open = true })
        DropdownMenu(open, { open = false }) {
            options.forEach { (value, text) -> DropdownMenuItem({ Text(text) }, { onPick(value); open = false }) }
        }
    }
}

/** Botões vizinhos: perto um do outro, e descem para a linha de baixo quando não cabem. */
@Composable
fun ButtonRow(modifier: Modifier = Modifier, content: @Composable FlowRowScope.() -> Unit) =
    FlowRow(
        modifier,
        horizontalArrangement = Arrangement.spacedBy(4.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
        itemVerticalAlignment = Alignment.CenterVertically,
        content = content,
    )

/** Rolagem com a barra do Cantinho (a mesma do PC): fina, na borda, só quando há o que rolar. */
fun Modifier.scrollWithBar(state: ScrollState, vertical: Boolean = true) = this
    .drawWithContent {
        drawContent()
        if (state.maxValue in 1 until Int.MAX_VALUE) {
            val length = if (vertical) size.height else size.width
            bar(length / (length + state.maxValue), state.value.toFloat() / state.maxValue, vertical)
        }
    }
    .let { if (vertical) it.verticalScroll(state) else it.horizontalScroll(state) }

/** A mesma barra para listas preguiçosas, medida pelos itens à vista. */
fun Modifier.lazyBar(state: LazyListState) = drawWithContent {
    drawContent()
    val info = state.layoutInfo
    val shown = info.visibleItemsInfo.size
    if (shown in 1 until info.totalItemsCount) {
        val rest = info.totalItemsCount - shown
        bar(shown.toFloat() / info.totalItemsCount, state.firstVisibleItemIndex.toFloat().coerceAtMost(rest.toFloat()) / rest, true)
    }
}

/** `visible`: fração à vista; `at`: de 0 (início) a 1 (fim). */
private fun ContentDrawScope.bar(visible: Float, at: Float, vertical: Boolean) {
    val thick = 4.dp.toPx()
    val edge = 2.dp.toPx()
    val length = if (vertical) size.height else size.width
    val thumb = (length * visible).coerceAtLeast(24.dp.toPx())
    val start = (length - thumb) * at.coerceIn(0f, 1f)
    val (offset, extent) = if (vertical) {
        Offset(size.width - thick - edge, start) to Size(thick, thumb)
    } else {
        Offset(start, size.height - thick - edge) to Size(thumb, thick)
    }
    drawRoundRect(ScrollThumb, offset, extent, CornerRadius(thick / 2))
}

// --- botões, com os tons do PC (ui/Button.tsx) ---

private val ButtonPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp)

/** O fundo do botão quieto: o surface-hover do Yoru, que se vê tanto no fundo quanto sobre um cartão. */
private val Quiet = Color(0xFF2A2147)

/**
 * O botão âmbar da ação principal: um por tela (tone="primary" no PC). Cantos de controle, não pílula.
 * `danger`: a ação principal apaga algo, e o botão fica vermelho (tone="danger").
 */
@Composable
fun MainButton(onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, danger: Boolean = false, content: @Composable RowScope.() -> Unit) =
    Button(
        onClick, modifier, enabled, MaterialTheme.shapes.small,
        if (danger) ButtonDefaults.buttonColors(DangerFill, Color.White) else ButtonDefaults.buttonColors(Amber, OnAmber),
        contentPadding = ButtonPadding, content = content,
    )

private val DangerFill = Color(0xFFC92A50)

/** As outras ações (tone="quiet" no PC); `danger` pinta o texto de vermelho. */
@Composable
fun QuietButton(onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, danger: Boolean = false, content: @Composable RowScope.() -> Unit) =
    Button(
        onClick, modifier, enabled, MaterialTheme.shapes.small,
        ButtonDefaults.buttonColors(Quiet, if (danger) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface),
        contentPadding = ButtonPadding, content = content,
    )

/** Ícone e texto dentro de um botão. */
@Composable
fun Labeled(icon: ImageVector, text: String) {
    Icon(icon, null, Modifier.size(18.dp))
    Spacer(Modifier.width(8.dp))
    Text(text)
}

/** Botão só com ícone (IconButton do PC); `label` é o nome lido pelo leitor de tela. */
@Composable
fun IconAction(icon: ImageVector, label: String, danger: Boolean = false, enabled: Boolean = true, onClick: () -> Unit) =
    IconButton(onClick, enabled = enabled) {
        Icon(icon, label, Modifier.size(20.dp), tint = if (danger) MaterialTheme.colorScheme.error else LocalContentColor.current)
    }

/** Uma ação dentro do menu "⋮". */
class Action(val text: String, val icon: ImageVector, val danger: Boolean = false, val onClick: () -> Unit)

/** As ações secundárias juntas num menu; `label` diz de quê, para o leitor de tela. */
@Composable
fun MoreMenu(label: String, actions: List<Action>) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconAction(Lucide.EllipsisVertical, label) { open = true }
        DropdownMenu(open, { open = false }) {
            actions.forEach { action ->
                val tint = if (action.danger) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface
                DropdownMenuItem(
                    { Text(action.text, color = tint) },
                    {
                        open = false
                        action.onClick()
                    },
                    leadingIcon = { Icon(action.icon, null, Modifier.size(18.dp), tint = tint) },
                )
            }
        }
    }
}

/** Escolha de uma entre poucas opções, como controle segmentado (o ícone é opcional). */
@Composable
fun <T> Segmented(options: List<Pair<T, String>>, selected: T?, modifier: Modifier = Modifier, icon: ((T) -> ImageVector)? = null, onPick: (T) -> Unit) =
    SingleChoiceSegmentedButtonRow(modifier) {
        options.forEachIndexed { i, (value, label) ->
            SegmentedButton(
                value == selected,
                { onPick(value) },
                SegmentedButtonDefaults.itemShape(i, options.size),
                icon = { icon?.let { Icon(it(value), null, Modifier.size(16.dp)) } },
            ) { Text(label, maxLines = 1) }
        }
    }

/** Título de seção com as opções na mesma linha, à direita. */
@Composable
fun Heading(title: String, content: @Composable RowScope.() -> Unit = {}) =
    Row(Modifier.fillMaxWidth().heightIn(min = 40.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(title, Modifier.weight(1f), style = MaterialTheme.typography.titleMedium)
        content()
    }
