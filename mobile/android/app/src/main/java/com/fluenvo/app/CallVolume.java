package com.fluenvo.app;

import android.app.Activity;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.os.Build;
import androidx.annotation.RequiresApi;

/**
 * Keeps the voice conversation audible on the speaker.
 *
 * While the microphone is open with echo cancellation, WebView puts the phone into call mode on devices
 * that have a hardware echo canceller, and the reply plays at the call volume instead of the media volume.
 * People set that one low for calls at the ear, so a conversation through the speaker starts nearly silent.
 * Leaving call mode is not an option: the phone would stop cancelling the echo of the reply.
 *
 * So, in call mode, on the built-in speaker, with the app on screen: a low call volume is raised, and put
 * back afterwards. Headphones are never touched, and neither is a volume the person changed themselves.
 * Android tells apps about these changes from version 12; on 8-11 nothing happens.
 */
class CallVolume {

    /** Part of the maximum call volume. Loud enough for a hand-held phone, not the limit of its speaker. */
    private static final float FLOOR = 0.7f;
    private static final int STREAM = AudioManager.STREAM_VOICE_CALL;
    private static final int NONE = -1;

    private final Activity activity;
    private final AudioManager audio;
    private Object modeListener;
    private Object deviceListener;

    private int before = NONE;
    private int raised = NONE;
    private boolean personChoseVolume = false;

    CallVolume(Activity activity) {
        this.activity = activity;
        audio = activity.getSystemService(AudioManager.class);
    }

    /** From onResume. */
    void start() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || modeListener != null) return;
        listen();
        update();
    }

    /** From onPause: in the background the volume is not ours to hold. */
    void stop() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || modeListener == null) return;
        unlisten();
        restore();
        activity.setVolumeControlStream(AudioManager.USE_DEFAULT_STREAM_TYPE);
    }

    @RequiresApi(Build.VERSION_CODES.S)
    private void listen() {
        AudioManager.OnModeChangedListener mode = (m) -> update();
        AudioManager.OnCommunicationDeviceChangedListener device = (d) -> update();
        audio.addOnModeChangedListener(activity.getMainExecutor(), mode);
        audio.addOnCommunicationDeviceChangedListener(activity.getMainExecutor(), device);
        modeListener = mode;
        deviceListener = device;
    }

    @RequiresApi(Build.VERSION_CODES.S)
    private void unlisten() {
        audio.removeOnModeChangedListener((AudioManager.OnModeChangedListener) modeListener);
        audio.removeOnCommunicationDeviceChangedListener((AudioManager.OnCommunicationDeviceChangedListener) deviceListener);
        modeListener = null;
        deviceListener = null;
    }

    @RequiresApi(Build.VERSION_CODES.S)
    private void update() {
        if (modeListener == null) return; // a callback that was already queued when we stopped
        boolean call = audio.getMode() == AudioManager.MODE_IN_COMMUNICATION;
        // The volume keys change what is heard.
        activity.setVolumeControlStream(call ? STREAM : AudioManager.USE_DEFAULT_STREAM_TYPE);
        AudioDeviceInfo device = call ? audio.getCommunicationDevice() : null;
        if (device != null && device.getType() == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER) raise();
        else restore();
    }

    private void raise() {
        if (raised != NONE || personChoseVolume) return;
        int now = audio.getStreamVolume(STREAM);
        int floor = Math.round(audio.getStreamMaxVolume(STREAM) * FLOOR);
        if (now >= floor) return;
        if (!set(floor)) return;
        before = now;
        raised = audio.getStreamVolume(STREAM);
    }

    private void restore() {
        if (raised == NONE) return;
        if (audio.getStreamVolume(STREAM) == raised) set(before);
        else personChoseVolume = true;
        before = NONE;
        raised = NONE;
    }

    private boolean set(int volume) {
        try {
            audio.setStreamVolume(STREAM, volume, 0);
            return true;
        } catch (SecurityException e) {
            return false; // a Do Not Disturb policy forbids it
        }
    }
}
