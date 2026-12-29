package com.mystify.android.platform

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.DocumentsContract
import java.io.File
import java.io.FileOutputStream
import java.lang.ref.WeakReference
import java.security.MessageDigest
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference

/**
 * Pure, JVM-testable path and file policy for Android SAF imports.
 * Prevents path traversal, unsafe extensions, symlink escapes, and disk exhaustion.
 */
object SafPathPolicy {
    const val KIND_FOLDER: Int = 0
    const val KIND_IMAGE: Int = 1
    const val KIND_EXTENSION: Int = 2
    const val KIND_THEME: Int = 3

    const val MAX_DEPTH: Int = 8
    const val MAX_FILES: Int = 500
    const val MAX_SEGMENT_LEN: Int = 180
    const val MAX_AUDIO_BYTES: Long = 256L * 1024L * 1024L
    const val MAX_LYRIC_BYTES: Long = 128L * 1024L
    const val MAX_IMAGE_BYTES: Long = 8L * 1024L * 1024L
    const val MAX_SCRIPT_OR_CSS_BYTES: Long = 1L * 1024L * 1024L
    const val MAX_TREE_BYTES: Long = 2L * 1024L * 1024L * 1024L

    private val AUDIO_EXTS = setOf("mp3", "flac", "ogg", "oga", "wav", "m4a", "aac")
    private val LYRIC_EXTS = setOf("lrc", "xml", "txt")
    private val IMAGE_EXTS = setOf("png", "jpg", "jpeg")
    private val EXTENSION_EXTS = setOf("js")
    private val THEME_EXTS = setOf("css")

    /**
     * Validates a single SAF display-name path segment. Returns null if the segment
     * contains traversal tokens, separators, alternate-stream colons, or control chars.
     */
    fun sanitizeSegment(raw: String): String? {
        if (raw.isEmpty() || raw.length > MAX_SEGMENT_LEN) return null
        if (raw == "." || raw == "..") return null
        if (raw.any { it.code < 0x20 || it.code == 0x7F }) return null
        if (raw.contains('/') || raw.contains('\\') || raw.contains(':')) return null
        if (raw.startsWith(' ') || raw.endsWith('.') || raw.endsWith(' ')) return null
        val trimmed = raw.trim()
        if (trimmed.isEmpty() || trimmed == "." || trimmed == "..") return null
        if (trimmed.contains("..")) {
            // Allow double dots only inside safe filenames like "a..b.mp3", never as a segment.
            val dotParts = trimmed.split('/')
            if (dotParts.any { it == ".." }) return null
        }
        return trimmed
    }

    fun extensionOf(name: String): String {
        val dot = name.lastIndexOf('.')
        if (dot <= 0 || dot == name.length - 1) return ""
        return name.substring(dot + 1).lowercase()
    }

    fun isAllowedExtension(name: String, kind: Int): Boolean {
        val ext = extensionOf(name)
        if (ext.isEmpty()) return false
        return when (kind) {
            KIND_FOLDER -> ext in AUDIO_EXTS || ext in LYRIC_EXTS
            KIND_IMAGE -> ext in IMAGE_EXTS
            KIND_EXTENSION -> ext in EXTENSION_EXTS
            KIND_THEME -> ext in THEME_EXTS
            else -> false
        }
    }

    fun maxBytesFor(name: String, kind: Int): Long? {
        val ext = extensionOf(name)
        return when (kind) {
            KIND_FOLDER -> when (ext) {
                in AUDIO_EXTS -> MAX_AUDIO_BYTES
                in LYRIC_EXTS -> MAX_LYRIC_BYTES
                else -> null
            }
            KIND_IMAGE -> if (ext in IMAGE_EXTS) MAX_IMAGE_BYTES else null
            KIND_EXTENSION -> if (ext in EXTENSION_EXTS) MAX_SCRIPT_OR_CSS_BYTES else null
            KIND_THEME -> if (ext in THEME_EXTS) MAX_SCRIPT_OR_CSS_BYTES else null
            else -> null
        }
    }

    /**
     * Resolves validated relative segments strictly under [root].
     * Fails closed if any segment is invalid or if the canonical path escapes [root].
     */
    fun resolveWithinRoot(root: File, rawSegments: List<String>): File? {
        if (rawSegments.isEmpty()) return null
        val safeSegments = ArrayList<String>(rawSegments.size)
        for (raw in rawSegments) {
            val clean = sanitizeSegment(raw) ?: return null
            safeSegments.add(clean)
        }
        return runCatching {
            val canonicalRoot = root.canonicalFile
            var current = canonicalRoot
            for (seg in safeSegments) {
                current = File(current, seg)
            }
            val canonicalTarget = current.canonicalFile
            val rootPrefix = canonicalRoot.path.let {
                if (it.endsWith(File.separator)) it else it + File.separator
            }
            if (!canonicalTarget.path.startsWith(rootPrefix)) {
                null
            } else {
                canonicalTarget
            }
        }.getOrNull()
    }

    /**
     * Produces a deterministic, filesystem-safe 16-hex-char directory key for a SAF URI.
     */
    fun treeKey(uriString: String): String {
        val digest = MessageDigest.getInstance("SHA-256").digest(uriString.toByteArray(Charsets.UTF_8))
        val sb = StringBuilder(16)
        for (i in 0 until 8) {
            val b = digest[i].toInt() and 0xFF
            sb.append("0123456789abcdef"[b ushr 4])
            sb.append("0123456789abcdef"[b and 0x0F])
        }
        return sb.toString()
    }
}

/**
 * Android Storage Access Framework (SAF) bridge invoked by `crates/mystify/src/native.rs`.
 * Uses `ACTION_OPEN_DOCUMENT_TREE` and `ACTION_OPEN_DOCUMENT` with zero broad storage permissions.
 * Selected files are validated and copied atomically inside `filesDir/mystify/saf_imports/`.
 */
object SafBridge {
    private const val PICK_TIMEOUT_SECONDS: Long = 300L

    private class PendingPick(val kind: Int) {
        val latch = CountDownLatch(1)
        val resultPath = AtomicReference<String?>(null)
    }

    private val activityRef = AtomicReference<WeakReference<Activity>?>(null)
    private val launcherRef = AtomicReference<((Intent) -> Boolean)?>(null)
    private val pendingRef = AtomicReference<PendingPick?>(null)
    private val mainHandler by lazy { Handler(Looper.getMainLooper()) }

    fun attach(activity: Activity, launcher: (Intent) -> Boolean) {
        activityRef.set(WeakReference(activity))
        launcherRef.set(launcher)
    }

    fun detach(activity: Activity) {
        val current = activityRef.get()?.get()
        if (current === activity) {
            cancelPending()
            activityRef.set(null)
            launcherRef.set(null)
        }
    }

    fun cancelPending() {
        pendingRef.getAndSet(null)?.latch?.countDown()
    }

    fun onActivityResult(resultCode: Int, data: Intent?) {
        val pending = pendingRef.getAndSet(null) ?: return
        val activity = activityRef.get()?.get()
        if (resultCode != Activity.RESULT_OK || data == null || activity == null) {
            pending.latch.countDown()
            return
        }
        val uri = data.data
        if (uri == null || uri.scheme != "content") {
            pending.latch.countDown()
            return
        }
        val appContext = activity.applicationContext
        Thread {
            try {
                if (pending.kind == SafPathPolicy.KIND_FOLDER) {
                    val flags = data.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION
                    if (flags != 0) {
                        runCatching {
                            appContext.contentResolver.takePersistableUriPermission(
                                uri,
                                Intent.FLAG_GRANT_READ_URI_PERMISSION
                            )
                        }
                    }
                    pending.resultPath.set(importTree(appContext, uri))
                } else {
                    pending.resultPath.set(importSingleDocument(appContext, uri, pending.kind))
                }
            } finally {
                pending.latch.countDown()
            }
        }.start()
    }

    @JvmStatic
    fun pickFolder(): String? = startPick(SafPathPolicy.KIND_FOLDER)

    @JvmStatic
    fun pickImage(): String? = startPick(SafPathPolicy.KIND_IMAGE)

    @JvmStatic
    fun pickExtension(): String? = startPick(SafPathPolicy.KIND_EXTENSION)

    @JvmStatic
    fun pickTheme(): String? = startPick(SafPathPolicy.KIND_THEME)

    private fun startPick(kind: Int): String? {
        // Avoid deadlocking if ever called from the UI thread.
        if (Looper.myLooper() == Looper.getMainLooper()) return null
        val launch = launcherRef.get() ?: return null
        val pending = PendingPick(kind)
        if (!pendingRef.compareAndSet(null, pending)) {
            return null
        }
        val intent = buildIntent(kind)
        val dispatched = AtomicReference(false)
        val dispatchLatch = CountDownLatch(1)
        mainHandler.post {
            try {
                dispatched.set(runCatching { launch(intent) }.getOrDefault(false))
            } finally {
                dispatchLatch.countDown()
            }
        }
        if (!dispatchLatch.await(2L, TimeUnit.SECONDS) || !dispatched.get()) {
            pendingRef.compareAndSet(pending, null)
            return null
        }
        pending.latch.await(PICK_TIMEOUT_SECONDS, TimeUnit.SECONDS)
        pendingRef.compareAndSet(pending, null)
        return pending.resultPath.get()
    }

    private fun buildIntent(kind: Int): Intent = when (kind) {
        SafPathPolicy.KIND_FOLDER -> Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
            addFlags(
                Intent.FLAG_GRANT_READ_URI_PERMISSION or
                    Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION or
                    Intent.FLAG_GRANT_PREFIX_URI_PERMISSION
            )
        }
        SafPathPolicy.KIND_IMAGE -> Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "image/*"
            putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("image/png", "image/jpeg"))
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        else -> Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
    }

    private fun importsRoot(context: Context): File =
        File(context.filesDir, "mystify/saf_imports")

    private fun importSingleDocument(context: Context, uri: Uri, kind: Int): String? {
        val resolver = context.contentResolver
        val displayName = queryDisplayName(resolver, uri) ?: return null
        val safeName = SafPathPolicy.sanitizeSegment(displayName) ?: return null
        val maxBytes = SafPathPolicy.maxBytesFor(safeName, kind) ?: return null
        val ext = SafPathPolicy.extensionOf(safeName)
        val root = importsRoot(context)
        val storedName = "single-$kind-${SafPathPolicy.treeKey(uri.toString())}.$ext"
        val target = SafPathPolicy.resolveWithinRoot(root, listOf("single", storedName)) ?: return null
        target.parentFile?.mkdirs() ?: return null
        return if (copyBounded(resolver, uri, target, maxBytes) != null) {
            target.absolutePath
        } else {
            null
        }
    }

    private fun importTree(context: Context, treeUri: Uri): String? {
        val resolver = context.contentResolver
        val rootDocId = runCatching { DocumentsContract.getTreeDocumentId(treeUri) }.getOrNull()
            ?: return null
        val root = importsRoot(context)
        val key = SafPathPolicy.treeKey(treeUri.toString())
        val destDir = SafPathPolicy.resolveWithinRoot(root, listOf(key)) ?: return null
        if (!destDir.exists() && !destDir.mkdirs()) return null

        val queue = ArrayDeque<Pair<String, List<String>>>()
        queue.add(rootDocId to emptyList())
        var filesCopied = 0
        var totalBytes = 0L

        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_SIZE
        )

        while (queue.isNotEmpty() && filesCopied < SafPathPolicy.MAX_FILES && totalBytes < SafPathPolicy.MAX_TREE_BYTES) {
            val (parentId, relParts) = queue.removeFirst()
            if (relParts.size > SafPathPolicy.MAX_DEPTH) continue
            val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentId)
            runCatching {
                resolver.query(childrenUri, projection, null, null, null)?.use { cursor ->
                    while (cursor.moveToNext() && filesCopied < SafPathPolicy.MAX_FILES) {
                        val docId = cursor.getString(0) ?: continue
                        val rawName = cursor.getString(1) ?: continue
                        val mime = cursor.getString(2) ?: ""
                        val reportedSize = if (cursor.isNull(3)) -1L else cursor.getLong(3)
                        val cleanName = SafPathPolicy.sanitizeSegment(rawName) ?: continue
                        val nextParts = relParts + cleanName

                        if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                            if (nextParts.size <= SafPathPolicy.MAX_DEPTH) {
                                queue.add(docId to nextParts)
                            }
                            continue
                        }
                        val maxBytes = SafPathPolicy.maxBytesFor(cleanName, SafPathPolicy.KIND_FOLDER)
                            ?: continue
                        if (reportedSize > maxBytes || totalBytes + maxBytes.coerceAtLeast(0L) < 0L) {
                            continue
                        }
                        val target = SafPathPolicy.resolveWithinRoot(destDir, nextParts) ?: continue
                        target.parentFile?.mkdirs() ?: continue
                        val docUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, docId)
                        val remaining = (SafPathPolicy.MAX_TREE_BYTES - totalBytes).coerceAtMost(maxBytes)
                        val written = copyBounded(resolver, docUri, target, remaining)
                        if (written != null) {
                            totalBytes += written
                            filesCopied += 1
                        }
                    }
                }
            }
        }
        return destDir.absolutePath
    }

    private fun queryDisplayName(resolver: android.content.ContentResolver, uri: Uri): String? {
        val projection = arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
        return runCatching {
            resolver.query(uri, projection, null, null, null)?.use { cursor ->
                if (cursor.moveToFirst()) cursor.getString(0) else null
            }
        }.getOrNull()
    }

    private fun copyBounded(
        resolver: android.content.ContentResolver,
        uri: Uri,
        target: File,
        maxBytes: Long
    ): Long? {
        if (maxBytes <= 0L) return null
        val part = File(target.parentFile, "${target.name}.part")
        var copied = 0L
        val ok = runCatching {
            resolver.openInputStream(uri)?.use { input ->
                FileOutputStream(part).use { out ->
                    val buf = ByteArray(16 * 1024)
                    while (true) {
                        val read = input.read(buf)
                        if (read <= 0) break
                        copied += read
                        if (copied > maxBytes) {
                            throw IllegalStateException("SAF file exceeds size limit")
                        }
                        out.write(buf, 0, read)
                    }
                    out.flush()
                }
            } ?: return null
            if (copied == 0L) {
                throw IllegalStateException("Empty SAF file")
            }
            if (target.exists()) {
                target.delete()
            }
            if (!part.renameTo(target)) {
                throw IllegalStateException("Failed to rename SAF import")
            }
            true
        }.getOrDefault(false)
        if (!ok) {
            part.delete()
            return null
        }
        return copied
    }
}
