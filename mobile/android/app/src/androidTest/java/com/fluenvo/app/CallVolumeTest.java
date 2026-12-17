package com.fluenvo.app;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import androidx.test.ext.junit.rules.ActivityScenarioRule;
import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.filters.SdkSuppress;
import java.util.function.BooleanSupplier;
import org.junit.After;
import org.junit.Before;
import org.junit.Rule;
import org.junit.Test;
import org.junit.runner.RunWith;

/**
 * Call mode is set here by hand, the way WebView does it on a phone with a hardware echo canceller: the
 * emulator has none, so a real conversation never enters call mode there.
 *
 *   ./gradlew connectedDebugAndroidTest   (removes the app and its data from the device afterwards)
 */
@RunWith(AndroidJUnit4.class)
@SdkSuppress(minSdkVersion = 31)
public class CallVolumeTest {

    private static final int STREAM = AudioManager.STREAM_VOICE_CALL;

    @Rule
    public ActivityScenarioRule<MainActivity> app = new ActivityScenarioRule<>(MainActivity.class);

    private AudioManager audio;
    private int original;
    private int low;
    private int floor;

    @Before
    public void quietCallVolume() {
        app.getScenario().onActivity((a) -> audio = a.getSystemService(AudioManager.class));
        original = audio.getStreamVolume(STREAM);
        low = Math.max(1, audio.getStreamMinVolume(STREAM));
        floor = Math.round(audio.getStreamMaxVolume(STREAM) * 0.7f);
        assertTrue(low < floor);
        audio.setStreamVolume(STREAM, low, 0);
        waitFor("quiet start", () -> volume() == low);
    }

    @After
    public void cleanUp() {
        endCall();
        audio.setStreamVolume(STREAM, original, 0);
    }

    @Test
    public void raisedForTheCallAndPutBack() {
        startCall();
        waitFor("raised", () -> volume() == floor);
        assertEquals(STREAM, volumeKeys());
        endCall();
        waitFor("put back", () -> volume() == low);
        waitFor("keys put back", () -> volumeKeys() == AudioManager.USE_DEFAULT_STREAM_TYPE);
    }

    @Test
    public void volumeChangedByThePersonStays() {
        startCall();
        waitFor("raised", () -> volume() == floor);
        audio.setStreamVolume(STREAM, low + 1, 0);
        waitFor("changed", () -> volume() == low + 1);
        endCall();
        settle();
        assertEquals(low + 1, volume());
        startCall();
        settle();
        assertEquals(low + 1, volume());
    }

    @Test
    public void loudVolumeIsLeftAlone() {
        int max = audio.getStreamMaxVolume(STREAM);
        audio.setStreamVolume(STREAM, max, 0);
        waitFor("loud", () -> volume() == max);
        startCall();
        settle();
        assertEquals(max, volume());
        endCall();
        settle();
        assertEquals(max, volume());
    }

    private void startCall() {
        audio.setMode(AudioManager.MODE_IN_COMMUNICATION);
        AudioDeviceInfo speaker = audio.getAvailableCommunicationDevices().stream()
            .filter((d) -> d.getType() == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER)
            .findFirst()
            .orElseThrow();
        assertTrue(audio.setCommunicationDevice(speaker));
    }

    private void endCall() {
        audio.clearCommunicationDevice();
        audio.setMode(AudioManager.MODE_NORMAL);
    }

    private int volume() {
        return audio.getStreamVolume(STREAM);
    }

    private int volumeKeys() {
        int[] stream = new int[1];
        app.getScenario().onActivity((a) -> stream[0] = a.getVolumeControlStream());
        return stream[0];
    }

    private static void settle() {
        try {
            Thread.sleep(1000);
        } catch (InterruptedException e) {
            throw new AssertionError(e);
        }
    }

    private static void waitFor(String what, BooleanSupplier done) {
        for (int i = 0; i < 50; i++) {
            if (done.getAsBoolean()) return;
            try {
                Thread.sleep(100);
            } catch (InterruptedException e) {
                throw new AssertionError(e);
            }
        }
        throw new AssertionError("timed out: " + what);
    }
}
