package app.aerimusic.android;

// Only touched on the main looper. Service creation is asynchronous, so a
// delayed start must apply the newest position/track, even if now paused.
final class SessionState {
    String track = "";
    long position;
    boolean playing;
    private boolean starting;

    boolean update(boolean play, long ms, boolean connected) {
        playing = play;
        position = Math.max(0L, ms);
        if (connected || starting || !play) return false;
        starting = true;
        return true;
    }

    void connected() { starting = false; }

    void reset() {
        starting = playing = false;
        position = 0;
        track = "";
    }
}
