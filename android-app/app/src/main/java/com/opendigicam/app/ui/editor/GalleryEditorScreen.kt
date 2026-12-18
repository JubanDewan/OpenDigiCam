package com.opendigicam.app.ui.editor

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material.icons.filled.Save
import androidx.compose.material.icons.filled.Tune
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.dp
import com.opendigicam.app.core.UiResizeFilter
import com.opendigicam.app.ui.effects.EffectControlSheet
import com.opendigicam.app.ui.theme.DigiCamColors
import com.opendigicam.app.viewmodel.OpenDigiCamViewModel

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun GalleryEditorScreen(
    viewModel: OpenDigiCamViewModel,
    onBack: () -> Unit,
) {
    val state by viewModel.uiState.collectAsState()
    var showEffectSheet by remember { mutableStateOf(false) }

    val imagePicker = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.GetContent()
    ) { uri ->
        if (uri != null) {
            viewModel.loadGalleryPhoto(uri)
        }
    }

    Scaffold(
        containerColor = DigiCamColors.ChassisBlack,
        topBar = {
            TopAppBar(
                title = { Text("EDITOR FOTO GALERI", style = MaterialTheme.typography.titleLarge) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Kembali")
                    }
                },
                actions = {
                    IconButton(onClick = { imagePicker.launch("image/*") }) {
                        Icon(
                            imageVector = Icons.Default.PhotoLibrary,
                            contentDescription = "Pilih Foto dari Galeri",
                            tint = DigiCamColors.CyanCcd,
                        )
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = DigiCamColors.DeckSurface,
                    titleContentColor = DigiCamColors.AmberLed,
                ),
            )
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding),
        ) {
            // Area preview hasil olahan Rust Core
            Box(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth()
                    .padding(14.dp)
                    .clip(RoundedCornerShape(12.dp))
                    .background(Color.Black)
                    .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(12.dp)),
                contentAlignment = Alignment.Center,
            ) {
                val bmp = state.galleryPreviewBitmap
                if (bmp != null) {
                    val quality = if (state.config.resolution.resizeFilter == UiResizeFilter.NEAREST) {
                        FilterQuality.None
                    } else {
                        FilterQuality.Low
                    }
                    Image(
                        bitmap = bmp.asImageBitmap(),
                        contentDescription = "Preview Edit Foto Retro",
                        contentScale = ContentScale.Fit,
                        filterQuality = quality,
                        modifier = Modifier.fillMaxSize(),
                    )
                } else {
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                        modifier = Modifier.padding(24.dp),
                    ) {
                        Text(
                            text = "Impor foto dari galeri untuk diolah dengan engine efek & resolusi Rust OpenDigiCam.",
                            style = MaterialTheme.typography.bodyMedium,
                            color = DigiCamColors.TextSecondary,
                        )
                        Button(onClick = { imagePicker.launch("image/*") }) {
                            Icon(Icons.Default.PhotoLibrary, contentDescription = null)
                            Text(" Pilih Foto Galeri")
                        }
                    }
                }

                if (state.isGalleryRendering || state.isGalleryExporting) {
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(Color(0x66000000)),
                        contentAlignment = Alignment.Center,
                    ) {
                        CircularProgressIndicator(color = DigiCamColors.AmberLed)
                    }
                }
            }

            // Strip preset cepat
            LazyRow(
                modifier = Modifier.fillMaxWidth(),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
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
            }

            // Baris aksi bawah editor
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(DigiCamColors.DeckSurface)
                    .padding(horizontal = 14.dp, vertical = 12.dp),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                OutlinedButton(
                    onClick = { showEffectSheet = true },
                    modifier = Modifier.weight(1f),
                ) {
                    Icon(Icons.Default.Tune, contentDescription = null)
                    Text(" Efek & Resolusi")
                }
                Button(
                    onClick = viewModel::exportGalleryEdit,
                    enabled = state.galleryPreviewBitmap != null && !state.isGalleryExporting,
                    modifier = Modifier.weight(1f),
                ) {
                    Icon(Icons.Default.Save, contentDescription = null)
                    Text(" Simpan Salinan")
                }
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
