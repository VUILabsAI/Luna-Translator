package ai.vuilabs.luna.community.audio

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioDeviceCallback
import android.media.AudioDeviceInfo
import android.media.AudioManager

/**
 * Outputs only the wearer hears, as far as Android can tell: Bluetooth speakers have the type of
 * Bluetooth headphones. TYPE_BLUETOOTH_SCO is for calls, media is not played there.
 */
internal fun isHeadphones(type: Int): Boolean = when (type) {
    AudioDeviceInfo.TYPE_WIRED_HEADSET,
    AudioDeviceInfo.TYPE_WIRED_HEADPHONES,
    AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
    AudioDeviceInfo.TYPE_BLE_HEADSET,
    AudioDeviceInfo.TYPE_USB_HEADSET,
    AudioDeviceInfo.TYPE_USB_DEVICE,
    AudioDeviceInfo.TYPE_HEARING_AID,
    -> true
    else -> false
}

/** Calls [onLost] before playback moves from headphones to the speaker. Both calls come on the main thread. */
internal class HeadphoneMonitor(
    private val context: Context,
    private val onLost: () -> Unit,
    private val onConnected: () -> Unit,
) {
    private val audioManager = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager?
    private var registered = false

    private val becomingNoisy = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) = onLost()
    }

    private val devices = object : AudioDeviceCallback() {
        override fun onAudioDevicesAdded(addedDevices: Array<out AudioDeviceInfo>) {
            // A USB microphone is a TYPE_USB_DEVICE too.
            if (addedDevices.any { it.isSink && isHeadphones(it.type) }) onConnected()
        }
    }

    @Synchronized
    fun start() {
        if (registered) return
        registered = true
        context.registerReceiver(becomingNoisy, IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
        audioManager?.registerAudioDeviceCallback(devices, null)
    }

    @Synchronized
    fun stop() {
        if (!registered) return
        registered = false
        context.unregisterReceiver(becomingNoisy)
        audioManager?.unregisterAudioDeviceCallback(devices)
    }
}
