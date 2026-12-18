package com.opendigicam.app.ui.navigation

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import com.opendigicam.app.ui.camera.CameraScreen
import com.opendigicam.app.ui.editor.GalleryEditorScreen
import com.opendigicam.app.ui.gallery.HistoryScreen
import com.opendigicam.app.ui.presets.PresetScreen
import com.opendigicam.app.viewmodel.OpenDigiCamViewModel

private object Routes {
    const val CAMERA = "camera"
    const val PRESETS = "presets"
    const val GALLERY_EDITOR = "gallery_editor"
    const val HISTORY = "history"
}

@Composable
fun OpenDigiCamNavGraph(viewModel: OpenDigiCamViewModel) {
    val navController = rememberNavController()
    val state by viewModel.uiState.collectAsState()
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(state.statusMessage) {
        val msg = state.statusMessage
        if (msg != null) {
            snackbarHostState.showSnackbar(msg)
            viewModel.clearStatusMessage()
        }
    }

    Box(modifier = Modifier.fillMaxSize()) {
        NavHost(
            navController = navController,
            startDestination = Routes.CAMERA,
        ) {
            composable(Routes.CAMERA) {
                CameraScreen(
                    viewModel = viewModel,
                    onOpenPresets = { navController.navigate(Routes.PRESETS) },
                    onOpenGalleryEditor = { navController.navigate(Routes.GALLERY_EDITOR) },
                    onOpenHistory = { navController.navigate(Routes.HISTORY) },
                )
            }
            composable(Routes.PRESETS) {
                PresetScreen(
                    viewModel = viewModel,
                    onBack = { navController.popBackStack() },
                )
            }
            composable(Routes.GALLERY_EDITOR) {
                GalleryEditorScreen(
                    viewModel = viewModel,
                    onBack = { navController.popBackStack() },
                )
            }
            composable(Routes.HISTORY) {
                HistoryScreen(
                    viewModel = viewModel,
                    onBack = { navController.popBackStack() },
                )
            }
        }

        SnackbarHost(
            hostState = snackbarHostState,
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = 84.dp),
        )
    }
}
