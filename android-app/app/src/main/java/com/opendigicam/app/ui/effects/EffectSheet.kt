package com.opendigicam.app.ui.effects

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.ScrollableTabRow
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.opendigicam.app.core.UiAspectRatio
import com.opendigicam.app.core.UiCustomResolution
import com.opendigicam.app.core.UiDateStampConfig
import com.opendigicam.app.core.UiEffectParams
import com.opendigicam.app.core.UiHalftoneCrtParams
import com.opendigicam.app.core.UiLut3DStatus
import com.opendigicam.app.core.UiModuleInfo
import com.opendigicam.app.core.UiPipelineConfig
import com.opendigicam.app.core.UiResizeFilter
import com.opendigicam.app.core.UiResolutionSpec
import com.opendigicam.app.core.UiStampCorner
import com.opendigicam.app.core.UiStampFormat
import com.opendigicam.app.core.UiVideoConfig
import com.opendigicam.app.ui.theme.DigiCamColors
import kotlin.math.roundToInt

/**
 * Panel pengaturan lengkap berbasis BottomSheet:
 * 1) Custom Resolusi kamera & filter downscale
 * 2) Custom slider efek retro (Warna, Optik, Sensor Retro, JPEG)
 * 3) Ekstensi (Filter Halftone, CRT Scanline, dan Impor 3D LUT `.cube`)
 * 4) Date/Time stamp retro kustom
 * 5) Pengaturan Video Retro (resolusi, FPS, bitrate, audio)
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EffectControlSheet(
    config: UiPipelineConfig,
    customResolutions: List<UiCustomResolution>,
    registeredModules: List<UiModuleInfo>,
    lutStatus: UiLut3DStatus,
    onUpdateResolution: (UiResolutionSpec) -> Unit,
    onAddCustomResolution: (String, Int, Int) -> Unit,
    onUpdateEffects: (UiEffectParams) -> Unit,
    onUpdateDateStamp: (UiDateStampConfig) -> Unit,
    onUpdateVideoConfig: (UiVideoConfig) -> Unit,
    onImportLutUri: (Uri) -> Unit,
    onSetLutEnabled: (Boolean) -> Unit,
    onSetLutStrength: (Float) -> Unit,
    onClearLut: () -> Unit,
    onResetEffects: () -> Unit,
    onSavePreset: (String, String) -> Unit,
    onDismiss: () -> Unit,
) {
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    var selectedTab by remember { mutableIntStateOf(0) }
    var showSaveDialog by remember { mutableStateOf(false) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = DigiCamColors.DeckSurface,
        contentColor = DigiCamColors.TextPrimary,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(bottom = 16.dp)
        ) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 4.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "KONTROL KAMERA & EFEK",
                    style = MaterialTheme.typography.titleLarge,
                    color = DigiCamColors.AmberLed,
                )
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TextButton(onClick = onResetEffects) {
                        Text("Reset")
                    }
                    OutlinedButton(onClick = { showSaveDialog = true }) {
                        Text("Simpan Preset")
                    }
                }
            }

            ScrollableTabRow(
                selectedTabIndex = selectedTab,
                containerColor = DigiCamColors.DeckSurface,
                contentColor = DigiCamColors.AmberLed,
                edgePadding = 12.dp,
            ) {
                listOf("Resolusi", "Efek", "Ekstensi", "Stempel", "Video").forEachIndexed { idx, title ->
                    Tab(
                        selected = selectedTab == idx,
                        onClick = { selectedTab = idx },
                        text = {
                            Text(
                                text = title,
                                fontFamily = FontFamily.Monospace,
                                fontWeight = if (selectedTab == idx) FontWeight.Bold else FontWeight.Normal,
                            )
                        },
                    )
                }
            }

            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(430.dp)
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 14.dp)
            ) {
                when (selectedTab) {
                    0 -> ResolutionTab(
                        spec = config.resolution,
                        customResolutions = customResolutions,
                        onUpdate = onUpdateResolution,
                        onAddCustom = onAddCustomResolution,
                    )
                    1 -> EffectsSlidersTab(
                        effects = config.effects,
                        registeredModules = registeredModules,
                        onUpdate = onUpdateEffects,
                    )
                    2 -> ExtensionsTab(
                        effects = config.effects,
                        lutStatus = lutStatus,
                        onUpdateEffects = onUpdateEffects,
                        onImportLutUri = onImportLutUri,
                        onSetLutEnabled = onSetLutEnabled,
                        onSetLutStrength = onSetLutStrength,
                        onClearLut = onClearLut,
                    )
                    3 -> DateStampTab(
                        stamp = config.dateStamp,
                        onUpdate = onUpdateDateStamp,
                    )
                    4 -> VideoTab(
                        video = config.video,
                        onUpdate = onUpdateVideoConfig,
                    )
                }
            }
        }
    }

    if (showSaveDialog) {
        SavePresetDialog(
            onDismiss = { showSaveDialog = false },
            onConfirm = { name, desc ->
                onSavePreset(name, desc)
                showSaveDialog = false
            }
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun ResolutionTab(
    spec: UiResolutionSpec,
    customResolutions: List<UiCustomResolution>,
    onUpdate: (UiResolutionSpec) -> Unit,
    onAddCustom: (String, Int, Int) -> Unit,
) {
    var widthInput by remember(spec.width) { mutableStateOf(spec.width.toString()) }
    var heightInput by remember(spec.height) { mutableStateOf(spec.height.toString()) }
    var labelInput by remember { mutableStateOf("") }

    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Text(
            text = "Aktif: ${spec.width} x ${spec.height} (${spec.megapixelLabel()}) · ${spec.aspectRatio.label}",
            style = MaterialTheme.typography.labelMedium,
            color = DigiCamColors.CyanCcd,
        )

        Text("Pilihan Resolusi Cepat", style = MaterialTheme.typography.titleMedium)
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            val presets = customResolutions.ifEmpty {
                listOf(
                    UiCustomResolution("0.08 MP (320x240)", 320, 240),
                    UiCustomResolution("0.3 MP (640x480)", 640, 480),
                    UiCustomResolution("0.5 MP (800x600)", 800, 600),
                    UiCustomResolution("1.3 MP (1280x960)", 1280, 960),
                    UiCustomResolution("HD (1280x720)", 1280, 720),
                )
            }
            presets.forEach { res ->
                val selected = spec.width == res.width && spec.height == res.height
                FilterChip(
                    selected = selected,
                    onClick = { onUpdate(spec.copy(width = res.width, height = res.height)) },
                    label = { Text(res.label, style = MaterialTheme.typography.labelSmall) },
                )
            }
        }

        HorizontalDivider(color = DigiCamColors.BorderHairline)
        Text("Input Custom Resolusi (64–4096 px)", style = MaterialTheme.typography.titleMedium)
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = widthInput,
                onValueChange = { widthInput = it.filter { ch -> ch.isDigit() }.take(4) },
                label = { Text("Lebar (W)") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                modifier = Modifier.weight(1f),
            )
            OutlinedTextField(
                value = heightInput,
                onValueChange = { heightInput = it.filter { ch -> ch.isDigit() }.take(4) },
                label = { Text("Tinggi (H)") },
                singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                modifier = Modifier.weight(1f),
            )
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            OutlinedTextField(
                value = labelInput,
                onValueChange = { labelInput = it.take(28) },
                label = { Text("Label opsional (mis. Toy 160p)") },
                singleLine = true,
                modifier = Modifier.weight(1f),
            )
            Button(
                onClick = {
                    val w = widthInput.toIntOrNull()?.coerceIn(64, 4096) ?: spec.width
                    val h = heightInput.toIntOrNull()?.coerceIn(64, 4096) ?: spec.height
                    onAddCustom(labelInput, w, h)
                    labelInput = ""
                }
            ) {
                Text("Terapkan")
            }
        }

        HorizontalDivider(color = DigiCamColors.BorderHairline)
        Text("Aspek Rasio", style = MaterialTheme.typography.titleMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            UiAspectRatio.entries.forEach { ar ->
                FilterChip(
                    selected = spec.aspectRatio == ar,
                    onClick = { onUpdate(spec.copy(aspectRatio = ar)) },
                    label = { Text(ar.label) },
                )
            }
        }

        Text("Algoritma Downscale", style = MaterialTheme.typography.titleMedium)
        Row(
            modifier = Modifier.horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            UiResizeFilter.entries.forEach { filter ->
                FilterChip(
                    selected = spec.resizeFilter == filter,
                    onClick = { onUpdate(spec.copy(resizeFilter = filter)) },
                    label = { Text(filter.label) },
                )
            }
        }
    }
}

@Composable
private fun EffectsSlidersTab(
    effects: UiEffectParams,
    registeredModules: List<UiModuleInfo>,
    onUpdate: (UiEffectParams) -> Unit,
) {
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        SectionHeader("WARNA & KONTRAS")
        LabeledSlider("Exposure", effects.exposure, -2f..2f, "${formatSigned(effects.exposure)} EV") {
            onUpdate(effects.copy(exposure = it))
        }
        LabeledSlider("Contrast", effects.contrast, 0.2f..2f, String.format("%.2fx", effects.contrast)) {
            onUpdate(effects.copy(contrast = it))
        }
        LabeledSlider("Saturation", effects.saturation, 0f..2f, "${(effects.saturation * 100).roundToInt()}%") {
            onUpdate(effects.copy(saturation = it))
        }
        LabeledSlider("Warmth (Cool/Warm)", effects.warmth, -1f..1f, formatSigned(effects.warmth)) {
            onUpdate(effects.copy(warmth = it))
        }
        LabeledSlider("Tint (Green/Magenta)", effects.tint, -1f..1f, formatSigned(effects.tint)) {
            onUpdate(effects.copy(tint = it))
        }

        HorizontalDivider(color = DigiCamColors.BorderHairline)
        SectionHeader("OPTIK LENSA RETRO")
        LabeledSlider(
            label = "Softness / Sharpen",
            value = effects.softness,
            range = -1f..1f,
            valueLabel = if (effects.softness < 0f) "Sharp ${(-effects.softness * 100).roundToInt()}%" else "Soft ${(effects.softness * 100).roundToInt()}%",
        ) {
            onUpdate(effects.copy(softness = it))
        }
        LabeledSlider("Bloom / Halation", effects.bloom, 0f..1f, "${(effects.bloom * 100).roundToInt()}%") {
            onUpdate(effects.copy(bloom = it))
        }
        LabeledSlider("Chromatic Aberration", effects.chromaticAberration, 0f..8f, String.format("%.1f px", effects.chromaticAberration)) {
            onUpdate(effects.copy(chromaticAberration = it))
        }
        LabeledSlider("Vignette", effects.vignette, 0f..1f, "${(effects.vignette * 100).roundToInt()}%") {
            onUpdate(effects.copy(vignette = it))
        }

        HorizontalDivider(color = DigiCamColors.BorderHairline)
        SectionHeader("SENSOR RETRO & KOMPRESI")
        LabeledSlider("ISO Grain", effects.grainAmount, 0f..1f, "${(effects.grainAmount * 100).roundToInt()}%") {
            onUpdate(effects.copy(grainAmount = it))
        }
        LabeledSlider("Ukuran Grain", effects.grainSize, 1f..4f, String.format("%.2fx", effects.grainSize)) {
            onUpdate(effects.copy(grainSize = it))
        }
        LabeledSlider(
            label = "Color Levels (Kuantisasi)",
            value = effects.colorLevels.toFloat(),
            range = 0f..64f,
            valueLabel = if (effects.colorLevels < 2) "OFF" else "${effects.colorLevels} lvl",
        ) { raw ->
            val v = raw.roundToInt()
            onUpdate(effects.copy(colorLevels = if (v < 2) 0 else v))
        }
        LabeledSlider("Bayer 4x4 Dither", effects.ditherAmount, 0f..1f, "${(effects.ditherAmount * 100).roundToInt()}%") {
            onUpdate(effects.copy(ditherAmount = it))
        }
        LabeledSlider("CCD Vertical Smear", effects.ccdSmear, 0f..1f, "${(effects.ccdSmear * 100).roundToInt()}%") {
            onUpdate(effects.copy(ccdSmear = it))
        }
        LabeledSlider("JPEG Quality (Artefak Retro)", effects.jpegQuality.toFloat(), 10f..100f, "${effects.jpegQuality}%") {
            onUpdate(effects.copy(jpegQuality = it.roundToInt().coerceIn(10, 100)))
        }

        // Hook UI dinamis untuk modul ekstensi tambahan lain di masa depan (selain ext_halftone_crt & ext_lut3d yang punya tab khusus)
        val extraModules = registeredModules.filter {
            it.category == "extension" && it.id != "ext_halftone_crt" && it.params.isNotEmpty()
        }
        if (extraModules.isNotEmpty()) {
            HorizontalDivider(color = DigiCamColors.BorderHairline)
            SectionHeader("MODUL EKSTENSI LAINNYA")
            val jsonObj = remember(effects.extraParamsJson) {
                runCatching { org.json.JSONObject(effects.extraParamsJson.ifBlank { "{}" }) }
                    .getOrElse { org.json.JSONObject() }
            }
            extraModules.forEach { mod ->
                Text(mod.displayName, style = MaterialTheme.typography.titleMedium, color = DigiCamColors.CyanCcd)
                mod.params.forEach { spec ->
                    val current = jsonObj.optDouble(spec.key, spec.defaultValue.toDouble()).toFloat()
                    LabeledSlider(
                        label = spec.label,
                        value = current,
                        range = spec.min..spec.max,
                        valueLabel = String.format("%.2f", current),
                    ) { newVal ->
                        val updated = runCatching {
                            org.json.JSONObject(effects.extraParamsJson.ifBlank { "{}" })
                        }.getOrElse { org.json.JSONObject() }
                        updated.put(spec.key, newVal.toDouble())
                        onUpdate(effects.copy(extraParamsJson = updated.toString()))
                    }
                }
            }
        }
    }
}

@Composable
private fun ExtensionsTab(
    effects: UiEffectParams,
    lutStatus: UiLut3DStatus,
    onUpdateEffects: (UiEffectParams) -> Unit,
    onImportLutUri: (Uri) -> Unit,
    onSetLutEnabled: (Boolean) -> Unit,
    onSetLutStrength: (Float) -> Unit,
    onClearLut: () -> Unit,
) {
    val hc = remember(effects.extraParamsJson) {
        UiHalftoneCrtParams.fromExtraParamsJson(effects.extraParamsJson)
    }

    fun updateHc(next: UiHalftoneCrtParams) {
        onUpdateEffects(
            effects.copy(extraParamsJson = next.writeToExtraParamsJson(effects.extraParamsJson))
        )
    }

    val cubePicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument()
    ) { uri ->
        if (uri != null) {
            onImportLutUri(uri)
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        // 1. Kartu 3D LUT (.cube)
        Surface(
            shape = RoundedCornerShape(12.dp),
            color = DigiCamColors.ElevatedControl,
            modifier = Modifier
                .fillMaxWidth()
                .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(12.dp)),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text("3D LUT (.cube)", style = MaterialTheme.typography.titleMedium, color = DigiCamColors.AmberLed)
                        Text(
                            text = if (lutStatus.hasLut) {
                                "${lutStatus.title} · ${lutStatus.gridSize}x${lutStatus.gridSize}x${lutStatus.gridSize}"
                            } else {
                                "Belum ada file .cube diimpor"
                            },
                            style = MaterialTheme.typography.labelSmall,
                            color = if (lutStatus.hasLut) DigiCamColors.CyanCcd else DigiCamColors.TextSecondary,
                        )
                    }
                    Switch(
                        checked = lutStatus.enabled,
                        enabled = lutStatus.hasLut,
                        onCheckedChange = onSetLutEnabled,
                    )
                }

                if (lutStatus.hasLut) {
                    LabeledSlider(
                        label = "Kekuatan 3D LUT",
                        value = lutStatus.strength,
                        range = 0f..1f,
                        valueLabel = "${(lutStatus.strength * 100).roundToInt()}%",
                        onValueChange = onSetLutStrength,
                    )
                }

                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    Button(
                        onClick = { cubePicker.launch(arrayOf("*/*")) },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(if (lutStatus.hasLut) "Ganti File .cube" else "Impor File .cube")
                    }
                    if (lutStatus.hasLut) {
                        OutlinedButton(onClick = onClearLut) {
                            Text("Hapus")
                        }
                    }
                }
            }
        }

        // 2. Kartu Filter Halftone
        Surface(
            shape = RoundedCornerShape(12.dp),
            color = DigiCamColors.ElevatedControl,
            modifier = Modifier
                .fillMaxWidth()
                .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(12.dp)),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text("Filter Halftone", style = MaterialTheme.typography.titleMedium, color = DigiCamColors.AmberLed)
                        Text(
                            text = "Pola titik cetak/koran retro (aktif/nonaktif bebas)",
                            style = MaterialTheme.typography.bodySmall,
                            color = DigiCamColors.TextSecondary,
                        )
                    }
                    Switch(
                        checked = hc.halftoneEnabled,
                        onCheckedChange = { updateHc(hc.copy(halftoneEnabled = it)) },
                    )
                }

                if (hc.halftoneEnabled) {
                    LabeledSlider(
                        label = "Ukuran Dot",
                        value = hc.halftoneDotSize,
                        range = 3f..14f,
                        valueLabel = "${hc.halftoneDotSize.roundToInt()} px",
                    ) { updateHc(hc.copy(halftoneDotSize = it.roundToInt().toFloat())) }

                    LabeledSlider(
                        label = "Kekuatan Halftone",
                        value = hc.halftoneStrength,
                        range = 0f..1f,
                        valueLabel = "${(hc.halftoneStrength * 100).roundToInt()}%",
                    ) { updateHc(hc.copy(halftoneStrength = it)) }
                }
            }
        }

        // 3. Kartu CRT Scanline
        Surface(
            shape = RoundedCornerShape(12.dp),
            color = DigiCamColors.ElevatedControl,
            modifier = Modifier
                .fillMaxWidth()
                .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(12.dp)),
        ) {
            Column(
                modifier = Modifier.padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text("CRT Scanline", style = MaterialTheme.typography.titleMedium, color = DigiCamColors.AmberLed)
                        Text(
                            text = "Garis pindai TV tabung, RGB phosphor mask & kelengkungan kaca",
                            style = MaterialTheme.typography.bodySmall,
                            color = DigiCamColors.TextSecondary,
                        )
                    }
                    Switch(
                        checked = hc.crtEnabled,
                        onCheckedChange = { updateHc(hc.copy(crtEnabled = it)) },
                    )
                }

                if (hc.crtEnabled) {
                    LabeledSlider(
                        label = "Intensitas Scanline",
                        value = hc.crtScanlineIntensity,
                        range = 0f..1f,
                        valueLabel = "${(hc.crtScanlineIntensity * 100).roundToInt()}%",
                    ) { updateHc(hc.copy(crtScanlineIntensity = it)) }

                    LabeledSlider(
                        label = "Jarak Garis (Pitch)",
                        value = hc.crtScanlinePitch,
                        range = 2f..6f,
                        valueLabel = "${hc.crtScanlinePitch.roundToInt()} px",
                    ) { updateHc(hc.copy(crtScanlinePitch = it.roundToInt().toFloat())) }

                    LabeledSlider(
                        label = "RGB Phosphor Mask",
                        value = hc.crtPhosphorMask,
                        range = 0f..1f,
                        valueLabel = "${(hc.crtPhosphorMask * 100).roundToInt()}%",
                    ) { updateHc(hc.copy(crtPhosphorMask = it)) }

                    LabeledSlider(
                        label = "Kelengkungan CRT",
                        value = hc.crtCurvature,
                        range = 0f..1f,
                        valueLabel = "${(hc.crtCurvature * 100).roundToInt()}%",
                    ) { updateHc(hc.copy(crtCurvature = it)) }
                }
            }
        }
    }
}

@Composable
private fun DateStampTab(
    stamp: UiDateStampConfig,
    onUpdate: (UiDateStampConfig) -> Unit,
) {
    val colorSwatches = listOf(
        "#FF8C1A" to Color(0xFFFF8C1A),
        "#FF3B30" to Color(0xFFFF3B30),
        "#FFD166" to Color(0xFFFFD166),
        "#7CFF6B" to Color(0xFF7CFF6B),
        "#72F2EB" to Color(0xFF72F2EB),
        "#FFFFFF" to Color(0xFFFFFFFF),
    )

    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Aktifkan Stempel Tanggal Retro", style = MaterialTheme.typography.titleMedium)
            Switch(
                checked = stamp.enabled,
                onCheckedChange = { onUpdate(stamp.copy(enabled = it)) },
            )
        }

        Text("Format Tanggal", style = MaterialTheme.typography.titleMedium)
        Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
            UiStampFormat.entries.forEach { fmt ->
                FilterChip(
                    selected = stamp.format == fmt,
                    onClick = { onUpdate(stamp.copy(format = fmt)) },
                    label = { Text("${fmt.label}   (${fmt.example})") },
                )
            }
        }

        Text("Posisi Sudut", style = MaterialTheme.typography.titleMedium)
        Row(
            modifier = Modifier.horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            UiStampCorner.entries.forEach { corner ->
                FilterChip(
                    selected = stamp.corner == corner,
                    onClick = { onUpdate(stamp.copy(corner = corner)) },
                    label = { Text(corner.label) },
                )
            }
        }

        Text("Warna LED / Fosfor", style = MaterialTheme.typography.titleMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            colorSwatches.forEach { (hex, color) ->
                val selected = stamp.colorHex.equals(hex, ignoreCase = true)
                Box(
                    modifier = Modifier
                        .size(36.dp)
                        .clip(CircleShape)
                        .background(color)
                        .border(
                            width = if (selected) 3.dp else 1.dp,
                            color = if (selected) DigiCamColors.TextPrimary else DigiCamColors.BorderHairline,
                            shape = CircleShape,
                        )
                        .clickable { onUpdate(stamp.copy(colorHex = hex)) }
                )
            }
        }

        LabeledSlider("Ukuran Stempel", stamp.scale, 0.5f..2.5f, String.format("%.1fx", stamp.scale)) {
            onUpdate(stamp.copy(scale = it))
        }

        OutlinedTextField(
            value = stamp.customText,
            onValueChange = { onUpdate(stamp.copy(customText = it.take(32))) },
            label = { Text("Teks kustom (kosongkan = tanggal otomatis)") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun VideoTab(
    video: UiVideoConfig,
    onUpdate: (UiVideoConfig) -> Unit,
) {
    val videoSizes = listOf(
        "QVGA 320x240" to (320 to 240),
        "Square 480x480" to (480 to 480),
        "VGA 640x480" to (640 to 480),
        "SVGA 800x600" to (800 to 600),
        "HD 1280x720" to (1280 to 720),
    )
    val fpsOptions = listOf(8, 12, 15, 24, 30)

    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Text(
            text = "Mode Video: ${video.width}x${video.height} @ ${video.targetFps} FPS · ${video.bitrateKbps} kbps",
            style = MaterialTheme.typography.labelMedium,
            color = DigiCamColors.CyanCcd,
        )

        Text("Resolusi Video Retro", style = MaterialTheme.typography.titleMedium)
        Row(
            modifier = Modifier.horizontalScroll(rememberScrollState()),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            videoSizes.forEach { (label, dims) ->
                FilterChip(
                    selected = video.width == dims.first && video.height == dims.second,
                    onClick = { onUpdate(video.copy(width = dims.first, height = dims.second)) },
                    label = { Text(label) },
                )
            }
        }

        Text("Target Frame Rate (FPS Retro)", style = MaterialTheme.typography.titleMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            fpsOptions.forEach { fps ->
                FilterChip(
                    selected = video.targetFps == fps,
                    onClick = { onUpdate(video.copy(targetFps = fps)) },
                    label = { Text("${fps}fps") },
                )
            }
        }

        LabeledSlider(
            label = "Bitrate Video",
            value = video.bitrateKbps.toFloat(),
            range = 200f..6000f,
            valueLabel = "${video.bitrateKbps} kbps",
        ) {
            val rounded = ((it / 100f).roundToInt() * 100).coerceIn(200, 6000)
            onUpdate(video.copy(bitrateKbps = rounded))
        }

        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column {
                Text("Rekam Audio Mikrofon (AAC)", style = MaterialTheme.typography.titleMedium)
                Text(
                    text = "Nonaktifkan untuk video bisu bergaya kamera awal 2000-an",
                    style = MaterialTheme.typography.bodySmall,
                    color = DigiCamColors.TextSecondary,
                )
            }
            Switch(
                checked = video.recordAudio,
                onCheckedChange = { onUpdate(video.copy(recordAudio = it)) },
            )
        }
    }
}

@Composable
private fun SectionHeader(title: String) {
    Text(
        text = title,
        style = MaterialTheme.typography.labelMedium,
        color = DigiCamColors.AmberLed,
        modifier = Modifier.padding(top = 4.dp),
    )
}

@Composable
private fun LabeledSlider(
    label: String,
    value: Float,
    range: ClosedFloatingPointRange<Float>,
    valueLabel: String,
    onValueChange: (Float) -> Unit,
) {
    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text(label, style = MaterialTheme.typography.bodyMedium)
            Text(
                text = valueLabel,
                style = MaterialTheme.typography.labelMedium,
                color = DigiCamColors.AmberLed,
            )
        }
        Slider(
            value = value.coerceIn(range.start, range.endInclusive),
            onValueChange = onValueChange,
            valueRange = range,
        )
    }
}

@Composable
private fun SavePresetDialog(
    onDismiss: () -> Unit,
    onConfirm: (String, String) -> Unit,
) {
    var name by remember { mutableStateOf("") }
    var description by remember { mutableStateOf("") }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text("Simpan Sebagai Preset Kustom") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it.take(64) },
                    label = { Text("Nama preset") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = description,
                    onValueChange = { description = it.take(180) },
                    label = { Text("Catatan singkat (opsional)") },
                    maxLines = 3,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        },
        confirmButton = {
            Button(
                onClick = { onConfirm(name, description) },
                enabled = name.trim().isNotEmpty(),
            ) {
                Text("Simpan")
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("Batal")
            }
        },
    )
}

private fun formatSigned(value: Float): String =
    if (value >= 0f) String.format("+%.2f", value) else String.format("%.2f", value)
