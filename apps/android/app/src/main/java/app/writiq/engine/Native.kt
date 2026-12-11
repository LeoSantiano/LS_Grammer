package app.writiq.engine

/**
 * The Rust engine and local AI, through JNI (crates/writiq-android). Strings carry JSON for
 * structured data; offsets are UTF-16, the same units Kotlin strings use. Failures throw
 * RuntimeException. Download and generation block, so call them off the main thread.
 */
object Native {
    init {
        System.loadLibrary("writiq")
    }

    fun interface Progress {
        fun onProgress(received: Long, total: Long, stage: String)
    }

    fun interface TextSink {
        fun onText(text: String)
    }

    @JvmStatic external fun engineNew(config: String): Long
    @JvmStatic external fun engineFree(handle: Long)
    @JvmStatic external fun engineSetConfig(handle: Long, config: String)
    @JvmStatic external fun engineCheck(handle: Long, text: String): String
    @JvmStatic external fun engineRules(handle: Long): String
    @JvmStatic external fun version(): String
    @JvmStatic external fun insights(text: String): String
    @JvmStatic external fun buildPrompt(task: String, text: String, variety: String): String
    @JvmStatic external fun renderPrompt(format: String, prompt: String): String
    @JvmStatic external fun cleanOutput(task: String, original: String, raw: String): String
    @JvmStatic external fun factCheck(original: String, rewrite: String, mode: String): String
    @JvmStatic external fun diffWords(old: String, new: String): String
    @JvmStatic external fun chunks(text: String, maxChars: Long): String

    @JvmStatic external fun aiNew(modelsDir: String): Long
    @JvmStatic external fun aiStatus(handle: Long): String
    @JvmStatic external fun aiDownload(handle: Long, id: String, progress: Progress)
    @JvmStatic external fun aiCancelDownload(handle: Long, id: String)
    @JvmStatic external fun aiRemove(handle: Long, id: String)
    @JvmStatic external fun aiGenerate(handle: Long, id: String, prompt: String, params: String, sink: TextSink): String
    @JvmStatic external fun aiStop(handle: Long)
    @JvmStatic external fun aiUnload(handle: Long)
}
