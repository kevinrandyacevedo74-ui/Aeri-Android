package app.aerimusic.android;

// Android reports overlapping, physical pixel insets. Never sum the keyboard,
// navigation bar and mandatory gesture strip or assume a particular button count.
final class SafeArea {
    static int[] measure(int[] bars, int[] cutout, int[] gestures, int[] mandatory,
                         int keyboard, float density, boolean pip) {
        int[] edges = new int[4];
        if (pip) return edges;
        int cameraGap = Math.round(6 * density);
        int sideGap = Math.round(8 * density);
        for (int i = 0; i < 4; i++) {
            int camera = cutout[i] > 0 ? cutout[i] + cameraGap : 0;
            int swipe = i == 0 || i == 2 ? Math.min(sideGap, gestures[i]) : 0;
            edges[i] = Math.max(Math.max(camera, bars[i]), Math.max(mandatory[i], swipe));
        }
        edges[3] = Math.max(edges[3], Math.max(keyboard, gestures[3]));
        return edges;
    }
}
