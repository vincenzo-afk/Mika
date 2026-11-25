package ai.mika

import ai.mika.ui.theme.DarkColors
import ai.mika.ui.theme.LightColors
import ai.mika.ui.theme.MikaColors
import androidx.compose.ui.graphics.Color
import kotlin.math.pow
import org.junit.Assert.assertTrue
import org.junit.Test

class ThemeContrastTest {

    private fun relativeLuminance(c: Color): Double {
        fun channel(v: Float): Double =
            if (v <= 0.03928f) v / 12.92 else ((v + 0.055) / 1.055).pow(2.4)
        return 0.2126 * channel(c.red) + 0.7152 * channel(c.green) + 0.0722 * channel(c.blue)
    }

    private fun contrastRatio(fg: Color, bg: Color): Double {
        val l1 = relativeLuminance(fg)
        val l2 = relativeLuminance(bg)
        val lighter = maxOf(l1, l2)
        val darker = minOf(l1, l2)
        return (lighter + 0.05) / (darker + 0.05)
    }

    private fun assertThemeContrast(name: String, colors: MikaColors) {
        val primaryBg = contrastRatio(colors.textPrimary, colors.background)
        assertTrue("$name textPrimary/background contrast $primaryBg < 4.5", primaryBg >= 4.5)

        val secondaryBg = contrastRatio(colors.textSecondary, colors.background)
        assertTrue("$name textSecondary/background contrast $secondaryBg < 4.5", secondaryBg >= 4.5)

        val onAccentContrast = contrastRatio(colors.onAccent, colors.accent)
        assertTrue("$name onAccent/accent contrast $onAccentContrast < 4.5", onAccentContrast >= 4.5)
    }

    @Test
    fun dark_and_light_tokens_meet_wcag_aa() {
        assertThemeContrast("Dark", DarkColors)
        assertThemeContrast("Light", LightColors)
    }
}

