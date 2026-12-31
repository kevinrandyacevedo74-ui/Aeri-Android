package app.aerimusic.android;

import android.os.Build;
import android.view.*;
import java.util.Arrays;

@SuppressWarnings("deprecation")
final class Edges {
    static final int LAYOUT = View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN |
        View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE;
    private int[] last;
    private boolean imeVisible;
    private int keyboardEpoch;
    private final AeriActivity activity;

    Edges(AeriActivity activity) {
        this.activity = activity;
        Window window = activity.getWindow();
        View decor = window.getDecorView();
        WindowManager.LayoutParams params = window.getAttributes();
        params.layoutInDisplayCutoutMode = Build.VERSION.SDK_INT >= 30
            ? WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            : WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        window.setAttributes(params);
        // Android 15 enforces edge-to-edge. Match it on older versions so
        // Aeri paints the same background behind the clock and gesture handle.
        window.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        window.setStatusBarColor(android.graphics.Color.TRANSPARENT);
        if (Build.VERSION.SDK_INT >= 29) {
            window.setNavigationBarColor(android.graphics.Color.TRANSPARENT);
            window.setStatusBarContrastEnforced(false);
        }
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false);
            // Insets already reserve the IME below the content. Don't also
            // resize or pan the SurfaceView containing the entire application.
            window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING);
        } else decor.setSystemUiVisibility(LAYOUT);
        decor.setOnApplyWindowInsetsListener((view, insets) -> {
            update(insets);
            return view.onApplyWindowInsets(insets);
        });
        refresh();
    }

    private boolean light;

    int lightFlags() {
        if (!light) return 0;
        return View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR |
            (Build.VERSION.SDK_INT >= 29 ? View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR : 0);
    }

    void light(boolean value) {
        light = value;
        Window window = activity.getWindow();
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController bars = window.getInsetsController();
            int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS |
                WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
            if (bars != null) bars.setSystemBarsAppearance(light ? mask : 0, mask);
        } else {
            View decor = window.getDecorView();
            int mask = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            decor.setSystemUiVisibility((decor.getSystemUiVisibility() & ~mask) | lightFlags());
        }
    }

    void refresh() {
        light(light);
        View decor = activity.getWindow().getDecorView();
        WindowInsets current = decor.getRootWindowInsets();
        if (current != null) update(current);
        decor.requestApplyInsets();
    }

    private static int[] pixels(android.graphics.Insets i) {
        return new int[]{i.left, i.top, i.right, i.bottom};
    }

    private void update(WindowInsets wi) {
        int[] bars, camera = new int[4], gestures = new int[4], mandatory = new int[4];
        int keyboard = 0, tappableBottom = -1;
        if (Build.VERSION.SDK_INT >= 30) {
            bars = pixels(wi.getInsets(WindowInsets.Type.systemBars()));
            camera = pixels(wi.getInsets(WindowInsets.Type.displayCutout()));
            gestures = pixels(wi.getInsets(WindowInsets.Type.systemGestures()));
            mandatory = pixels(wi.getInsets(WindowInsets.Type.mandatorySystemGestures()));
            tappableBottom = wi.getInsets(WindowInsets.Type.tappableElement()).bottom;
            keyboard = wi.getInsets(WindowInsets.Type.ime()).bottom;
        } else {
            bars = new int[]{wi.getSystemWindowInsetLeft(), wi.getSystemWindowInsetTop(),
                wi.getSystemWindowInsetRight(), wi.getSystemWindowInsetBottom()};
            if (Build.VERSION.SDK_INT >= 29) {
                gestures = pixels(wi.getSystemGestureInsets());
                mandatory = pixels(wi.getMandatorySystemGestureInsets());
                tappableBottom = wi.getTappableElementInsets().bottom;
                // API 29 includes the IME in the system window. Never cap it
                // as if it were a handle, even when its buttons are hidden.
                if (bars[3] > wi.getStableInsetBottom()) keyboard = bars[3];
            }
        }
        boolean visible = Build.VERSION.SDK_INT >= 30 ? wi.isVisible(WindowInsets.Type.ime())
            : bars[3] > wi.getStableInsetBottom() + 80 * activity.getResources().getDisplayMetrics().density;
        if (visible != imeVisible) {
            imeVisible = visible;
            int epoch = ++keyboardEpoch;
            // Changing input clients and rotating can briefly report an empty inset.
            if (!visible) activity.getWindow().getDecorView().postDelayed(() -> {
                if (epoch == keyboardEpoch && !imeVisible && activity.hasWindowFocus()
                        && !activity.isDestroyed() && !activity.isInPictureInPictureMode())
                    AeriActivity.command("keyboard-closed", 0);
            }, 220);
        }
        DisplayCutout cutout = wi.getDisplayCutout();
        if (cutout != null) {
            camera[0] = Math.max(camera[0], cutout.getSafeInsetLeft());
            camera[1] = Math.max(camera[1], cutout.getSafeInsetTop());
            camera[2] = Math.max(camera[2], cutout.getSafeInsetRight());
            camera[3] = Math.max(camera[3], cutout.getSafeInsetBottom());
        }
        int[] area = SafeArea.measure(bars, camera, gestures, mandatory, tappableBottom, keyboard,
            activity.getResources().getDisplayMetrics().density, activity.isInPictureInPictureMode());
        if (!Arrays.equals(last, area)) {
            last = area;
            AeriActivity.insets(area[0], area[1], area[2], area[3]);
        }
    }
}
