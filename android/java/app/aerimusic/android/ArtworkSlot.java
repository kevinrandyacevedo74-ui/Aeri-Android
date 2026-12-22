package app.aerimusic.android;

// Updated only by the activity and service on the main thread. A new title
// or duration for the same cover must not make that cover blink.
final class ArtworkSlot<T> {
    private String key = "";
    private T image;

    void select(String next) {
        if (next.equals(key)) return;
        key = next;
        image = null;
    }

    boolean accept(String id, T picture) {
        if (id.isEmpty() || !key.equals(id)) return false;
        image = picture;
        return true;
    }

    T get(String id) { return key.equals(id) ? image : null; }
}
