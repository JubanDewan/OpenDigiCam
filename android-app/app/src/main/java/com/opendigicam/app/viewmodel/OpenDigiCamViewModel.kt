package com.opendigicam.app.viewmodel

import android.app.Application
import android.graphics.Bitmap
import android.media.MediaActionSound
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.opendigicam.app.OpenDigiCamApp
import com.opendigicam.app.camera.CameraController
import com.opendigicam.app.camera.LoadedGalleryImage
import com.opendigicam.app.camera.MediaStoreSaver
import com.opendigicam.app.core.UiCaptureItem
import com.opendigicam.app.core.UiCameraFacing
import com.opendigicam.app.core.UiCustomResolution
import com.opendigicam.app.core.UiDateStampConfig
import com.opendigicam.app.core.UiEffectParams
import com.opendigicam.app.core.UiFlashMode
import com.opendigicam.app.core.UiGridMode
import com.opendigicam.app.core.UiHealthInfo
import com.opendigicam.app.core.UiLut3DStatus
import com.opendigicam.app.core.UiMediaKind
import com.opendigicam.app.core.UiModuleInfo
import com.opendigicam.app.core.UiPipelineConfig
import com.opendigicam.app.core.UiPreset
import com.opendigicam.app.core.UiResolutionSpec
import com.opendigicam.app.core.UiSettings
import com.opendigicam.app.core.UiVideoConfig
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

enum class CaptureMode {
    PHOTO,
    VIDEO,
}

data class OpenDigiCamUiState(
    val isLoading: Boolean = true,
    val captureMode: CaptureMode = CaptureMode.PHOTO,
    val presets: List<UiPreset> = emptyList(),
    val activePresetId: String = "builtin_vga_2001",
    val activePresetName: String = "2001 VGA 0.3MP",
    val config: UiPipelineConfig = UiPipelineConfig(),
    val settings: UiSettings = UiSettings(),
    val zoomRatio: Float = 1f,
    val exposureIndex: Int = 0,
    val countdownSecondsLeft: Int = 0,
    val isCapturingPhoto: Boolean = false,
    val shutterFlashVisible: Boolean = false,
    val isRecordingVideo: Boolean = false,
    val recordingElapsedMs: Long = 0L,
    val history: List<UiCaptureItem> = emptyList(),
    val registeredModules: List<UiModuleInfo> = emptyList(),
    val healthInfo: UiHealthInfo? = null,
    val lutStatus: UiLut3DStatus = UiLut3DStatus(),
    // State Editor Galeri
    val gallerySourceUri: String? = null,
    val galleryPreviewBitmap: Bitmap? = null,
    val isGalleryRendering: Boolean = false,
    val isGalleryExporting: Boolean = false,
    // Umpan balik & dialog
    val statusMessage: String? = null,
    val exportedPresetJson: String? = null,
)

class OpenDigiCamViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application as OpenDigiCamApp
    private val coreBridge = app.coreBridge
    val mediaSaver = MediaStoreSaver(application)
    val cameraController = CameraController(application, coreBridge)

    private val shutterSound = runCatching {
        MediaActionSound().apply {
            load(MediaActionSound.SHUTTER_CLICK)
            load(MediaActionSound.START_VIDEO_RECORDING)
            load(MediaActionSound.STOP_VIDEO_RECORDING)
        }
    }.getOrNull()

    private val _uiState = MutableStateFlow(OpenDigiCamUiState())
    val uiState: StateFlow<OpenDigiCamUiState> = _uiState.asStateFlow()

    private var loadedGalleryImage: LoadedGalleryImage? = null
    private var galleryRenderJob: Job? = null
    private var countdownJob: Job? = null
    private var recordingTimerJob: Job? = null

    init {
        loadInitialState()
    }

    private fun loadInitialState() {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val health = coreBridge.healthReport()
                val presets = coreBridge.listPresets()
                val settings = coreBridge.getSettings()
                val history = coreBridge.listCaptures(limit = 100, offset = 0)
                val modules = coreBridge.listRegisteredModules()
                val lutStatus = coreBridge.getLutStatus()
                val activePreset = presets.find { it.id == settings.activePresetId } ?: presets.firstOrNull()
                val cfg = activePreset?.toPipelineConfig() ?: UiPipelineConfig()

                cameraController.updateConfig(cfg)
                _uiState.update {
                    it.copy(
                        isLoading = false,
                        presets = presets,
                        activePresetId = activePreset?.id ?: settings.activePresetId,
                        activePresetName = activePreset?.name ?: "Custom",
                        config = cfg,
                        settings = settings,
                        history = history,
                        registeredModules = modules,
                        healthInfo = health,
                        lutStatus = lutStatus,
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(
                        isLoading = false,
                        statusMessage = "Gagal memuat Rust Core: ${err.localizedMessage ?: err.message}",
                    )
                }
            }
        }
    }

    fun clearStatusMessage() {
        _uiState.update { it.copy(statusMessage = null) }
    }

    fun clearExportedPresetJson() {
        _uiState.update { it.copy(exportedPresetJson = null) }
    }

    fun setCaptureMode(mode: CaptureMode) {
        if (_uiState.value.isRecordingVideo) return
        _uiState.update { it.copy(captureMode = mode) }
    }

    fun selectPreset(preset: UiPreset) {
        val cfg = preset.toPipelineConfig()
        cameraController.updateConfig(cfg)
        val newSettings = _uiState.value.settings.copy(activePresetId = preset.id)
        _uiState.update {
            it.copy(
                activePresetId = preset.id,
                activePresetName = preset.name,
                config = cfg,
                settings = newSettings,
            )
        }
        persistSettings(newSettings)
        scheduleGalleryPreviewRefresh()
    }

    fun updateResolution(resolution: UiResolutionSpec) {
        val next = _uiState.value.config.copy(resolution = resolution)
        applyLiveConfig(next)
    }

    fun updateEffects(effects: UiEffectParams) {
        val next = _uiState.value.config.copy(effects = effects)
        applyLiveConfig(next)
    }

    fun updateDateStamp(dateStamp: UiDateStampConfig) {
        val next = _uiState.value.config.copy(dateStamp = dateStamp)
        applyLiveConfig(next)
    }

    fun updateVideoConfig(video: UiVideoConfig) {
        val next = _uiState.value.config.copy(video = video)
        applyLiveConfig(next)
    }

    fun resetEffectsToActivePreset() {
        val current = _uiState.value.presets.find { it.id == _uiState.value.activePresetId }
        val resetCfg = current?.toPipelineConfig() ?: UiPipelineConfig()
        applyLiveConfig(resetCfg)
        _uiState.update { it.copy(statusMessage = "Slider dikembalikan ke preset '${current?.name ?: "Default"}'.") }
    }

    private fun applyLiveConfig(cfg: UiPipelineConfig) {
        cameraController.updateConfig(cfg)
        _uiState.update { it.copy(config = cfg) }
        scheduleGalleryPreviewRefresh()
    }

    fun addCustomResolutionOption(label: String, width: Int, height: Int) {
        val clampedW = width.coerceIn(64, 4096)
        val clampedH = height.coerceIn(64, 4096)
        val cleanLabel = label.trim().ifEmpty { "${clampedW}x${clampedH}" }
        val entry = UiCustomResolution(cleanLabel, clampedW, clampedH)

        val currentRes = _uiState.value.config.resolution.copy(width = clampedW, height = clampedH)
        updateResolution(currentRes)

        val existing = _uiState.value.settings.customResolutions
        val updatedList = if (existing.any { it.width == clampedW && it.height == clampedH }) {
            existing
        } else {
            existing + entry
        }
        val newSettings = _uiState.value.settings.copy(customResolutions = updatedList)
        _uiState.update {
            it.copy(
                settings = newSettings,
                statusMessage = "Resolusi kustom ${clampedW}x${clampedH} diterapkan.",
            )
        }
        persistSettings(newSettings)
    }

    // --- Kontrol Kamera ---

    fun toggleCameraFacing() {
        if (_uiState.value.isRecordingVideo) return
        val next = if (_uiState.value.settings.cameraFacing == UiCameraFacing.BACK) {
            UiCameraFacing.FRONT
        } else {
            UiCameraFacing.BACK
        }
        val newSettings = _uiState.value.settings.copy(cameraFacing = next)
        _uiState.update { it.copy(settings = newSettings, zoomRatio = 1f, exposureIndex = 0) }
        persistSettings(newSettings)
    }

    fun cycleFlashMode() {
        val next = _uiState.value.settings.flashMode.next()
        cameraController.setFlashMode(next)
        val newSettings = _uiState.value.settings.copy(flashMode = next)
        _uiState.update { it.copy(settings = newSettings) }
        persistSettings(newSettings)
    }

    fun cycleTimerSeconds() {
        val next = when (_uiState.value.settings.timerSeconds) {
            0 -> 3
            3 -> 5
            5 -> 10
            else -> 0
        }
        val newSettings = _uiState.value.settings.copy(timerSeconds = next)
        _uiState.update { it.copy(settings = newSettings) }
        persistSettings(newSettings)
    }

    fun cycleGridMode() {
        val next = _uiState.value.settings.gridMode.next()
        val newSettings = _uiState.value.settings.copy(gridMode = next)
        _uiState.update { it.copy(settings = newSettings) }
        persistSettings(newSettings)
    }

    fun toggleShutterSound() {
        val newSettings = _uiState.value.settings.copy(
            shutterSoundEnabled = !_uiState.value.settings.shutterSoundEnabled
        )
        _uiState.update { it.copy(settings = newSettings) }
        persistSettings(newSettings)
    }

    fun setZoomRatio(ratio: Float) {
        val (minZ, maxZ) = cameraController.zoomRange.value
        val clamped = ratio.coerceIn(minZ, maxZ)
        cameraController.setZoomRatio(clamped)
        _uiState.update { it.copy(zoomRatio = clamped) }
    }

    fun setExposureIndex(index: Int) {
        val (minE, maxE) = cameraController.exposureRange.value
        val clamped = index.coerceIn(minE, maxE)
        cameraController.setExposureIndex(clamped)
        _uiState.update { it.copy(exposureIndex = clamped) }
    }

    // --- Pengambilan Foto & Timer ---

    fun triggerShutter() {
        if (_uiState.value.captureMode == CaptureMode.VIDEO) {
            toggleVideoRecording()
            return
        }
        if (_uiState.value.isCapturingPhoto) return

        val timerSec = _uiState.value.settings.timerSeconds
        if (timerSec > 0 && _uiState.value.countdownSecondsLeft == 0) {
            countdownJob?.cancel()
            countdownJob = viewModelScope.launch {
                for (sec in timerSec downTo 1) {
                    _uiState.update { it.copy(countdownSecondsLeft = sec) }
                    delay(1000L)
                }
                _uiState.update { it.copy(countdownSecondsLeft = 0) }
                executePhotoCapture()
            }
        } else {
            executePhotoCapture()
        }
    }

    private fun executePhotoCapture() {
        val snapshot = _uiState.value
        _uiState.update { it.copy(isCapturingPhoto = true, shutterFlashVisible = true) }
        if (snapshot.settings.shutterSoundEnabled) {
            runCatching { shutterSound?.play(MediaActionSound.SHUTTER_CLICK) }
        }
        viewModelScope.launch {
            delay(120L)
            _uiState.update { it.copy(shutterFlashVisible = false) }
        }

        cameraController.captureRawPhoto(
            onCaptured = { raw ->
                viewModelScope.launch(Dispatchers.IO) {
                    runCatching {
                        val processed = coreBridge.processPhotoBytes(
                            inputBytes = raw.jpegBytes,
                            rotationDeg = raw.rotationDeg,
                            mirrorX = raw.mirrorX,
                            config = snapshot.config,
                        )
                        val saved = mediaSaver.saveJpegPhoto(
                            jpegBytes = processed.jpegBytes,
                            fileName = processed.suggestedFileName,
                        )
                        coreBridge.recordCapture(
                            UiCaptureItem(
                                id = "",
                                mediaKind = UiMediaKind.PHOTO,
                                mediaUri = saved.uriString,
                                fileName = saved.fileName,
                                presetId = snapshot.activePresetId,
                                presetName = snapshot.activePresetName,
                                width = processed.width,
                                height = processed.height,
                                durationMs = null,
                                fileSizeBytes = saved.fileSizeBytes,
                                createdAt = "",
                            )
                        )
                        val updatedHistory = coreBridge.listCaptures(100, 0)
                        _uiState.update {
                            it.copy(
                                isCapturingPhoto = false,
                                history = updatedHistory,
                                statusMessage = "Foto tersimpan (${processed.width}x${processed.height}): ${saved.fileName}",
                            )
                        }
                    }.onFailure { err ->
                        _uiState.update {
                            it.copy(
                                isCapturingPhoto = false,
                                statusMessage = "Gagal memproses foto: ${err.localizedMessage ?: err.message}",
                            )
                        }
                    }
                }
            },
            onError = { errMsg ->
                _uiState.update { it.copy(isCapturingPhoto = false, statusMessage = errMsg) }
            }
        )
    }

    // --- Perekaman Video Retro ---

    fun toggleVideoRecording() {
        if (_uiState.value.isRecordingVideo) {
            stopVideoRecording()
        } else {
            startVideoRecording()
        }
    }

    private fun startVideoRecording() {
        val snapshot = _uiState.value
        runCatching {
            cameraController.startVideoRecording(snapshot.config)
            if (snapshot.settings.shutterSoundEnabled) {
                runCatching { shutterSound?.play(MediaActionSound.START_VIDEO_RECORDING) }
            }
            val startAt = System.currentTimeMillis()
            _uiState.update { it.copy(isRecordingVideo = true, recordingElapsedMs = 0L) }
            recordingTimerJob?.cancel()
            recordingTimerJob = viewModelScope.launch {
                while (true) {
                    delay(200L)
                    _uiState.update { it.copy(recordingElapsedMs = System.currentTimeMillis() - startAt) }
                }
            }
        }.onFailure { err ->
            _uiState.update {
                it.copy(statusMessage = "Gagal memulai video: ${err.localizedMessage ?: err.message}")
            }
        }
    }

    private fun stopVideoRecording() {
        val snapshot = _uiState.value
        recordingTimerJob?.cancel()
        if (snapshot.settings.shutterSoundEnabled) {
            runCatching { shutterSound?.play(MediaActionSound.STOP_VIDEO_RECORDING) }
        }
        _uiState.update { it.copy(isRecordingVideo = false, recordingElapsedMs = 0L) }

        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val stopped = cameraController.stopVideoRecording() ?: return@runCatching
                val (sessionId, tempFile) = stopped
                val summary = coreBridge.finishVideoSession(sessionId)

                if (tempFile != null && tempFile.exists() && tempFile.length() > 0L) {
                    val stamp = SimpleDateFormat("yyyyMMdd_HHmmss", Locale.US).format(Date())
                    val fileName = "ODC_VID_$stamp.mp4"
                    val saved = mediaSaver.saveMp4Video(tempFile, fileName)
                    tempFile.delete()

                    coreBridge.recordCapture(
                        UiCaptureItem(
                            id = "",
                            mediaKind = UiMediaKind.VIDEO,
                            mediaUri = saved.uriString,
                            fileName = saved.fileName,
                            presetId = snapshot.activePresetId,
                            presetName = snapshot.activePresetName,
                            width = summary.width,
                            height = summary.height,
                            durationMs = summary.durationMs,
                            fileSizeBytes = saved.fileSizeBytes,
                            createdAt = "",
                        )
                    )
                    val updatedHistory = coreBridge.listCaptures(100, 0)
                    _uiState.update {
                        it.copy(
                            history = updatedHistory,
                            statusMessage = "Video retro tersimpan (${summary.width}x${summary.height} @${summary.targetFps}fps, ${summary.framesEncoded} frame).",
                        )
                    }
                } else {
                    tempFile?.delete()
                    _uiState.update {
                        it.copy(statusMessage = "Rekaman terlalu singkat, belum ada frame video tersimpan.")
                    }
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal menyimpan video: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    // --- Editor Galeri ---

    fun loadGalleryPhoto(uri: Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            _uiState.update { it.copy(isGalleryRendering = true) }
            runCatching {
                val loaded = mediaSaver.loadGalleryImage(uri)
                loadedGalleryImage = loaded
                val preview = coreBridge.renderGalleryPreview(
                    inputBytes = loaded.bytes,
                    rotationDeg = loaded.exifRotationDeg,
                    maxPreviewDim = 720,
                    config = _uiState.value.config,
                )
                _uiState.update {
                    it.copy(
                        gallerySourceUri = loaded.uriString,
                        galleryPreviewBitmap = preview,
                        isGalleryRendering = false,
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(
                        isGalleryRendering = false,
                        statusMessage = "Gagal membuka foto galeri: ${err.localizedMessage ?: err.message}",
                    )
                }
            }
        }
    }

    private fun scheduleGalleryPreviewRefresh() {
        val loaded = loadedGalleryImage ?: return
        galleryRenderJob?.cancel()
        galleryRenderJob = viewModelScope.launch(Dispatchers.IO) {
            delay(80L)
            _uiState.update { it.copy(isGalleryRendering = true) }
            runCatching {
                val preview = coreBridge.renderGalleryPreview(
                    inputBytes = loaded.bytes,
                    rotationDeg = loaded.exifRotationDeg,
                    maxPreviewDim = 720,
                    config = _uiState.value.config,
                )
                _uiState.update {
                    it.copy(galleryPreviewBitmap = preview, isGalleryRendering = false)
                }
            }.onFailure {
                _uiState.update { it.copy(isGalleryRendering = false) }
            }
        }
    }

    fun exportGalleryEdit() {
        val loaded = loadedGalleryImage
        if (loaded == null) {
            _uiState.update { it.copy(statusMessage = "Pilih foto dari galeri terlebih dahulu.") }
            return
        }
        val snapshot = _uiState.value
        viewModelScope.launch(Dispatchers.IO) {
            _uiState.update { it.copy(isGalleryExporting = true) }
            runCatching {
                val exported = coreBridge.exportGalleryPhoto(
                    inputBytes = loaded.bytes,
                    rotationDeg = loaded.exifRotationDeg,
                    config = snapshot.config,
                )
                val saved = mediaSaver.saveJpegPhoto(exported.jpegBytes, exported.suggestedFileName)
                coreBridge.recordCapture(
                    UiCaptureItem(
                        id = "",
                        mediaKind = UiMediaKind.GALLERY_EDIT,
                        mediaUri = saved.uriString,
                        fileName = saved.fileName,
                        presetId = snapshot.activePresetId,
                        presetName = snapshot.activePresetName,
                        width = exported.width,
                        height = exported.height,
                        durationMs = null,
                        fileSizeBytes = saved.fileSizeBytes,
                        createdAt = "",
                    )
                )
                val updatedHistory = coreBridge.listCaptures(100, 0)
                _uiState.update {
                    it.copy(
                        isGalleryExporting = false,
                        history = updatedHistory,
                        statusMessage = "Salinan hasil edit tersimpan: ${saved.fileName} (${exported.width}x${exported.height})",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(
                        isGalleryExporting = false,
                        statusMessage = "Gagal ekspor edit galeri: ${err.localizedMessage ?: err.message}",
                    )
                }
            }
        }
    }

    // --- Manajemen Preset (SQLite + JSON) ---

    fun saveCurrentAsCustomPreset(name: String, description: String) {
        val cfg = _uiState.value.config
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val saved = coreBridge.savePreset(
                    UiPreset(
                        id = "",
                        name = name.trim(),
                        description = description.trim(),
                        isBuiltin = false,
                        resolution = cfg.resolution,
                        effects = cfg.effects,
                        dateStamp = cfg.dateStamp,
                        video = cfg.video,
                    )
                )
                val all = coreBridge.listPresets()
                val newSettings = _uiState.value.settings.copy(activePresetId = saved.id)
                coreBridge.updateSettings(newSettings)
                _uiState.update {
                    it.copy(
                        presets = all,
                        activePresetId = saved.id,
                        activePresetName = saved.name,
                        settings = newSettings,
                        statusMessage = "Preset kustom '${saved.name}' berhasil disimpan.",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal menyimpan preset: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    fun duplicatePreset(preset: UiPreset) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val copy = preset.copy(
                    id = "",
                    name = "${preset.name} Copy",
                    isBuiltin = false,
                )
                val saved = coreBridge.savePreset(copy)
                val all = coreBridge.listPresets()
                _uiState.update {
                    it.copy(
                        presets = all,
                        statusMessage = "Preset diduplikasi menjadi '${saved.name}'.",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal duplikasi preset: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    fun deleteCustomPreset(preset: UiPreset) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                coreBridge.deletePreset(preset.id)
                val all = coreBridge.listPresets()
                _uiState.update { state ->
                    val fallback = if (state.activePresetId == preset.id) all.firstOrNull() else null
                    state.copy(
                        presets = all,
                        activePresetId = fallback?.id ?: state.activePresetId,
                        activePresetName = fallback?.name ?: state.activePresetName,
                        config = fallback?.toPipelineConfig() ?: state.config,
                        statusMessage = "Preset '${preset.name}' dihapus.",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = err.localizedMessage ?: "Gagal menghapus preset.")
                }
            }
        }
    }

    fun exportPresetAsJson(presetId: String) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val json = coreBridge.exportPresetJson(presetId)
                _uiState.update { it.copy(exportedPresetJson = json) }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal ekspor JSON: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    fun importPresetFromJson(json: String) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val imported = coreBridge.importPresetJson(json)
                val all = coreBridge.listPresets()
                withContext(Dispatchers.Main) {
                    selectPreset(imported)
                }
                _uiState.update {
                    it.copy(
                        presets = all,
                        statusMessage = "Preset '${imported.name}' berhasil diimpor.",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "JSON preset tidak valid: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    // --- Ekstensi 3D LUT (.cube) ---

    fun importLutFromUri(uri: Uri) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val (name, text) = mediaSaver.loadCubeLutText(uri)
                val status = coreBridge.importLutCube(name, text)
                _uiState.update {
                    it.copy(
                        lutStatus = status,
                        statusMessage = "3D LUT '${status.title}' (${status.gridSize}x${status.gridSize}x${status.gridSize}) diimpor & diaktifkan.",
                    )
                }
                scheduleGalleryPreviewRefresh()
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal impor .cube: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    fun setLutEnabled(enabled: Boolean) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val status = coreBridge.setLutEnabled(enabled)
                _uiState.update { it.copy(lutStatus = status) }
                scheduleGalleryPreviewRefresh()
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal mengubah status LUT: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    fun setLutStrength(strength: Float) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val status = coreBridge.setLutStrength(strength)
                _uiState.update { it.copy(lutStatus = status) }
                scheduleGalleryPreviewRefresh()
            }
        }
    }

    fun clearLut() {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val status = coreBridge.clearLut()
                _uiState.update {
                    it.copy(
                        lutStatus = status,
                        statusMessage = "3D LUT .cube dihapus.",
                    )
                }
                scheduleGalleryPreviewRefresh()
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal menghapus LUT: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    // --- Riwayat Tangkapan ---

    fun deleteHistoryEntry(id: String) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                coreBridge.deleteCaptureRecord(id)
                val updated = coreBridge.listCaptures(100, 0)
                _uiState.update {
                    it.copy(
                        history = updated,
                        statusMessage = "Entri dihapus dari riwayat aplikasi.",
                    )
                }
            }.onFailure { err ->
                _uiState.update {
                    it.copy(statusMessage = "Gagal menghapus entri: ${err.localizedMessage ?: err.message}")
                }
            }
        }
    }

    private fun persistSettings(settings: UiSettings) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching { coreBridge.updateSettings(settings) }
        }
    }

    override fun onCleared() {
        super.onCleared()
        countdownJob?.cancel()
        recordingTimerJob?.cancel()
        galleryRenderJob?.cancel()
        runCatching { shutterSound?.release() }
        cameraController.shutdown()
    }
}
