package app.aerimusic.android;

public class ArtworkSlotTest {
    public static void main(String[] args) {
        ArtworkSlot<String> art = new ArtworkSlot<>();
        art.select("a");
        if (!art.accept("a", "first")) throw new AssertionError("initial art");
        art.select("a");
        if (!"first".equals(art.get("a"))) throw new AssertionError("duration changed");
        art.select("b");
        if (art.get("b") != null || art.get("a") != null) throw new AssertionError("wrong art after skip");
        if (!art.accept("b", "second") || art.accept("a", "late")) throw new AssertionError("reordered responses");
        if (!"second".equals(art.get("b"))) throw new AssertionError("late overwrite");
        art.select("");
        if (art.accept("b", "late") || art.get("") != null) throw new AssertionError("stopped");
        System.out.println("Cover selection, repeated metadata, skips, late results and stop passed");
    }
}
