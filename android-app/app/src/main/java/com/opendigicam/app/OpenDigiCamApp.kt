package com.opendigicam.app

import android.app.Application
import com.opendigicam.app.core.CoreBridge
import java.io.File

class OpenDigiCamApp : Application() {
    val databasePath: String by lazy {
        File(filesDir, "opendigicam.db").absolutePath
    }

    val coreBridge: CoreBridge by lazy {
        CoreBridge(databasePath)
    }

    override fun onTerminate() {
        super.onTerminate()
        runCatching { coreBridge.close() }
    }
}
