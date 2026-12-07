package app.cantinho

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Surface
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.unit.dp

// As cores e os raios de apps/desktop/src/theme.css (o tema "Midnight Anime" do Yoru).

private val Background = Color(0xFF080A12)
val BackgroundDeep = Color(0xFF0C0F1A)
val SurfaceColor = Color(0xFF111522)
private val Elevated = Color(0xFF1C2033)
private val Hover = Color(0xFF252A40)
/** Entre o primário e o realce do PC: lê-se como texto no fundo e como botão sob o branco. */
private val Accent = Color(0xFF8B5CF6)
val Ink = Color(0xFFF4F2FF)
private val InkDim = Color(0xFFA7A9C2)
val Scrim = Color(0x9E050507)
private val Warn = Color(0xFFFBBF25)
private val Danger = Color(0xFFFB7185)
private val Line = Color(0xFF2A3048)

private val colors = darkColorScheme(
    primary = Accent,
    onPrimary = Color.White,
    secondaryContainer = Hover,
    onSecondaryContainer = Ink,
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
    outline = Line,
    outlineVariant = Line,
)

private val shapes = Shapes(
    extraSmall = RoundedCornerShape(10.dp),
    small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(12.dp),
    large = RoundedCornerShape(14.dp),
    extraLarge = RoundedCornerShape(14.dp),
)

/** Tela larga em qualquer orientação: um celular deitado continua com o layout de celular. */
@Composable
fun isTablet() = LocalConfiguration.current.smallestScreenWidthDp >= 600

@Composable
fun CantinhoTheme(content: @Composable () -> Unit) = MaterialTheme(colors, shapes) {
    // o Surface dá a cor do texto sobre o fundo
    Surface(Modifier.fillMaxSize(), color = colors.background, content = content)
}
