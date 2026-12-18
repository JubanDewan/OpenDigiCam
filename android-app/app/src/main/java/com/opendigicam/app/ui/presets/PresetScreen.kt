package com.opendigicam.app.ui.presets

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.unit.dp
import com.opendigicam.app.core.UiPreset
import com.opendigicam.app.ui.theme.DigiCamColors
import com.opendigicam.app.viewmodel.OpenDigiCamViewModel

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun PresetScreen(
    viewModel: OpenDigiCamViewModel,
    onBack: () -> Unit,
) {
    val state by viewModel.uiState.collectAsState()
    val clipboard = LocalClipboardManager.current
    var showImportDialog by remember { mutableStateOf(false) }

    Scaffold(
        containerColor = DigiCamColors.ChassisBlack,
        topBar = {
            TopAppBar(
                title = { Text("PRESET KAMERA", style = MaterialTheme.typography.titleLarge) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Kembali")
                    }
                },
                actions = {
                    TextButton(onClick = { showImportDialog = true }) {
                        Icon(Icons.Default.Download, contentDescription = null)
                        Text(" Impor JSON")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = DigiCamColors.DeckSurface,
                    titleContentColor = DigiCamColors.AmberLed,
                ),
            )
        }
    ) { padding ->
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding),
            contentPadding = PaddingValues(14.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            items(state.presets, key = { it.id }) { preset ->
                PresetCard(
                    preset = preset,
                    isActive = preset.id == state.activePresetId,
                    onSelect = {
                        viewModel.selectPreset(preset)
                        onBack()
                    },
                    onDuplicate = { viewModel.duplicatePreset(preset) },
                    onExportJson = { viewModel.exportPresetAsJson(preset.id) },
                    onDelete = { viewModel.deleteCustomPreset(preset) },
                )
            }
        }
    }

    val exportedJson = state.exportedPresetJson
    if (exportedJson != null) {
        AlertDialog(
            onDismissRequest = viewModel::clearExportedPresetJson,
            title = { Text("Ekspor Preset JSON") },
            text = {
                OutlinedTextField(
                    value = exportedJson,
                    onValueChange = {},
                    readOnly = true,
                    maxLines = 10,
                    modifier = Modifier.fillMaxWidth(),
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        clipboard.setText(AnnotatedString(exportedJson))
                        viewModel.clearExportedPresetJson()
                    }
                ) {
                    Text("Salin JSON")
                }
            },
            dismissButton = {
                TextButton(onClick = viewModel::clearExportedPresetJson) {
                    Text("Tutup")
                }
            },
        )
    }

    if (showImportDialog) {
        var jsonInput by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showImportDialog = false },
            title = { Text("Impor Preset dari JSON") },
            text = {
                OutlinedTextField(
                    value = jsonInput,
                    onValueChange = { jsonInput = it },
                    label = { Text("Tempel JSON preset OpenDigiCam") },
                    maxLines = 8,
                    modifier = Modifier.fillMaxWidth(),
                )
            },
            confirmButton = {
                Button(
                    onClick = {
                        viewModel.importPresetFromJson(jsonInput)
                        showImportDialog = false
                    },
                    enabled = jsonInput.trim().isNotEmpty(),
                ) {
                    Text("Impor")
                }
            },
            dismissButton = {
                TextButton(onClick = { showImportDialog = false }) {
                    Text("Batal")
                }
            },
        )
    }
}

@Composable
private fun PresetCard(
    preset: UiPreset,
    isActive: Boolean,
    onSelect: () -> Unit,
    onDuplicate: () -> Unit,
    onExportJson: () -> Unit,
    onDelete: () -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(12.dp),
        color = DigiCamColors.DeckSurface,
        modifier = Modifier
            .fillMaxWidth()
            .border(
                width = if (isActive) 2.dp else 1.dp,
                color = if (isActive) DigiCamColors.AmberLed else DigiCamColors.BorderHairline,
                shape = RoundedCornerShape(12.dp),
            )
            .clickable(onClick = onSelect),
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
                    Text(
                        text = preset.name,
                        style = MaterialTheme.typography.titleMedium,
                        color = if (isActive) DigiCamColors.AmberLed else DigiCamColors.TextPrimary,
                    )
                    Text(
                        text = if (preset.isBuiltin) "BAWAAN" else "KUSTOM LOKAL",
                        style = MaterialTheme.typography.labelSmall,
                        color = if (preset.isBuiltin) DigiCamColors.CyanCcd else DigiCamColors.AmberLed,
                    )
                }
                if (isActive) {
                    Text(
                        text = "AKTIF",
                        style = MaterialTheme.typography.labelSmall,
                        color = DigiCamColors.AmberLed,
                        modifier = Modifier
                            .background(DigiCamColors.AmberMuted, RoundedCornerShape(6.dp))
                            .padding(horizontal = 8.dp, vertical = 4.dp),
                    )
                }
            }

            if (preset.description.isNotBlank()) {
                Text(
                    text = preset.description,
                    style = MaterialTheme.typography.bodySmall,
                    color = DigiCamColors.TextSecondary,
                )
            }

            Text(
                text = "${preset.resolution.width}x${preset.resolution.height} (${preset.resolution.aspectRatio.label}) · " +
                    "JPG Q${preset.effects.jpegQuality} · Grain ${(preset.effects.grainAmount * 100).toInt()}% · " +
                    "Video ${preset.video.targetFps}fps",
                style = MaterialTheme.typography.labelSmall,
                color = DigiCamColors.TextSecondary,
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedButton(onClick = onDuplicate) {
                    Icon(Icons.Default.ContentCopy, contentDescription = null)
                    Text(" Duplikasi")
                }
                OutlinedButton(onClick = onExportJson) {
                    Icon(Icons.Default.Share, contentDescription = null)
                    Text(" JSON")
                }
                if (!preset.isBuiltin) {
                    IconButton(onClick = onDelete) {
                        Icon(
                            imageVector = Icons.Default.Delete,
                            contentDescription = "Hapus Preset",
                            tint = DigiCamColors.RecRed,
                        )
                    }
                }
            }
        }
    }
}
