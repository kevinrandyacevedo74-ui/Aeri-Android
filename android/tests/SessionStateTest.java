package app.aerimusic.android;

public class SessionStateTest {
    public static void main(String[] args) {
        SessionState s = new SessionState();
        if (s.update(false, 0, false)) throw new AssertionError("empty queue");
        s.track = "one";
        if (!s.update(true, 0, false)) throw new AssertionError("first start");
        s.track = "two";
        if (s.update(true, 4000, false)) throw new AssertionError("duplicate start");
        if (s.update(false, 7000, false)) throw new AssertionError("pause before start");
        s.connected();
        if (s.playing || s.position != 7000 || !"two".equals(s.track)) throw new AssertionError("stale startup");
        if (s.update(false, 23000, true) || s.position != 23000 || s.playing) throw new AssertionError("seek while paused");
        if (s.update(true, 23000, true) || !s.playing) throw new AssertionError("resume");
        if (s.update(true, -100, true) || s.position != 0) throw new AssertionError("negative time");
        s.reset();
        if (s.playing || s.position != 0 || !s.track.isEmpty()) throw new AssertionError("shutdown");
        if (!s.update(true, 0, false)) throw new AssertionError("restart");
        System.out.println("Session startup race, track change, paused seek, resume, stop and restart passed");
    }
}
