package com.opendigicam.app.ui.camera

import android.Manifest
import android.content.pm.PackageManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Cameraswitch
import androidx.compose.material.icons.filled.Collections
import androidx.compose.material.icons.filled.FlashAuto
import androidx.compose.material.icons.filled.FlashOff
import androidx.compose.material.icons.filled.FlashOn
import androidx.compose.material.icons.filled.FlashlightOn
import androidx.compose.material.icons.filled.GridOff
import androidx.compose.material.icons.filled.GridOn
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material.icons.filled.Timer
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material.icons.filled.VolumeOff
import androidx.compose.material.icons.filled.VolumeUp
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.opendigicam.app.core.UiFlashMode
import com.opendigicam.app.core.UiGridMode
import com.opendigicam.app.core.UiHalftoneCrtParams
import com.opendigicam.app.core.UiResizeFilter
import com.opendigicam.app.ui.effects.EffectControlSheet
import com.opendigicam.app.ui.theme.DigiCamColors
import com.opendigicam.app.viewmodel.CaptureMode
import com.opendigicam.app.viewmodel.OpenDigiCamViewModel

@Composable
fun CameraScreen(
    viewModel: OpenDigiCamViewModel,
    onOpenPresets: () -> Unit,
    onOpenGalleryEditor: () -> Unit,
    onOpenHistory: () -> Unit,
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val state by viewModel.uiState.collectAsState()
    val previewBitmap by viewModel.cameraController.previewBitmap.collectAsState()
    val zoomRange by viewModel.cameraController.zoomRange.collectAsState()
    val exposureRange by viewModel.cameraController.exposureRange.collectAsState()
    val cameraError by viewModel.cameraController.cameraError.collectAsState()

    var hasCameraPerm by remember {
        mutableStateOf(
            ContextCompat.checkSelfPermission(context, Manifest.permission.CAMERA) ==
                PackageManager.PERMISSION_GRANTED
        )
    }
    var showEffectSheet by remember { mutableStateOf(false) }

    val permLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestMultiplePermissions()
    ) { grants ->
        hasCameraPerm = grants[Manifest.permission.CAMERA] == true
    }

    LaunchedEffect(Unit) {
        if (!hasCameraPerm) {
            permLauncher.launch(
                arrayOf(Manifest.permission.CAMERA, Manifest.permission.RECORD_AUDIO)
            )
        }
    }

    LaunchedEffect(hasCameraPerm, state.settings.cameraFacing) {
        if (hasCameraPerm) {
            viewModel.cameraController.bind(
                lifecycleOwner = lifecycleOwner,
                facing = state.settings.cameraFacing,
                flashMode = state.settings.flashMode,
                zoomRatio = state.zoomRatio,
                exposureIndex = state.exposureIndex,
            )
        }
    }

    DisposableEffect(lifecycleOwner) {
        onDispose {
            viewModel.cameraController.unbind()
        }
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(DigiCamColors.ChassisBlack)
            .statusBarsPadding()
            .navigationBarsPadding()
    ) {
        // Baris HUD atas: Flash, Timer, Grid, Suara Shutter, Flip Kamera
        TopCameraHudBar(
            flashMode = state.settings.flashMode,
            timerSeconds = state.settings.timerSeconds,
            gridMode = state.settings.gridMode,
            shutterSoundEnabled = state.settings.shutterSoundEnabled,
            onCycleFlash = viewModel::cycleFlashMode,
            onCycleTimer = viewModel::cycleTimerSeconds,
            onCycleGrid = viewModel::cycleGridMode,
            onToggleSound = viewModel::toggleShutterSound,
            onFlipCamera = viewModel::toggleCameraFacing,
        )

        // Baris informasi teknis bergaya LCD digicam
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(DigiCamColors.DeckSurface)
                .padding(horizontal = 14.dp, vertical = 6.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val res = state.config.resolution
            val hc = remember(state.config.effects.extraParamsJson) {
                UiHalftoneCrtParams.fromExtraParamsJson(state.config.effects.extraParamsJson)
            }
            val activeExtTags = buildList {
                if (state.lutStatus.enabled) add("LUT")
                if (hc.halftoneEnabled) add("HT")
                if (hc.crtEnabled) add("CRT")
            }.joinToString("+")
            val extSuffix = if (activeExtTags.isNotEmpty()) " [$activeExtTags]" else ""
            Text(
                text = "${res.megapixelLabel()} · ${res.width}x${res.height} · ${res.aspectRatio.label}$extSuffix",
                style = MaterialTheme.typography.labelMedium,
                color = DigiCamColors.AmberLed,
            )
            Text(
                text = if (state.captureMode == CaptureMode.VIDEO) {
                    "VID ${state.config.video.width}x${state.config.video.height} ${state.config.video.targetFps}FPS"
                } else {
                    "JPG Q${state.config.effects.jpegQuality} · ${state.activePresetName}"
                },
                style = MaterialTheme.typography.labelSmall,
                color = DigiCamColors.CyanCcd,
            )
        }

        // Viewfinder live yang merender output piksel langsung dari Rust Core
        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 8.dp),
            contentAlignment = Alignment.Center,
        ) {
            if (!hasCameraPerm) {
                PermissionGateCard(
                    onRequest = {
                        permLauncher.launch(
                            arrayOf(Manifest.permission.CAMERA, Manifest.permission.RECORD_AUDIO)
                        )
                    }
                )
            } else {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .aspectRatio(state.config.resolution.aspectRatio.ratioValue)
                        .clip(RoundedCornerShape(10.dp))
                        .background(Color.Black)
                        .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(10.dp))
                        .pointerInput(zoomRange) {
                            detectTransformGestures { _, _, zoomChange, _ ->
                                if (zoomChange != 1f) {
                                    viewModel.setZoomRatio(state.zoomRatio * zoomChange)
                                }
                            }
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    val bmp = previewBitmap
                    if (bmp != null) {
                        val filterQuality = if (state.config.resolution.resizeFilter == UiResizeFilter.NEAREST) {
                            FilterQuality.None
                        } else {
                            FilterQuality.Low
                        }
                        Image(
                            bitmap = bmp.asImageBitmap(),
                            contentDescription = "Viewfinder OpenDigiCam",
                            contentScale = ContentScale.Crop,
                            filterQuality = filterQuality,
                            modifier = Modifier.fillMaxSize(),
                        )
                    } else if (cameraError != null) {
                        Text(
                            text = cameraError.orEmpty(),
                            color = DigiCamColors.RecRed,
                            modifier = Modifier.padding(16.dp),
                        )
                    } else {
                        CircularProgressIndicator(color = DigiCamColors.AmberLed)
                    }

                    // Overlay grid komposisi
                    if (state.settings.gridMode != UiGridMode.OFF) {
                        CompositionGridOverlay(mode = state.settings.gridMode)
                    }

                    // Indikator REC berkedip saat merekam video retro
                    if (state.isRecordingVideo) {
                        Row(
                            modifier = Modifier
                                .align(Alignment.TopStart)
                                .padding(10.dp)
                                .clip(RoundedCornerShape(6.dp))
                                .background(Color(0xCC111214))
                                .padding(horizontal = 10.dp, vertical = 4.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(9.dp)
                                    .clip(CircleShape)
                                    .background(DigiCamColors.RecRed)
                            )
                            Text(
                                text = "REC ${formatElapsed(state.recordingElapsedMs)} · ${state.config.video.targetFps}FPS",
                                style = MaterialTheme.typography.labelMedium,
                                color = DigiCamColors.TextPrimary,
                            )
                        }
                    }

                    // Indikator Zoom aktif
                    if (state.zoomRatio > 1.02f) {
                        Text(
                            text = String.format("%.1fx", state.zoomRatio),
                            style = MaterialTheme.typography.labelMedium,
                            color = DigiCamColors.AmberLed,
                            modifier = Modifier
                                .align(Alignment.TopEnd)
                                .padding(10.dp)
                                .clip(RoundedCornerShape(6.dp))
                                .background(Color(0xBB111214))
                                .padding(horizontal = 8.dp, vertical = 3.dp),
                        )
                    }

                    // Hitung mundur timer
                    if (state.countdownSecondsLeft > 0) {
                        Box(
                            modifier = Modifier
                                .fillMaxSize()
                                .background(Color(0x66000000)),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = "${state.countdownSecondsLeft}",
                                fontSize = 72.sp,
                                fontFamily = FontFamily.Monospace,
                                fontWeight = FontWeight.Bold,
                                color = DigiCamColors.AmberLed,
                            )
                        }
                    }

                    // Efek kedip shutter singkat saat mengambil foto
                    if (state.shutterFlashVisible) {
                        Box(
                            modifier = Modifier
                                .fillMaxSize()
                                .background(Color(0x99FFFFFF))
                        )
                    }
                }
            }
        }

        // Kontrol Zoom & Exposure Compensation kompak
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text("ZOOM", style = MaterialTheme.typography.labelSmall, color = DigiCamColors.TextSecondary)
            Slider(
                value = state.zoomRatio,
                onValueChange = viewModel::setZoomRatio,
                valueRange = zoomRange.first..zoomRange.second.coerceAtLeast(zoomRange.first + 0.1f),
                modifier = Modifier.weight(1f),
            )
            Text("EV", style = MaterialTheme.typography.labelSmall, color = DigiCamColors.TextSecondary)
            Slider(
                value = state.exposureIndex.toFloat(),
                onValueChange = { viewModel.setExposureIndex(it.toInt()) },
                valueRange = exposureRange.first.toFloat()..exposureRange.second.toFloat()
                    .coerceAtLeast(exposureRange.first + 1f),
                modifier = Modifier.weight(1f),
            )
        }

        // Strip cepat preset kamera jadul
        LazyRow(
            modifier = Modifier.fillMaxWidth(),
            contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(state.presets, key = { it.id }) { preset ->
                val active = preset.id == state.activePresetId
                Surface(
                    shape = RoundedCornerShape(8.dp),
                    color = if (active) DigiCamColors.AmberLed else DigiCamColors.ElevatedControl,
                    modifier = Modifier.clickable { viewModel.selectPreset(preset) },
                ) {
                    Text(
                        text = preset.name,
                        style = MaterialTheme.typography.labelSmall,
                        color = if (active) Color(0xFF14100A) else DigiCamColors.TextPrimary,
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
                    )
                }
            }
            item {
                Surface(
                    shape = RoundedCornerShape(8.dp),
                    color = DigiCamColors.DeckSurface,
                    modifier = Modifier
                        .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(8.dp))
                        .clickable { onOpenPresets() },
                ) {
                    Text(
                        text = "Semua Preset...",
                        style = MaterialTheme.typography.labelSmall,
                        color = DigiCamColors.CyanCcd,
                        modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
                    )
                }
            }
        }

        // Dek kontrol bawah: Switch FOTO / VIDEO + tombol Shutter + Galeri + Sliders
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .background(DigiCamColors.DeckSurface)
                .padding(top = 8.dp, bottom = 14.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                ModePill(
                    label = "FOTO",
                    selected = state.captureMode == CaptureMode.PHOTO,
                    onClick = { viewModel.setCaptureMode(CaptureMode.PHOTO) },
                )
                ModePill(
                    label = "VIDEO RETRO",
                    selected = state.captureMode == CaptureMode.VIDEO,
                    onClick = { viewModel.setCaptureMode(CaptureMode.VIDEO) },
                )
            }

            Spacer(modifier = Modifier.height(12.dp))

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 18.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                // Kiri: Riwayat & Editor Galeri
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    DeckActionButton(
                        icon = Icons.Default.Collections,
                        label = "Hasil (${state.history.size})",
                        onClick = onOpenHistory,
                    )
                    DeckActionButton(
                        icon = Icons.Default.PhotoLibrary,
                        label = "Edit Foto",
                        onClick = onOpenGalleryEditor,
                    )
                }

                // Tengah: Tombol Shutter / Record taktil
                ShutterButton(
                    isVideoMode = state.captureMode == CaptureMode.VIDEO,
                    isRecording = state.isRecordingVideo,
                    isBusy = state.isCapturingPhoto,
                    onClick = viewModel::triggerShutter,
                )

                // Kanan: Tombol Sliders Efek & Custom Resolusi
                DeckActionButton(
                    icon = Icons.Default.Tune,
                    label = "Efek & Res",
                    accent = true,
                    onClick = { showEffectSheet = true },
                )
            }
        }
    }

    if (showEffectSheet) {
        EffectControlSheet(
            config = state.config,
            customResolutions = state.settings.customResolutions,
            registeredModules = state.registeredModules,
            lutStatus = state.lutStatus,
            onUpdateResolution = viewModel::updateResolution,
            onAddCustomResolution = viewModel::addCustomResolutionOption,
            onUpdateEffects = viewModel::updateEffects,
            onUpdateDateStamp = viewModel::updateDateStamp,
            onUpdateVideoConfig = viewModel::updateVideoConfig,
            onImportLutUri = viewModel::importLutFromUri,
            onSetLutEnabled = viewModel::setLutEnabled,
            onSetLutStrength = viewModel::setLutStrength,
            onClearLut = viewModel::clearLut,
            onResetEffects = viewModel::resetEffectsToActivePreset,
            onSavePreset = viewModel::saveCurrentAsCustomPreset,
            onDismiss = { showEffectSheet = false },
        )
    }
}

@Composable
private fun TopCameraHudBar(
    flashMode: UiFlashMode,
    timerSeconds: Int,
    gridMode: UiGridMode,
    shutterSoundEnabled: Boolean,
    onCycleFlash: () -> Unit,
    onCycleTimer: () -> Unit,
    onCycleGrid: () -> Unit,
    onToggleSound: () -> Unit,
    onFlipCamera: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 8.dp, vertical = 4.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(onClick = onCycleFlash) {
            val icon = when (flashMode) {
                UiFlashMode.OFF -> Icons.Default.FlashOff
                UiFlashMode.ON -> Icons.Default.FlashOn
                UiFlashMode.AUTO -> Icons.Default.FlashAuto
                UiFlashMode.TORCH -> Icons.Default.FlashlightOn
            }
            Icon(
                imageVector = icon,
                contentDescription = "Flash ${flashMode.label}",
                tint = if (flashMode == UiFlashMode.OFF) DigiCamColors.TextSecondary else DigiCamColors.AmberLed,
            )
        }

        Row(
            modifier = Modifier
                .clip(RoundedCornerShape(8.dp))
                .clickable(onClick = onCycleTimer)
                .padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Icon(
                imageVector = Icons.Default.Timer,
                contentDescription = "Timer",
                tint = if (timerSeconds > 0) DigiCamColors.AmberLed else DigiCamColors.TextSecondary,
                modifier = Modifier.size(20.dp),
            )
            Text(
                text = if (timerSeconds == 0) "OFF" else "${timerSeconds}s",
                style = MaterialTheme.typography.labelSmall,
                color = if (timerSeconds > 0) DigiCamColors.AmberLed else DigiCamColors.TextSecondary,
            )
        }

        Row(
            modifier = Modifier
                .clip(RoundedCornerShape(8.dp))
                .clickable(onClick = onCycleGrid)
                .padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Icon(
                imageVector = if (gridMode == UiGridMode.OFF) Icons.Default.GridOff else Icons.Default.GridOn,
                contentDescription = "Grid",
                tint = if (gridMode == UiGridMode.OFF) DigiCamColors.TextSecondary else DigiCamColors.AmberLed,
                modifier = Modifier.size(20.dp),
            )
            Text(
                text = gridMode.label,
                style = MaterialTheme.typography.labelSmall,
                color = if (gridMode == UiGridMode.OFF) DigiCamColors.TextSecondary else DigiCamColors.AmberLed,
            )
        }

        IconButton(onClick = onToggleSound) {
            Icon(
                imageVector = if (shutterSoundEnabled) Icons.Default.VolumeUp else Icons.Default.VolumeOff,
                contentDescription = "Suara Shutter",
                tint = if (shutterSoundEnabled) DigiCamColors.TextPrimary else DigiCamColors.TextSecondary,
            )
        }

        IconButton(onClick = onFlipCamera) {
            Icon(
                imageVector = Icons.Default.Cameraswitch,
                contentDescription = "Ganti Kamera Depan/Belakang",
                tint = DigiCamColors.TextPrimary,
            )
        }
    }
}

@Composable
private fun CompositionGridOverlay(mode: UiGridMode) {
    Canvas(modifier = Modifier.fillMaxSize()) {
        val lineColor = Color(0x66FFFFFF)
        val stroke = 1.dp.toPx()
        val ratios = if (mode == UiGridMode.GOLDEN_RATIO) {
            listOf(0.382f, 0.618f)
        } else {
            listOf(1f / 3f, 2f / 3f)
        }
        ratios.forEach { r ->
            drawLine(lineColor, Offset(size.width * r, 0f), Offset(size.width * r, size.height), stroke)
            drawLine(lineColor, Offset(0f, size.height * r), Offset(size.width, size.height * r), stroke)
        }
    }
}

@Composable
private fun ModePill(label: String, selected: Boolean, onClick: () -> Unit) {
    Text(
        text = label,
        style = MaterialTheme.typography.labelMedium,
        color = if (selected) DigiCamColors.AmberLed else DigiCamColors.TextSecondary,
        modifier = Modifier
            .clip(RoundedCornerShape(16.dp))
            .background(if (selected) DigiCamColors.AmberMuted else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 5.dp),
    )
}

@Composable
private fun ShutterButton(
    isVideoMode: Boolean,
    isRecording: Boolean,
    isBusy: Boolean,
    onClick: () -> Unit,
) {
    Box(
        modifier = Modifier
            .size(72.dp)
            .clip(CircleShape)
            .border(3.dp, DigiCamColors.TextPrimary, CircleShape)
            .clickable(enabled = !isBusy, onClick = onClick)
            .padding(6.dp),
        contentAlignment = Alignment.Center,
    ) {
        if (isBusy) {
            CircularProgressIndicator(
                modifier = Modifier.size(30.dp),
                color = DigiCamColors.AmberLed,
                strokeWidth = 3.dp,
            )
        } else if (isVideoMode) {
            Box(
                modifier = Modifier
                    .size(if (isRecording) 26.dp else 52.dp)
                    .clip(if (isRecording) RoundedCornerShape(6.dp) else CircleShape)
                    .background(DigiCamColors.RecRed)
            )
        } else {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .clip(CircleShape)
                    .background(DigiCamColors.TextPrimary)
            )
        }
    }
}

@Composable
private fun DeckActionButton(
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    label: String,
    accent: Boolean = false,
    onClick: () -> Unit,
) {
    Column(
        modifier = Modifier
            .clip(RoundedCornerShape(10.dp))
            .background(if (accent) DigiCamColors.AmberMuted else DigiCamColors.ElevatedControl)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp, vertical = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Icon(
            imageVector = icon,
            contentDescription = label,
            tint = if (accent) DigiCamColors.AmberLed else DigiCamColors.TextPrimary,
            modifier = Modifier.size(20.dp),
        )
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = if (accent) DigiCamColors.AmberLed else DigiCamColors.TextPrimary,
        )
    }
}

@Composable
private fun PermissionGateCard(onRequest: () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(24.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(DigiCamColors.DeckSurface)
            .padding(20.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("Izin Kamera Diperlukan", style = MaterialTheme.typography.titleLarge, color = DigiCamColors.AmberLed)
        Text(
            text = "OpenDigiCam memerlukan akses kamera (dan mikrofon opsional untuk video) agar dapat memproses gambar secara lokal di Rust Core. Aplikasi ini 100% offline tanpa pelacak.",
            style = MaterialTheme.typography.bodyMedium,
            color = DigiCamColors.TextSecondary,
        )
        Button(onClick = onRequest) {
            Text("Berikan Izin Kamera")
        }
    }
}

private fun formatElapsed(ms: Long): String {
    val totalSec = (ms / 1000L).coerceAtLeast(0L)
    val min = totalSec / 60
    val sec = totalSec % 60
    return String.format("%02d:%02d", min, sec)
}
