package com.opendigicam.app.camera

import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.provider.OpenableColumns
import androidx.exifinterface.media.ExifInterface
import java.io.ByteArrayInputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream

data class SavedMediaResult(
    val uriString: String,
    val fileName: String,
    val fileSizeBytes: Long,
)

data class LoadedGalleryImage(
    val uriString: String,
    val bytes: ByteArray,
    val exifRotationDeg: Int,
)

/**
 * Pengelola penyimpanan lokal MediaStore (Pictures/OpenDigiCam & Movies/OpenDigiCam)
 * yang kompatibel mulai Android 8.0 (API 26) hingga Android 15+ (API 35).
 */
class MediaStoreSaver(private val context: Context) {

    fun saveJpegPhoto(jpegBytes: ByteArray, fileName: String): SavedMediaResult {
        val resolver = context.contentResolver
        val safeName = if (fileName.endsWith(".jpg", ignoreCase = true)) fileName else "$fileName.jpg"

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val values = ContentValues().apply {
                put(MediaStore.Images.Media.DISPLAY_NAME, safeName)
                put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
                put(MediaStore.Images.Media.RELATIVE_PATH, "${Environment.DIRECTORY_PICTURES}/OpenDigiCam")
                put(MediaStore.Images.Media.IS_PENDING, 1)
            }
            val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
                ?: throw IllegalStateException("Gagal membuat entri MediaStore untuk foto.")
            try {
                resolver.openOutputStream(uri)?.use { out ->
                    out.write(jpegBytes)
                    out.flush()
                } ?: throw IllegalStateException("Gagal membuka OutputStream MediaStore.")

                val done = ContentValues().apply {
                    put(MediaStore.Images.Media.IS_PENDING, 0)
                }
                resolver.update(uri, done, null, null)
                return SavedMediaResult(
                    uriString = uri.toString(),
                    fileName = safeName,
                    fileSizeBytes = jpegBytes.size.toLong(),
                )
            } catch (err: Exception) {
                resolver.delete(uri, null, null)
                throw err
            }
        } else {
            @Suppress("DEPRECATION")
            val dir = File(
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_PICTURES),
                "OpenDigiCam"
            )
            if (!dir.exists()) dir.mkdirs()
            val outFile = File(dir, safeName)
            FileOutputStream(outFile).use { it.write(jpegBytes) }

            val values = ContentValues().apply {
                put(MediaStore.Images.Media.DISPLAY_NAME, safeName)
                put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
                @Suppress("DEPRECATION")
                put(MediaStore.Images.Media.DATA, outFile.absolutePath)
            }
            val uri = resolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
                ?: Uri.fromFile(outFile)
            return SavedMediaResult(
                uriString = uri.toString(),
                fileName = safeName,
                fileSizeBytes = jpegBytes.size.toLong(),
            )
        }
    }

    fun saveMp4Video(tempVideoFile: File, fileName: String): SavedMediaResult {
        val resolver = context.contentResolver
        val safeName = if (fileName.endsWith(".mp4", ignoreCase = true)) fileName else "$fileName.mp4"
        val sizeBytes = tempVideoFile.length()

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val values = ContentValues().apply {
                put(MediaStore.Video.Media.DISPLAY_NAME, safeName)
                put(MediaStore.Video.Media.MIME_TYPE, "video/mp4")
                put(MediaStore.Video.Media.RELATIVE_PATH, "${Environment.DIRECTORY_MOVIES}/OpenDigiCam")
                put(MediaStore.Video.Media.IS_PENDING, 1)
            }
            val uri = resolver.insert(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, values)
                ?: throw IllegalStateException("Gagal membuat entri MediaStore untuk video.")
            try {
                resolver.openOutputStream(uri)?.use { out ->
                    FileInputStream(tempVideoFile).use { input ->
                        input.copyTo(out)
                    }
                    out.flush()
                } ?: throw IllegalStateException("Gagal membuka OutputStream video MediaStore.")

                val done = ContentValues().apply {
                    put(MediaStore.Video.Media.IS_PENDING, 0)
                }
                resolver.update(uri, done, null, null)
                return SavedMediaResult(
                    uriString = uri.toString(),
                    fileName = safeName,
                    fileSizeBytes = sizeBytes,
                )
            } catch (err: Exception) {
                resolver.delete(uri, null, null)
                throw err
            }
        } else {
            @Suppress("DEPRECATION")
            val dir = File(
                Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_MOVIES),
                "OpenDigiCam"
            )
            if (!dir.exists()) dir.mkdirs()
            val outFile = File(dir, safeName)
            FileInputStream(tempVideoFile).use { input ->
                FileOutputStream(outFile).use { out ->
                    input.copyTo(out)
                }
            }
            val values = ContentValues().apply {
                put(MediaStore.Video.Media.DISPLAY_NAME, safeName)
                put(MediaStore.Video.Media.MIME_TYPE, "video/mp4")
                @Suppress("DEPRECATION")
                put(MediaStore.Video.Media.DATA, outFile.absolutePath)
            }
            val uri = resolver.insert(MediaStore.Video.Media.EXTERNAL_CONTENT_URI, values)
                ?: Uri.fromFile(outFile)
            return SavedMediaResult(
                uriString = uri.toString(),
                fileName = safeName,
                fileSizeBytes = sizeBytes,
            )
        }
    }

    fun loadGalleryImage(uri: Uri): LoadedGalleryImage {
        val bytes = context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
            ?: throw IllegalStateException("Gagal membaca berkas gambar dari galeri.")
        val rotation = runCatching {
            val exif = ExifInterface(ByteArrayInputStream(bytes))
            when (exif.getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)) {
                ExifInterface.ORIENTATION_ROTATE_90 -> 90
                ExifInterface.ORIENTATION_ROTATE_180 -> 180
                ExifInterface.ORIENTATION_ROTATE_270 -> 270
                else -> 0
            }
        }.getOrDefault(0)
        return LoadedGalleryImage(
            uriString = uri.toString(),
            bytes = bytes,
            exifRotationDeg = rotation,
        )
    }

    fun openMediaExternal(uriString: String, isVideo: Boolean) {
        val uri = Uri.parse(uriString)
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, if (isVideo) "video/mp4" else "image/jpeg")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { context.startActivity(intent) }
    }

    fun shareMedia(uriString: String, isVideo: Boolean) {
        val uri = Uri.parse(uriString)
        val shareIntent = Intent(Intent.ACTION_SEND).apply {
            type = if (isVideo) "video/mp4" else "image/jpeg"
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        val chooser = Intent.createChooser(shareIntent, "Bagikan hasil OpenDigiCam").apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { context.startActivity(chooser) }
    }

    /**
     * Membaca berkas teks `.cube` 3D LUT dari URI pemilih dokumen Android (maks. 16 MB).
     */
    fun loadCubeLutText(uri: Uri): Pair<String, String> {
        var displayName = "Custom LUT"
        context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                    if (idx >= 0) {
                        val rawName = cursor.getString(idx)
                        if (!rawName.isNullOrBlank()) {
                            displayName = rawName.removeSuffix(".cube").removeSuffix(".CUBE")
                        }
                    }
                }
            }

        val bytes = context.contentResolver.openInputStream(uri)?.use { input ->
            val maxBytes = 16 * 1024 * 1024
            val buffer = ByteArray(8192)
            val out = java.io.ByteArrayOutputStream()
            var total = 0
            while (true) {
                val read = input.read(buffer)
                if (read <= 0) break
                total += read
                if (total > maxBytes) {
                    throw IllegalArgumentException("Ukuran berkas .cube melebihi batas 16 MB.")
                }
                out.write(buffer, 0, read)
            }
            out.toByteArray()
        } ?: throw IllegalStateException("Gagal membaca berkas .cube yang dipilih.")

        return displayName to bytes.toString(Charsets.UTF_8)
    }
}
