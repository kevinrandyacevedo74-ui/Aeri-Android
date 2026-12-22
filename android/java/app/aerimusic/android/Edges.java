package app.aerimusic.android;

import android.os.Build;
import android.view.*;
import java.util.Arrays;

@SuppressWarnings("deprecation")
final class Edges {
    static final int LAYOUT = View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN |
        View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE;
    private int[] last;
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
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false);
        else decor.setSystemUiVisibility(LAYOUT);
        decor.setOnApplyWindowInsetsListener((view, insets) -> {
            update(insets);
            return view.onApplyWindowInsets(insets);
        });
        refresh();
    }

    void refresh() {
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
        int keyboard = 0;
        if (Build.VERSION.SDK_INT >= 30) {
            bars = pixels(wi.getInsets(WindowInsets.Type.systemBars()));
            camera = pixels(wi.getInsets(WindowInsets.Type.displayCutout()));
            gestures = pixels(wi.getInsets(WindowInsets.Type.systemGestures()));
            mandatory = pixels(wi.getInsets(WindowInsets.Type.mandatorySystemGestures()));
            keyboard = wi.getInsets(WindowInsets.Type.ime()).bottom;
        } else {
            bars = new int[]{wi.getSystemWindowInsetLeft(), wi.getSystemWindowInsetTop(),
                wi.getSystemWindowInsetRight(), wi.getSystemWindowInsetBottom()};
            if (Build.VERSION.SDK_INT >= 29) {
                gestures = pixels(wi.getSystemGestureInsets());
                mandatory = pixels(wi.getMandatorySystemGestureInsets());
            }
        }
        DisplayCutout cutout = wi.getDisplayCutout();
        if (cutout != null) {
            camera[0] = Math.max(camera[0], cutout.getSafeInsetLeft());
            camera[1] = Math.max(camera[1], cutout.getSafeInsetTop());
            camera[2] = Math.max(camera[2], cutout.getSafeInsetRight());
            camera[3] = Math.max(camera[3], cutout.getSafeInsetBottom());
        }
        int[] area = SafeArea.measure(bars, camera, gestures, mandatory, keyboard,
            activity.getResources().getDisplayMetrics().density, activity.isInPictureInPictureMode());
        if (!Arrays.equals(last, area)) {
            last = area;
            AeriActivity.insets(area[0], area[1], area[2], area[3]);
        }
    }
}
