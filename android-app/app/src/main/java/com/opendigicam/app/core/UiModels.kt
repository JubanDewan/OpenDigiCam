package com.opendigicam.app.core

import uniffi.opendigicam_core.FfiAppSettings
import uniffi.opendigicam_core.FfiAspectRatio
import uniffi.opendigicam_core.FfiCameraFacing
import uniffi.opendigicam_core.FfiCameraPreset
import uniffi.opendigicam_core.FfiCaptureHistoryEntry
import uniffi.opendigicam_core.FfiCapturePipelineConfig
import uniffi.opendigicam_core.FfiCustomResolutionOption
import uniffi.opendigicam_core.FfiDateStampConfig
import uniffi.opendigicam_core.FfiEffectParams
import uniffi.opendigicam_core.FfiFeatureModuleInfo
import uniffi.opendigicam_core.FfiFlashMode
import uniffi.opendigicam_core.FfiGridMode
import uniffi.opendigicam_core.FfiLut3DStatus
import uniffi.opendigicam_core.FfiMediaKind
import uniffi.opendigicam_core.FfiParamSpec
import uniffi.opendigicam_core.FfiResizeFilter
import uniffi.opendigicam_core.FfiResolutionSpec
import uniffi.opendigicam_core.FfiStampCorner
import uniffi.opendigicam_core.FfiStampFormat
import uniffi.opendigicam_core.FfiVideoConfig

enum class UiAspectRatio(val label: String, val ratioValue: Float) {
    FOUR_THREE("4:3", 3f / 4f),
    SQUARE("1:1", 1f),
    SIXTEEN_NINE("16:9", 9f / 16f);

    fun toFfi(): FfiAspectRatio = when (this) {
        FOUR_THREE -> FfiAspectRatio.FOUR_THREE
        SQUARE -> FfiAspectRatio.SQUARE
        SIXTEEN_NINE -> FfiAspectRatio.SIXTEEN_NINE
    }

    companion object {
        fun fromFfi(v: FfiAspectRatio): UiAspectRatio = when (v) {
            FfiAspectRatio.FOUR_THREE -> FOUR_THREE
            FfiAspectRatio.SQUARE -> SQUARE
            FfiAspectRatio.SIXTEEN_NINE -> SIXTEEN_NINE
        }
    }
}

enum class UiResizeFilter(val label: String) {
    NEAREST("Nearest (Pixel)"),
    BILINEAR("Bilinear (Halus)"),
    LANCZOS("Lanczos (Tajam)");

    fun toFfi(): FfiResizeFilter = when (this) {
        NEAREST -> FfiResizeFilter.NEAREST
        BILINEAR -> FfiResizeFilter.BILINEAR
        LANCZOS -> FfiResizeFilter.LANCZOS
    }

    companion object {
        fun fromFfi(v: FfiResizeFilter): UiResizeFilter = when (v) {
            FfiResizeFilter.NEAREST -> NEAREST
            FfiResizeFilter.BILINEAR -> BILINEAR
            FfiResizeFilter.LANCZOS -> LANCZOS
        }
    }
}

enum class UiStampCorner(val label: String) {
    BOTTOM_RIGHT("Kanan Bawah"),
    BOTTOM_LEFT("Kiri Bawah"),
    TOP_RIGHT("Kanan Atas"),
    TOP_LEFT("Kiri Atas");

    fun toFfi(): FfiStampCorner = when (this) {
        BOTTOM_RIGHT -> FfiStampCorner.BOTTOM_RIGHT
        BOTTOM_LEFT -> FfiStampCorner.BOTTOM_LEFT
        TOP_RIGHT -> FfiStampCorner.TOP_RIGHT
        TOP_LEFT -> FfiStampCorner.TOP_LEFT
    }

    companion object {
        fun fromFfi(v: FfiStampCorner): UiStampCorner = when (v) {
            FfiStampCorner.BOTTOM_RIGHT -> BOTTOM_RIGHT
            FfiStampCorner.BOTTOM_LEFT -> BOTTOM_LEFT
            FfiStampCorner.TOP_RIGHT -> TOP_RIGHT
            FfiStampCorner.TOP_LEFT -> TOP_LEFT
        }
    }
}

enum class UiStampFormat(val label: String, val example: String) {
    SHORT_YEAR_YMD("'YY MM DD", "'03 12 13"),
    DOT_YMD("YYYY.MM.DD", "2003.12.13"),
    FULL_DMY_TIME("DD/MM/YYYY HH:MM", "13/12/2003 20:44"),
    ISO_DATE("YYYY-MM-DD", "2003-12-13");

    fun toFfi(): FfiStampFormat = when (this) {
        SHORT_YEAR_YMD -> FfiStampFormat.SHORT_YEAR_YMD
        DOT_YMD -> FfiStampFormat.DOT_YMD
        FULL_DMY_TIME -> FfiStampFormat.FULL_DMY_TIME
        ISO_DATE -> FfiStampFormat.ISO_DATE
    }

    companion object {
        fun fromFfi(v: FfiStampFormat): UiStampFormat = when (v) {
            FfiStampFormat.SHORT_YEAR_YMD -> SHORT_YEAR_YMD
            FfiStampFormat.DOT_YMD -> DOT_YMD
            FfiStampFormat.FULL_DMY_TIME -> FULL_DMY_TIME
            FfiStampFormat.ISO_DATE -> ISO_DATE
        }
    }
}

enum class UiCameraFacing {
    BACK,
    FRONT;

    fun toFfi(): FfiCameraFacing = when (this) {
        BACK -> FfiCameraFacing.BACK
        FRONT -> FfiCameraFacing.FRONT
    }

    companion object {
        fun fromFfi(v: FfiCameraFacing): UiCameraFacing = when (v) {
            FfiCameraFacing.BACK -> BACK
            FfiCameraFacing.FRONT -> FRONT
        }
    }
}

enum class UiFlashMode(val label: String) {
    OFF("OFF"),
    ON("ON"),
    AUTO("AUTO"),
    TORCH("TORCH");

    fun next(): UiFlashMode = when (this) {
        OFF -> AUTO
        AUTO -> ON
        ON -> TORCH
        TORCH -> OFF
    }

    fun toFfi(): FfiFlashMode = when (this) {
        OFF -> FfiFlashMode.OFF
        ON -> FfiFlashMode.ON
        AUTO -> FfiFlashMode.AUTO
        TORCH -> FfiFlashMode.TORCH
    }

    companion object {
        fun fromFfi(v: FfiFlashMode): UiFlashMode = when (v) {
            FfiFlashMode.OFF -> OFF
            FfiFlashMode.ON -> ON
            FfiFlashMode.AUTO -> AUTO
            FfiFlashMode.TORCH -> TORCH
        }
    }
}

enum class UiGridMode(val label: String) {
    OFF("OFF"),
    RULE_OF_THIRDS("3x3"),
    GOLDEN_RATIO("GOLD");

    fun next(): UiGridMode = when (this) {
        OFF -> RULE_OF_THIRDS
        RULE_OF_THIRDS -> GOLDEN_RATIO
        GOLDEN_RATIO -> OFF
    }

    fun toFfi(): FfiGridMode = when (this) {
        OFF -> FfiGridMode.OFF
        RULE_OF_THIRDS -> FfiGridMode.RULE_OF_THIRDS
        GOLDEN_RATIO -> FfiGridMode.GOLDEN_RATIO
    }

    companion object {
        fun fromFfi(v: FfiGridMode): UiGridMode = when (v) {
            FfiGridMode.OFF -> OFF
            FfiGridMode.RULE_OF_THIRDS -> RULE_OF_THIRDS
            FfiGridMode.GOLDEN_RATIO -> GOLDEN_RATIO
        }
    }
}

enum class UiMediaKind(val label: String) {
    PHOTO("Foto"),
    VIDEO("Video"),
    GALLERY_EDIT("Edit Galeri");

    fun toFfi(): FfiMediaKind = when (this) {
        PHOTO -> FfiMediaKind.PHOTO
        VIDEO -> FfiMediaKind.VIDEO
        GALLERY_EDIT -> FfiMediaKind.GALLERY_EDIT
    }

    companion object {
        fun fromFfi(v: FfiMediaKind): UiMediaKind = when (v) {
            FfiMediaKind.PHOTO -> PHOTO
            FfiMediaKind.VIDEO -> VIDEO
            FfiMediaKind.GALLERY_EDIT -> GALLERY_EDIT
        }
    }
}

data class UiResolutionSpec(
    val width: Int = 640,
    val height: Int = 480,
    val resizeFilter: UiResizeFilter = UiResizeFilter.BILINEAR,
    val aspectRatio: UiAspectRatio = UiAspectRatio.FOUR_THREE,
) {
    fun megapixelLabel(): String {
        val mp = (width.toDouble() * height.toDouble()) / 1_000_000.0
        return if (mp < 1.0) String.format("%.2f MP", mp) else String.format("%.1f MP", mp)
    }

    fun toFfi(): FfiResolutionSpec = FfiResolutionSpec(
        width = width.coerceIn(64, 4096).toUInt(),
        height = height.coerceIn(64, 4096).toUInt(),
        resizeFilter = resizeFilter.toFfi(),
        aspectRatio = aspectRatio.toFfi(),
    )

    companion object {
        fun fromFfi(v: FfiResolutionSpec): UiResolutionSpec = UiResolutionSpec(
            width = v.width.toInt(),
            height = v.height.toInt(),
            resizeFilter = UiResizeFilter.fromFfi(v.resizeFilter),
            aspectRatio = UiAspectRatio.fromFfi(v.aspectRatio),
        )
    }
}

data class UiEffectParams(
    val exposure: Float = 0f,
    val contrast: Float = 1.05f,
    val saturation: Float = 1.0f,
    val warmth: Float = 0.08f,
    val tint: Float = 0f,
    val grainAmount: Float = 0.14f,
    val grainSize: Float = 1.2f,
    val chromaticAberration: Float = 0.6f,
    val vignette: Float = 0.22f,
    val bloom: Float = 0.15f,
    val softness: Float = 0.1f,
    val colorLevels: Int = 0,
    val ditherAmount: Float = 0f,
    val ccdSmear: Float = 0f,
    val jpegQuality: Int = 72,
    val extraParamsJson: String = "{}",
) {
    fun toFfi(): FfiEffectParams = FfiEffectParams(
        exposure = exposure.coerceIn(-2f, 2f),
        contrast = contrast.coerceIn(0.2f, 2f),
        saturation = saturation.coerceIn(0f, 2f),
        warmth = warmth.coerceIn(-1f, 1f),
        tint = tint.coerceIn(-1f, 1f),
        grainAmount = grainAmount.coerceIn(0f, 1f),
        grainSize = grainSize.coerceIn(1f, 4f),
        chromaticAberration = chromaticAberration.coerceIn(0f, 8f),
        vignette = vignette.coerceIn(0f, 1f),
        bloom = bloom.coerceIn(0f, 1f),
        softness = softness.coerceIn(-1f, 1f),
        colorLevels = (if (colorLevels in 2..64) colorLevels else 0).toUByte(),
        ditherAmount = ditherAmount.coerceIn(0f, 1f),
        ccdSmear = ccdSmear.coerceIn(0f, 1f),
        jpegQuality = jpegQuality.coerceIn(10, 100).toUByte(),
        extraParamsJson = extraParamsJson.ifBlank { "{}" },
    )

    companion object {
        fun fromFfi(v: FfiEffectParams): UiEffectParams = UiEffectParams(
            exposure = v.exposure,
            contrast = v.contrast,
            saturation = v.saturation,
            warmth = v.warmth,
            tint = v.tint,
            grainAmount = v.grainAmount,
            grainSize = v.grainSize,
            chromaticAberration = v.chromaticAberration,
            vignette = v.vignette,
            bloom = v.bloom,
            softness = v.softness,
            colorLevels = v.colorLevels.toInt(),
            ditherAmount = v.ditherAmount,
            ccdSmear = v.ccdSmear,
            jpegQuality = v.jpegQuality.toInt(),
            extraParamsJson = v.extraParamsJson,
        )
    }
}

data class UiDateStampConfig(
    val enabled: Boolean = true,
    val format: UiStampFormat = UiStampFormat.SHORT_YEAR_YMD,
    val corner: UiStampCorner = UiStampCorner.BOTTOM_RIGHT,
    val colorHex: String = "#FF8C1A",
    val scale: Float = 1.0f,
    val customText: String = "",
) {
    fun toFfi(): FfiDateStampConfig = FfiDateStampConfig(
        enabled = enabled,
        format = format.toFfi(),
        corner = corner.toFfi(),
        colorHex = colorHex,
        scale = scale.coerceIn(0.5f, 2.5f),
        customText = customText.trim().ifEmpty { null },
    )

    companion object {
        fun fromFfi(v: FfiDateStampConfig): UiDateStampConfig = UiDateStampConfig(
            enabled = v.enabled,
            format = UiStampFormat.fromFfi(v.format),
            corner = UiStampCorner.fromFfi(v.corner),
            colorHex = v.colorHex,
            scale = v.scale,
            customText = v.customText.orEmpty(),
        )
    }
}

data class UiVideoConfig(
    val width: Int = 640,
    val height: Int = 480,
    val targetFps: Int = 15,
    val bitrateKbps: Int = 1200,
    val recordAudio: Boolean = true,
) {
    fun toFfi(): FfiVideoConfig {
        val evenW = (width.coerceIn(128, 1920) and 1.inv()).coerceAtLeast(128)
        val evenH = (height.coerceIn(128, 1920) and 1.inv()).coerceAtLeast(128)
        return FfiVideoConfig(
            width = evenW.toUInt(),
            height = evenH.toUInt(),
            targetFps = targetFps.coerceIn(4, 60).toUInt(),
            bitrateKbps = bitrateKbps.coerceIn(200, 12000).toUInt(),
            recordAudio = recordAudio,
        )
    }

    companion object {
        fun fromFfi(v: FfiVideoConfig): UiVideoConfig = UiVideoConfig(
            width = v.width.toInt(),
            height = v.height.toInt(),
            targetFps = v.targetFps.toInt(),
            bitrateKbps = v.bitrateKbps.toInt(),
            recordAudio = v.recordAudio,
        )
    }
}

data class UiPipelineConfig(
    val resolution: UiResolutionSpec = UiResolutionSpec(),
    val effects: UiEffectParams = UiEffectParams(),
    val dateStamp: UiDateStampConfig = UiDateStampConfig(),
    val video: UiVideoConfig = UiVideoConfig(),
) {
    fun toFfi(): FfiCapturePipelineConfig = FfiCapturePipelineConfig(
        resolution = resolution.toFfi(),
        effects = effects.toFfi(),
        dateStamp = dateStamp.toFfi(),
        video = video.toFfi(),
    )
}

data class UiPreset(
    val id: String,
    val name: String,
    val description: String,
    val isBuiltin: Boolean,
    val resolution: UiResolutionSpec,
    val effects: UiEffectParams,
    val dateStamp: UiDateStampConfig,
    val video: UiVideoConfig,
    val createdAt: String = "",
    val updatedAt: String = "",
) {
    fun toPipelineConfig(): UiPipelineConfig = UiPipelineConfig(
        resolution = resolution,
        effects = effects,
        dateStamp = dateStamp,
        video = video,
    )

    fun toFfi(): FfiCameraPreset = FfiCameraPreset(
        id = id,
        name = name,
        description = description,
        isBuiltin = isBuiltin,
        resolution = resolution.toFfi(),
        effects = effects.toFfi(),
        dateStamp = dateStamp.toFfi(),
        video = video.toFfi(),
        createdAt = createdAt,
        updatedAt = updatedAt,
    )

    companion object {
        fun fromFfi(v: FfiCameraPreset): UiPreset = UiPreset(
            id = v.id,
            name = v.name,
            description = v.description,
            isBuiltin = v.isBuiltin,
            resolution = UiResolutionSpec.fromFfi(v.resolution),
            effects = UiEffectParams.fromFfi(v.effects),
            dateStamp = UiDateStampConfig.fromFfi(v.dateStamp),
            video = UiVideoConfig.fromFfi(v.video),
            createdAt = v.createdAt,
            updatedAt = v.updatedAt,
        )
    }
}

data class UiCustomResolution(
    val label: String,
    val width: Int,
    val height: Int,
) {
    fun toFfi(): FfiCustomResolutionOption = FfiCustomResolutionOption(
        label = label,
        width = width.coerceIn(64, 4096).toUInt(),
        height = height.coerceIn(64, 4096).toUInt(),
    )

    companion object {
        fun fromFfi(v: FfiCustomResolutionOption): UiCustomResolution = UiCustomResolution(
            label = v.label,
            width = v.width.toInt(),
            height = v.height.toInt(),
        )
    }
}

data class UiSettings(
    val activePresetId: String = "builtin_vga_2001",
    val cameraFacing: UiCameraFacing = UiCameraFacing.BACK,
    val flashMode: UiFlashMode = UiFlashMode.OFF,
    val timerSeconds: Int = 0,
    val gridMode: UiGridMode = UiGridMode.OFF,
    val shutterSoundEnabled: Boolean = true,
    val customResolutions: List<UiCustomResolution> = emptyList(),
) {
    fun toFfi(): FfiAppSettings = FfiAppSettings(
        activePresetId = activePresetId,
        cameraFacing = cameraFacing.toFfi(),
        flashMode = flashMode.toFfi(),
        timerSeconds = timerSeconds.toUByte(),
        gridMode = gridMode.toFfi(),
        shutterSoundEnabled = shutterSoundEnabled,
        customResolutions = customResolutions.map { it.toFfi() },
    )

    companion object {
        fun fromFfi(v: FfiAppSettings): UiSettings = UiSettings(
            activePresetId = v.activePresetId,
            cameraFacing = UiCameraFacing.fromFfi(v.cameraFacing),
            flashMode = UiFlashMode.fromFfi(v.flashMode),
            timerSeconds = v.timerSeconds.toInt(),
            gridMode = UiGridMode.fromFfi(v.gridMode),
            shutterSoundEnabled = v.shutterSoundEnabled,
            customResolutions = v.customResolutions.map { UiCustomResolution.fromFfi(it) },
        )
    }
}

data class UiCaptureItem(
    val id: String,
    val mediaKind: UiMediaKind,
    val mediaUri: String,
    val fileName: String,
    val presetId: String?,
    val presetName: String,
    val width: Int,
    val height: Int,
    val durationMs: Long?,
    val fileSizeBytes: Long,
    val createdAt: String,
) {
    fun toFfi(): FfiCaptureHistoryEntry = FfiCaptureHistoryEntry(
        id = id,
        mediaKind = mediaKind.toFfi(),
        mediaUri = mediaUri,
        fileName = fileName,
        presetId = presetId,
        presetName = presetName,
        width = width.toUInt(),
        height = height.toUInt(),
        durationMs = durationMs?.toULong(),
        fileSizeBytes = fileSizeBytes.coerceAtLeast(0L).toULong(),
        createdAt = createdAt,
    )

    companion object {
        fun fromFfi(v: FfiCaptureHistoryEntry): UiCaptureItem = UiCaptureItem(
            id = v.id,
            mediaKind = UiMediaKind.fromFfi(v.mediaKind),
            mediaUri = v.mediaUri,
            fileName = v.fileName,
            presetId = v.presetId,
            presetName = v.presetName,
            width = v.width.toInt(),
            height = v.height.toInt(),
            durationMs = v.durationMs?.toLong(),
            fileSizeBytes = v.fileSizeBytes.toLong(),
            createdAt = v.createdAt,
        )
    }
}

data class UiParamSpec(
    val key: String,
    val label: String,
    val group: String,
    val min: Float,
    val max: Float,
    val step: Float,
    val defaultValue: Float,
) {
    companion object {
        fun fromFfi(v: FfiParamSpec): UiParamSpec = UiParamSpec(
            key = v.key,
            label = v.label,
            group = v.group,
            min = v.min,
            max = v.max,
            step = v.step,
            defaultValue = v.defaultValue,
        )
    }
}

data class UiModuleInfo(
    val id: String,
    val displayName: String,
    val version: String,
    val category: String,
    val enabled: Boolean,
    val params: List<UiParamSpec>,
) {
    companion object {
        fun fromFfi(v: FfiFeatureModuleInfo): UiModuleInfo = UiModuleInfo(
            id = v.id,
            displayName = v.displayName,
            version = v.version,
            category = v.category,
            enabled = v.enabled,
            params = v.params.map { UiParamSpec.fromFfi(it) },
        )
    }
}

data class UiHealthInfo(
    val coreVersion: String,
    val sqliteVersion: String,
    val compiledFeatures: List<String>,
)

data class EncodedPhotoData(
    val jpegBytes: ByteArray,
    val width: Int,
    val height: Int,
    val suggestedFileName: String,
)

data class VideoFrameOutputData(
    val shouldEncode: Boolean,
    val presentationTimeUs: Long,
    val bitmap: android.graphics.Bitmap?,
    val width: Int,
    val height: Int,
)

data class VideoSummaryData(
    val sessionId: String,
    val framesReceived: Long,
    val framesEncoded: Long,
    val durationMs: Long,
    val width: Int,
    val height: Int,
    val targetFps: Int,
)

data class UiLut3DStatus(
    val hasLut: Boolean = false,
    val enabled: Boolean = false,
    val title: String = "",
    val gridSize: Int = 0,
    val strength: Float = 1.0f,
) {
    companion object {
        fun fromFfi(v: FfiLut3DStatus): UiLut3DStatus = UiLut3DStatus(
            hasLut = v.hasLut,
            enabled = v.enabled,
            title = v.title,
            gridSize = v.gridSize.toInt(),
            strength = v.strength,
        )
    }
}

data class UiHalftoneCrtParams(
    val halftoneEnabled: Boolean = false,
    val halftoneDotSize: Float = 6f,
    val halftoneStrength: Float = 0.85f,
    val crtEnabled: Boolean = false,
    val crtScanlineIntensity: Float = 0.45f,
    val crtScanlinePitch: Float = 3f,
    val crtPhosphorMask: Float = 0.25f,
    val crtCurvature: Float = 0.2f,
) {
    fun writeToExtraParamsJson(existingJson: String): String {
        val obj = runCatching { org.json.JSONObject(existingJson.ifBlank { "{}" }) }
            .getOrElse { org.json.JSONObject() }
        obj.put("halftone_enabled", if (halftoneEnabled) 1.0 else 0.0)
        obj.put("halftone_dot_size", halftoneDotSize.coerceIn(3f, 14f).toDouble())
        obj.put("halftone_strength", halftoneStrength.coerceIn(0f, 1f).toDouble())
        obj.put("crt_enabled", if (crtEnabled) 1.0 else 0.0)
        obj.put("crt_scanline_intensity", crtScanlineIntensity.coerceIn(0f, 1f).toDouble())
        obj.put("crt_scanline_pitch", crtScanlinePitch.coerceIn(2f, 6f).toDouble())
        obj.put("crt_phosphor_mask", crtPhosphorMask.coerceIn(0f, 1f).toDouble())
        obj.put("crt_curvature", crtCurvature.coerceIn(0f, 1f).toDouble())
        return obj.toString()
    }

    companion object {
        fun fromExtraParamsJson(json: String): UiHalftoneCrtParams {
            val obj = runCatching { org.json.JSONObject(json.ifBlank { "{}" }) }
                .getOrElse { org.json.JSONObject() }
            return UiHalftoneCrtParams(
                halftoneEnabled = obj.optDouble("halftone_enabled", 0.0) >= 0.5,
                halftoneDotSize = obj.optDouble("halftone_dot_size", 6.0).toFloat().coerceIn(3f, 14f),
                halftoneStrength = obj.optDouble("halftone_strength", 0.85).toFloat().coerceIn(0f, 1f),
                crtEnabled = obj.optDouble("crt_enabled", 0.0) >= 0.5,
                crtScanlineIntensity = obj.optDouble("crt_scanline_intensity", 0.45).toFloat().coerceIn(0f, 1f),
                crtScanlinePitch = obj.optDouble("crt_scanline_pitch", 3.0).toFloat().coerceIn(2f, 6f),
                crtPhosphorMask = obj.optDouble("crt_phosphor_mask", 0.25).toFloat().coerceIn(0f, 1f),
                crtCurvature = obj.optDouble("crt_curvature", 0.2).toFloat().coerceIn(0f, 1f),
            )
        }
    }
}
