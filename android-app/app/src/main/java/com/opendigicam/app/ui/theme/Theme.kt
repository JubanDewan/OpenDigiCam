package com.opendigicam.app.ui.theme

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

object DigiCamColors {
    val ChassisBlack = Color(0xFF101215)
    val DeckSurface = Color(0xFF1A1D22)
    val ElevatedControl = Color(0xFF252A32)
    val BorderHairline = Color(0xFF333944)
    val AmberLed = Color(0xFFFF8C1A)
    val AmberMuted = Color(0xFF5A3714)
    val RecRed = Color(0xFFE53935)
    val CyanCcd = Color(0xFF5CE1E6)
    val TextPrimary = Color(0xFFF3F0E8)
    val TextSecondary = Color(0xFFA2AAB6)
}

private val OpenDigiCamColorScheme = darkColorScheme(
    primary = DigiCamColors.AmberLed,
    onPrimary = Color(0xFF14100A),
    secondary = DigiCamColors.CyanCcd,
    onSecondary = Color(0xFF0A1718),
    tertiary = DigiCamColors.RecRed,
    background = DigiCamColors.ChassisBlack,
    onBackground = DigiCamColors.TextPrimary,
    surface = DigiCamColors.DeckSurface,
    onSurface = DigiCamColors.TextPrimary,
    surfaceVariant = DigiCamColors.ElevatedControl,
    onSurfaceVariant = DigiCamColors.TextSecondary,
    outline = DigiCamColors.BorderHairline,
    error = DigiCamColors.RecRed,
)

private val OpenDigiCamTypography = Typography(
    titleLarge = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontWeight = FontWeight.Bold,
        fontSize = 18.sp,
        letterSpacing = 0.6.sp,
    ),
    titleMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 15.sp,
    ),
    labelMedium = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontWeight = FontWeight.Medium,
        fontSize = 12.sp,
        letterSpacing = 0.4.sp,
    ),
    labelSmall = TextStyle(
        fontFamily = FontFamily.Monospace,
        fontWeight = FontWeight.Medium,
        fontSize = 11.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 14.sp,
    ),
    bodySmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 12.sp,
    ),
)

@Composable
fun OpenDigiCamTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = OpenDigiCamColorScheme,
        typography = OpenDigiCamTypography,
        content = content,
    )
}
