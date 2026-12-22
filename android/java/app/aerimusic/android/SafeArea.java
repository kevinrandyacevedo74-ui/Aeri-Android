package app.aerimusic.android;

// Insets are physical pixels, in left/top/right/bottom order. A gesture
// recognition region is not an opaque bar and can be much taller than the
// visible handle. Keep drags above it without moving the entire screen.
final class SafeArea {
    static int[] measure(int[] bars, int[] cutout, int[] gestures, int[] mandatory,
                         int tappableBottom, int keyboard, float density, boolean pip) {
        if (pip) return new int[4];
        int[] edges = new int[4];
        for (int i = 0; i < 4; i++) edges[i] = Math.max(bars[i], cutout[i]);

        // Preserve side-mounted buttons and landscape camera cutouts. Leave
        // a small buffer against Back where the OS reports a lateral gesture.
        for (int i = 0; i <= 2; i += 2) {
            int back = Math.min(Math.round(4 * density), gestures[i]);
            edges[i] = Math.max(edges[i], Math.max(back, mandatory[i]));
        }

        // A positive tappable inset covers buttons or a taskbar. On API 28
        // the type is unknown (-1), so respect the complete system window.
        // Some devices report a 48 dp navigation bar even with a gesture
        // handle. The side Back regions disambiguate those from tall bars.
        boolean back = gestures[0] > bars[0] || gestures[2] > bars[2];
        boolean handle = tappableBottom == 0 && bars[3] > 0
            && (back || (mandatory[3] > 0 && bars[3] <= Math.round(32 * density)));
        int navigation = handle ? Math.min(bars[3], Math.round(16 * density))
                                : Math.max(bars[3], tappableBottom);
        edges[3] = Math.max(Math.max(navigation, cutout[3]), keyboard);
        return edges;
    }
}
