package com.opendigicam.app.ui.gallery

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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Info
import androidx.compose.material.icons.filled.Share
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.unit.dp
import com.opendigicam.app.core.UiCaptureItem
import com.opendigicam.app.core.UiMediaKind
import com.opendigicam.app.ui.theme.DigiCamColors
import com.opendigicam.app.viewmodel.OpenDigiCamViewModel

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HistoryScreen(
    viewModel: OpenDigiCamViewModel,
    onBack: () -> Unit,
) {
    val state by viewModel.uiState.collectAsState()
    var showCoreInfo by remember { mutableStateOf(false) }

    Scaffold(
        containerColor = DigiCamColors.ChassisBlack,
        topBar = {
            TopAppBar(
                title = { Text("RIWAYAT TANGKAPAN", style = MaterialTheme.typography.titleLarge) },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Kembali")
                    }
                },
                actions = {
                    IconButton(onClick = { showCoreInfo = true }) {
                        Icon(
                            imageVector = Icons.Default.Info,
                            contentDescription = "Info Rust Core & Modul",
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
        if (state.history.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = "Belum ada foto atau video yang diambil. Semua hasil tersimpan di Pictures/OpenDigiCam & Movies/OpenDigiCam.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = DigiCamColors.TextSecondary,
                    modifier = Modifier.padding(24.dp),
                )
            }
        } else {
            LazyColumn(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding),
                contentPadding = PaddingValues(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                items(state.history, key = { it.id }) { item ->
                    HistoryItemCard(
                        item = item,
                        onOpen = {
                            viewModel.mediaSaver.openMediaExternal(
                                uriString = item.mediaUri,
                                isVideo = item.mediaKind == UiMediaKind.VIDEO,
                            )
                        },
                        onShare = {
                            viewModel.mediaSaver.shareMedia(
                                uriString = item.mediaUri,
                                isVideo = item.mediaKind == UiMediaKind.VIDEO,
                            )
                        },
                        onDelete = { viewModel.deleteHistoryEntry(item.id) },
                    )
                }
            }
        }
    }

    if (showCoreInfo) {
        val health = state.healthInfo
        AlertDialog(
            onDismissRequest = { showCoreInfo = false },
            title = { Text("Rust Core & Modul Aktif") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text("Versi Core: ${health?.coreVersion ?: "-"}")
                    Text("SQLite Lokal: ${health?.sqliteVersion ?: "-"}")
                    Text("Izin Jaringan: TIDAK ADA (100% offline)")
                    Text(
                        text = "Modul Terdaftar (${state.registeredModules.size}):",
                        color = DigiCamColors.AmberLed,
                        modifier = Modifier.padding(top = 6.dp),
                    )
                    state.registeredModules.forEach { mod ->
                        Text(
                            text = "• ${mod.displayName} [${mod.category}] v${mod.version}",
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { showCoreInfo = false }) {
                    Text("Tutup")
                }
            },
        )
    }
}

@Composable
private fun HistoryItemCard(
    item: UiCaptureItem,
    onOpen: () -> Unit,
    onShare: () -> Unit,
    onDelete: () -> Unit,
) {
    Surface(
        shape = RoundedCornerShape(10.dp),
        color = DigiCamColors.DeckSurface,
        modifier = Modifier
            .fillMaxWidth()
            .border(1.dp, DigiCamColors.BorderHairline, RoundedCornerShape(10.dp))
            .clickable(onClick = onOpen),
    ) {
        Row(
            modifier = Modifier.padding(14.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Column(
                modifier = Modifier.weight(1f),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                Text(
                    text = item.fileName,
                    style = MaterialTheme.typography.titleMedium,
                    color = DigiCamColors.TextPrimary,
                )
                val durText = item.durationMs?.let { " · ${(it / 1000.0).let { s -> String.format("%.1fs", s) }}" } ?: ""
                Text(
                    text = "${item.mediaKind.label} · ${item.width}x${item.height}$durText · ${formatKb(item.fileSizeBytes)}",
                    style = MaterialTheme.typography.labelSmall,
                    color = DigiCamColors.CyanCcd,
                )
                Text(
                    text = "Preset: ${item.presetName}",
                    style = MaterialTheme.typography.bodySmall,
                    color = DigiCamColors.TextSecondary,
                )
            }
            Row {
                IconButton(onClick = onShare) {
                    Icon(Icons.Default.Share, contentDescription = "Bagikan", tint = DigiCamColors.AmberLed)
                }
                IconButton(onClick = onDelete) {
                    Icon(Icons.Default.Delete, contentDescription = "Hapus Riwayat", tint = DigiCamColors.RecRed)
                }
            }
        }
    }
}

private fun formatKb(bytes: Long): String {
    return if (bytes >= 1024 * 1024) {
        String.format("%.2f MB", bytes / (1024.0 * 1024.0))
    } else {
        "${(bytes / 1024L).coerceAtLeast(1L)} KB"
    }
}
