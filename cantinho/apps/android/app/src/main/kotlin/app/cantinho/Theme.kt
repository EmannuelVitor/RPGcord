package app.cantinho

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// As cores e os raios de apps/desktop/src/theme.css: o tema "Noite" do Yoru, com superfícies lilás, o lilás do tema
// "Lilás" na seleção e nos controles (primary do Material) e o âmbar só no MainButton, a ação principal da tela.

private val Background = Color(0xFF0E0B18)
val BackgroundDeep = Color(0xFF0A0813)
val SurfaceColor = Color(0xFF161127)
private val Elevated = Color(0xFF221A3A)
private val Accent = Color(0xFFB9A2FF)
/** A seleção sobre as superfícies (selected-solid do Lilás), com o realce suave como texto. */
private val Selected = Color(0xFF2C2250)
private val Highlight = Color(0xFFD3C6FF)
private val Amber = Color(0xFFF2B65A)
/** Texto sobre o âmbar: escuro, nunca branco. */
private val OnAmber = Color(0xFF1B1305)
val Ink = Color(0xFFF3F0FF)
private val InkDim = Color(0xFFB7AED3)
val Scrim = Color(0x9E06040C)
val Warn = Color(0xFFF5CD62)
val Ok = Color(0xFF36D6A3)
private val Danger = Color(0xFFFB7185)
private val Line = Color(0xFF342A5C)
/** Borda de campo e botão: 3:1 sobre o fundo (o ink-ghost do Yoru), para o contorno se ver. */
private val LineStrong = Color(0xFF6B6490)
val ScrollThumb = LineStrong

private val colors = darkColorScheme(
    primary = Accent,
    onPrimary = Background,
    // o turno atual da iniciativa: o lilás do balão enviado do Yoru
    primaryContainer = Color(0xFF3A2A78),
    onPrimaryContainer = Ink,
    secondaryContainer = Selected,
    onSecondaryContainer = Highlight,
    tertiary = Warn,
    error = Danger,
    background = Background,
    onBackground = Ink,
    surface = SurfaceColor,
    onSurface = Ink,
    onSurfaceVariant = InkDim,
    surfaceContainer = Elevated,
    surfaceContainerHigh = Elevated,
    surfaceContainerHighest = Elevated,
    outline = LineStrong,
    outlineVariant = Line,
)

private val shapes = Shapes(
    extraSmall = RoundedCornerShape(10.dp),
    small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(12.dp),
    large = RoundedCornerShape(14.dp),
    extraLarge = RoundedCornerShape(14.dp),
)

// Sem as fontes do Yoru no Android (o projeto só tem woff2): a do sistema, com títulos mais firmes e menos espaçamento.
private val base = Typography()
private val type = Typography(
    headlineMedium = base.headlineMedium.copy(fontWeight = FontWeight.SemiBold),
    headlineSmall = base.headlineSmall.copy(fontWeight = FontWeight.SemiBold),
    titleLarge = base.titleLarge.copy(fontWeight = FontWeight.SemiBold),
    titleMedium = base.titleMedium.copy(fontWeight = FontWeight.SemiBold, letterSpacing = 0.sp),
    titleSmall = base.titleSmall.copy(fontWeight = FontWeight.SemiBold),
    bodyLarge = base.bodyLarge.copy(letterSpacing = 0.15.sp),
    bodyMedium = base.bodyMedium.copy(letterSpacing = 0.1.sp),
    labelLarge = base.labelLarge.copy(fontWeight = FontWeight.SemiBold),
)

/** Tela larga em qualquer orientação: um celular deitado continua com o layout de celular. */
@Composable
fun isTablet() = LocalConfiguration.current.smallestScreenWidthDp >= 600

@Composable
fun CantinhoTheme(content: @Composable () -> Unit) = MaterialTheme(colors, shapes, type) {
    // o Surface dá a cor do texto sobre o fundo
    Surface(Modifier.fillMaxSize(), color = colors.background, content = content)
}

/** O botão âmbar da ação principal: um por tela (Button tone="primary" no PC). */
@Composable
fun MainButton(onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, content: @Composable RowScope.() -> Unit) =
    Button(onClick, modifier, enabled, colors = ButtonDefaults.buttonColors(containerColor = Amber, contentColor = OnAmber), content = content)

/** O aviso de lista ou área vazia, igual em todos os painéis (ui/Empty.tsx no PC). */
@Composable
fun Empty(text: String) = Text(
    text,
    Modifier.fillMaxWidth().border(1.dp, MaterialTheme.colorScheme.outlineVariant, MaterialTheme.shapes.medium).padding(16.dp),
    color = MaterialTheme.colorScheme.onSurfaceVariant,
    textAlign = TextAlign.Center,
)

private val die = listOf(
    "M32 19 L43.25 25.5 L43.25 38.5 L32 45 L20.75 38.5 L20.75 25.5 Z",
    "M32 25.5 L37.63 35.25 L26.37 35.25 Z",
    "M32 25.5 L32 19 M26.37 35.25 L20.75 38.5 M37.63 35.25 L43.25 38.5 M32 25.5 L43.25 25.5 M37.63 35.25 L32 45 M26.37 35.25 L20.75 25.5",
).map { PathParser().parsePathString(it).toPath() }
private val star = PathParser().parsePathString(
    "M48.77 10.24 Q49.98 14.53 54.27 15.74 Q49.98 16.96 48.77 21.25 Q47.56 16.96 43.26 15.74 Q47.56 14.53 48.77 10.24 Z",
).toPath()

/** O selo do RPGcord original (ui/BrandMark.tsx no PC): losango violeta com um d20 de frente. */
@Composable
fun BrandMark(size: Dp) = Canvas(Modifier.size(size)) {
    scale(this.size.width / 64f, Offset.Zero) {
        rotate(45f, Offset(32f, 32f)) {
            val seal = Brush.linearGradient(listOf(Color(0xFF45376D), Color(0xFF8B73D8)), Offset(12f, 12f), Offset(52f, 52f))
            drawRoundRect(seal, Offset(12f, 12f), Size(40f, 40f), CornerRadius(10f))
            drawRoundRect(Color(0x80D5C9F4), Offset(12f, 12f), Size(40f, 40f), CornerRadius(10f), Stroke(1.5f))
        }
        drawPath(die[1], Color.White.copy(alpha = 0.2f))
        val line = Stroke(2.1f, cap = StrokeCap.Round, join = StrokeJoin.Round)
        die.forEach { drawPath(it, Color(0xFFF4EEFF), style = line) }
        drawPath(star, Color(0xFFF0D9A6))
    }
}
