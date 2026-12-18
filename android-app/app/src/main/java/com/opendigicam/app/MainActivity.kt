package com.opendigicam.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.viewmodel.compose.viewModel
import com.opendigicam.app.ui.navigation.OpenDigiCamNavGraph
import com.opendigicam.app.ui.theme.OpenDigiCamTheme
import com.opendigicam.app.viewmodel.OpenDigiCamViewModel

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            OpenDigiCamTheme {
                val vm: OpenDigiCamViewModel = viewModel()
                OpenDigiCamNavGraph(viewModel = vm)
            }
        }
    }
}
