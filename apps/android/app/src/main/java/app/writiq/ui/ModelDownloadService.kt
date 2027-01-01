package app.writiq.ui

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import app.writiq.engine.Writiq
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

/** Keeps a user-requested model transfer running while Writiq is off screen. */
internal class ModelDownloadService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val active = mutableSetOf<String>()
    private var latestStart = 0
    private val wakeLock by lazy {
        getSystemService(PowerManager::class.java).newWakeLock(
            PowerManager.PARTIAL_WAKE_LOCK, "$packageName:modelDownload",
        )
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        latestStart = startId
        val id = intent?.getStringExtra(MODEL_ID)
        if (id == null || id !in AiState.downloads) {
            if (active.isEmpty()) stopSelfResult(startId)
            return START_NOT_STICKY
        }
        if (id in active) return START_NOT_STICKY

        if (active.isEmpty()) {
            try {
                val foregroundType = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
                } else {
                    0
                }
                ServiceCompat.startForeground(this, NOTIFICATION_ID, notification(), foregroundType)
                wakeLock.acquire(6 * 60 * 60 * 1000L)
            } catch (_: RuntimeException) {
                AiState.downloadUnavailable(id, "Couldn't start the background download. Try again.")
                stopSelfResult(startId)
                return START_NOT_STICKY
            }
        }

        Writiq.init(this)
        active.add(id)
        scope.launch {
            try {
                AiState.runDownload(id, scope)
            } finally {
                active.remove(id)
                if (active.isEmpty()) {
                    if (wakeLock.isHeld) wakeLock.release()
                    stopSelfResult(latestStart)
                }
            }
        }
        return START_NOT_STICKY
    }

    override fun onTimeout(startId: Int, fgsType: Int) {
        active.forEach { id ->
            AiState.errors[id] = "Android paused the download. Tap Download to resume."
        }
        stopSelf()
    }

    override fun onDestroy() {
        active.forEach(AiState::cancel)
        scope.cancel()
        if (wakeLock.isHeld) wakeLock.release()
        super.onDestroy()
    }

    private fun notification(): Notification {
        getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(CHANNEL, "AI model downloads", NotificationManager.IMPORTANCE_LOW),
        )
        val settings = Intent(this, MainActivity::class.java)
            .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP)
            .putExtra(MainActivity.OPEN_SETTINGS, true)
        val open = PendingIntent.getActivity(this, 0, settings, PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(android.R.drawable.stat_sys_download)
            .setContentTitle("Downloading Writiq AI models")
            .setContentText("Open Writiq to check progress or cancel.")
            .setContentIntent(open)
            .setProgress(0, 0, true)
            .setOngoing(true)
            .build()
    }

    companion object {
        const val MODEL_ID = "modelId"
        private const val CHANNEL = "model_downloads"
        private const val NOTIFICATION_ID = 1301
    }
}
