package ai.mika.ui.theme

import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color

@Immutable
data class MikaColors(
    val background: Color,
    val surface: Color,
    val surfaceElevated: Color,
    val border: Color,
    val accent: Color,
    val onAccent: Color,
    val textPrimary: Color,
    val textSecondary: Color,
    val textDisabled: Color,
    val success: Color,
    val warning: Color,
    val error: Color,
    val info: Color,
)

val DarkColors = MikaColors(
    background = Color(0xFF090B0A),
    surface = Color(0xFF151A17),
    surfaceElevated = Color(0xFF262D29),
    border = Color(0xFF2F3833),
    accent = Color(0xFF9AE6B4),
    onAccent = Color(0xFF07130C),
    textPrimary = Color(0xFFE8EEEA),
    textSecondary = Color(0xFF9AA7A0),
    textDisabled = Color(0xFF5C6862),
    success = Color(0xFF9AE6B4),
    warning = Color(0xFFF2C46D),
    error = Color(0xFFF28B82),
    info = Color(0xFF8AB4F8),
)

val LightColors = MikaColors(
    background = Color(0xFFF6FAF7),
    surface = Color(0xFFFFFFFF),
    surfaceElevated = Color(0xFFEAF1EC),
    border = Color(0xFFD5E0D9),
    accent = Color(0xFF1F7A4D),
    onAccent = Color(0xFFFFFFFF),
    textPrimary = Color(0xFF0E1511),
    textSecondary = Color(0xFF4A5A51),
    textDisabled = Color(0xFF8A9A91),
    success = Color(0xFF1F7A4D),
    warning = Color(0xFF8A5A00),
    error = Color(0xFFB3261E),
    info = Color(0xFF1A56B0),
)

