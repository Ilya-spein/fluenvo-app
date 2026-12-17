package com.fluenvo.app;

import android.content.res.Configuration;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.ColorFilter;
import android.graphics.Paint;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.graphics.drawable.Drawable;
import android.view.View;
import android.view.Window;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsControllerCompat;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;

/**
 * Colours of the status bar and the navigation bar, set by the page when its theme changes.
 *
 * Both bars are transparent: the window background shows through, above and below the page. Capacitor's
 * own SystemBars only changes the icons and resets that background to the one fixed in the app theme.
 */
@CapacitorPlugin
public class AppBars extends Plugin {

    private Background background;
    private boolean dark;

    @PluginMethod
    public void set(PluginCall call) {
        int top;
        int bottom;
        try {
            top = Color.parseColor(call.getString("top", ""));
            bottom = Color.parseColor(call.getString("bottom", ""));
        } catch (IllegalArgumentException | StringIndexOutOfBoundsException e) {
            call.reject("top and bottom must be #rrggbb");
            return;
        }
        boolean isDark = Boolean.TRUE.equals(call.getBoolean("dark", true));
        getActivity().runOnUiThread(() -> {
            background = new Background(getActivity().getWindow().getDecorView(), top, bottom);
            dark = isDark;
            apply();
            call.resolve();
        });
    }

    /** SystemBars restores its own colours after a rotation, in a task posted just before this one. */
    @Override
    protected void handleOnConfigurationChanged(Configuration newConfig) {
        super.handleOnConfigurationChanged(newConfig);
        getActivity().getWindow().getDecorView().post(this::apply);
    }

    private void apply() {
        if (background == null) return;
        Window window = getActivity().getWindow();
        View decor = window.getDecorView();
        WindowInsetsControllerCompat icons = WindowCompat.getInsetsController(window, decor);
        icons.setAppearanceLightStatusBars(!dark);
        icons.setAppearanceLightNavigationBars(!dark);
        decor.setBackground(background);
    }

    /** The colour of the status bar everywhere, the other one only under the page: SystemBars pads it by that much. */
    private static class Background extends Drawable {

        private final View decor;
        private final Paint top = new Paint();
        private final Paint bottom = new Paint();

        Background(View decor, int topColor, int bottomColor) {
            this.decor = decor;
            top.setColor(topColor);
            bottom.setColor(bottomColor);
        }

        @Override
        public void draw(Canvas canvas) {
            Rect b = getBounds();
            canvas.drawRect(b, top);
            canvas.drawRect(b.left, b.bottom - decor.getPaddingBottom(), b.right, b.bottom, bottom);
        }

        @Override
        public void setAlpha(int alpha) {}

        @Override
        public void setColorFilter(ColorFilter filter) {}

        @Override
        public int getOpacity() {
            return PixelFormat.OPAQUE;
        }
    }
}
