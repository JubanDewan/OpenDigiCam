package com.opendigicam.app.core

import android.graphics.Bitmap
import uniffi.opendigicam_core.OpenDigiCamCore
import java.nio.ByteBuffer

/**
 * Jembatan aman antara lapisan Kotlin/Compose dengan objek UniFFI `OpenDigiCamCore` di Rust.
 */
class CoreBridge(dbPath: String) : AutoCloseable {
    private val core: OpenDigiCamCore = OpenDigiCamCore(dbPath)

    fun healthReport(): UiHealthInfo {
        val report = core.healthReport()
        return UiHealthInfo(
            coreVersion = report.coreVersion,
            sqliteVersion = report.sqliteVersion,
            compiledFeatures = report.compiledFeatures,
        )
    }

    fun processPreviewFrame(
        rgbaBytes: ByteArray,
        srcWidth: Int,
        srcHeight: Int,
        rotationDeg: Int,
        mirrorX: Boolean,
        config: UiPipelineConfig,
    ): Bitmap {
        val processed = core.processPreviewFrame(
            rgbaBytes = rgbaBytes,
            srcWidth = srcWidth.toUInt(),
            srcHeight = srcHeight.toUInt(),
            rotationDeg = ((rotationDeg % 360 + 360) % 360).toUShort(),
            mirrorX = mirrorX,
            config = config.toFfi(),
        )
        return rgbaBytesToBitmap(
            bytes = processed.rgbaBytes,
            width = processed.width.toInt(),
            height = processed.height.toInt(),
        )
    }

    suspend fun processPhotoBytes(
        inputBytes: ByteArray,
        rotationDeg: Int,
        mirrorX: Boolean,
        config: UiPipelineConfig,
    ): EncodedPhotoData {
        val encoded = core.processPhotoBytes(
            inputBytes = inputBytes,
            rotationDeg = ((rotationDeg % 360 + 360) % 360).toUShort(),
            mirrorX = mirrorX,
            config = config.toFfi(),
        )
        return EncodedPhotoData(
            jpegBytes = encoded.jpegBytes,
            width = encoded.width.toInt(),
            height = encoded.height.toInt(),
            suggestedFileName = encoded.suggestedFileName,
        )
    }

    suspend fun renderGalleryPreview(
        inputBytes: ByteArray,
        rotationDeg: Int,
        maxPreviewDim: Int,
        config: UiPipelineConfig,
    ): Bitmap {
        val processed = core.renderGalleryPreview(
            inputBytes = inputBytes,
            rotationDeg = ((rotationDeg % 360 + 360) % 360).toUShort(),
            maxPreviewDim = maxPreviewDim.coerceIn(128, 1600).toUInt(),
            config = config.toFfi(),
        )
        return rgbaBytesToBitmap(
            bytes = processed.rgbaBytes,
            width = processed.width.toInt(),
            height = processed.height.toInt(),
        )
    }

    suspend fun exportGalleryPhoto(
        inputBytes: ByteArray,
        rotationDeg: Int,
        config: UiPipelineConfig,
    ): EncodedPhotoData {
        val encoded = core.exportGalleryPhoto(
            inputBytes = inputBytes,
            rotationDeg = ((rotationDeg % 360 + 360) % 360).toUShort(),
            config = config.toFfi(),
        )
        return EncodedPhotoData(
            jpegBytes = encoded.jpegBytes,
            width = encoded.width.toInt(),
            height = encoded.height.toInt(),
            suggestedFileName = encoded.suggestedFileName,
        )
    }

    fun startVideoSession(config: UiPipelineConfig): String =
        core.startVideoSession(config.toFfi())

    fun processVideoFrame(
        sessionId: String,
        rgbaBytes: ByteArray,
        srcWidth: Int,
        srcHeight: Int,
        rotationDeg: Int,
        mirrorX: Boolean,
        timestampNs: Long,
    ): VideoFrameOutputData {
        val result = core.processVideoFrame(
            sessionId = sessionId,
            rgbaBytes = rgbaBytes,
            srcWidth = srcWidth.toUInt(),
            srcHeight = srcHeight.toUInt(),
            rotationDeg = ((rotationDeg % 360 + 360) % 360).toUShort(),
            mirrorX = mirrorX,
            timestampNs = timestampNs,
        )
        val processedFrame = result.frame
        val bitmap = processedFrame?.let {
            rgbaBytesToBitmap(it.rgbaBytes, it.width.toInt(), it.height.toInt())
        }
        return VideoFrameOutputData(
            shouldEncode = result.shouldEncode,
            presentationTimeUs = result.presentationTimeUs,
            bitmap = bitmap,
            width = processedFrame?.width?.toInt() ?: 0,
            height = processedFrame?.height?.toInt() ?: 0,
        )
    }

    fun finishVideoSession(sessionId: String): VideoSummaryData {
        val summary = core.finishVideoSession(sessionId)
        return VideoSummaryData(
            sessionId = summary.sessionId,
            framesReceived = summary.framesReceived.toLong(),
            framesEncoded = summary.framesEncoded.toLong(),
            durationMs = summary.durationMs.toLong(),
            width = summary.width.toInt(),
            height = summary.height.toInt(),
            targetFps = summary.targetFps.toInt(),
        )
    }

    fun listPresets(): List<UiPreset> =
        core.listPresets().map { UiPreset.fromFfi(it) }

    fun savePreset(preset: UiPreset): UiPreset =
        UiPreset.fromFfi(core.savePreset(preset.toFfi()))

    fun deletePreset(id: String) {
        core.deletePreset(id)
    }

    fun exportPresetJson(id: String): String =
        core.exportPresetJson(id)

    fun importPresetJson(json: String): UiPreset =
        UiPreset.fromFfi(core.importPresetJson(json))

    fun getSettings(): UiSettings =
        UiSettings.fromFfi(core.getSettings())

    fun updateSettings(settings: UiSettings): UiSettings =
        UiSettings.fromFfi(core.updateSettings(settings.toFfi()))

    fun recordCapture(entry: UiCaptureItem): UiCaptureItem =
        UiCaptureItem.fromFfi(core.recordCapture(entry.toFfi()))

    fun listCaptures(limit: Int = 100, offset: Int = 0): List<UiCaptureItem> =
        core.listCaptures(limit.coerceIn(1, 200).toUInt(), offset.coerceAtLeast(0).toUInt())
            .map { UiCaptureItem.fromFfi(it) }

    fun deleteCaptureRecord(id: String) {
        core.deleteCaptureRecord(id)
    }

    fun listRegisteredModules(): List<UiModuleInfo> =
        core.listRegisteredModules().map { UiModuleInfo.fromFfi(it) }

    fun importLutCube(name: String, cubeText: String): UiLut3DStatus =
        UiLut3DStatus.fromFfi(core.importLutCube(name, cubeText))

    fun setLutEnabled(enabled: Boolean): UiLut3DStatus =
        UiLut3DStatus.fromFfi(core.setLutEnabled(enabled))

    fun setLutStrength(strength: Float): UiLut3DStatus =
        UiLut3DStatus.fromFfi(core.setLutStrength(strength.coerceIn(0f, 1f)))

    fun clearLut(): UiLut3DStatus =
        UiLut3DStatus.fromFfi(core.clearLut())

    fun getLutStatus(): UiLut3DStatus =
        UiLut3DStatus.fromFfi(core.getLutStatus())

    override fun close() {
        core.close()
    }

    companion object {
        fun rgbaBytesToBitmap(bytes: ByteArray, width: Int, height: Int): Bitmap {
            val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
            bitmap.copyPixelsFromBuffer(ByteBuffer.wrap(bytes))
            return bitmap
        }
    }
}
