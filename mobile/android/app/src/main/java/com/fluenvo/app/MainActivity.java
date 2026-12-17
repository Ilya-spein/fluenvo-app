package com.fluenvo.app;

import android.content.Intent;
import android.os.Bundle;
import androidx.activity.EdgeToEdge;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {

    private CallVolume callVolume;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        // Android reopens a killed app with the intent that first started it. If that was a fluenvo://
        // link, Capacitor would hand it to the page again: an old invitation, sign-in code or payment.
        // A new link still arrives, through onNewIntent.
        boolean fromHistory = (getIntent().getFlags() & Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) != 0;
        if (savedInstanceState != null || fromHistory) {
            setIntent(new Intent(Intent.ACTION_MAIN));
        }
        registerPlugin(AppBars.class);
        super.onCreate(savedInstanceState);
        EdgeToEdge.enable(this);
        callVolume = new CallVolume(this);
    }

    @Override
    public void onResume() {
        super.onResume();
        callVolume.start();
    }

    @Override
    public void onPause() {
        callVolume.stop();
        super.onPause();
    }
}
