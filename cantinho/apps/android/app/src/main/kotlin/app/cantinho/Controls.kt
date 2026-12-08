package app.cantinho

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
    FlowRow(modifier, horizontalArrangement = Arrangement.spacedBy(4.dp), verticalArrangement = Arrangement.spacedBy(4.dp), content = content)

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
