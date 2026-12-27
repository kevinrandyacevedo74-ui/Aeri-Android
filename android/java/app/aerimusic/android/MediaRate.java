package app.aerimusic.android;

final class MediaRate {
    // Empty rates mean arbitrary rates. Ignore voice-only formats.
    static String choose(String preferred, int[] rates) {
        boolean cd = false, media = false;
        if (rates != null) for (int rate : rates) {
            cd |= rate == 44100;
            media |= rate == 48000;
        }
        if (cd != media) return cd ? "44100" : "48000";
        return "44100".equals(preferred) ? "44100" : "48000";
    }
}
