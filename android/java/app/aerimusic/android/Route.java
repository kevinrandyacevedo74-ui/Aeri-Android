package app.aerimusic.android;

// Transport and Internet validation are independent. Treat an opaque VPN
// conservatively when its underlying route is metered.
final class Route {
    static final int CELL = 1, SAVER = 2, VALID = 4, WIFI = 8;

    static int flags(boolean wifi, boolean cell, boolean metered, boolean vpn, boolean valid, boolean saver) {
        boolean mobile = cell || (!wifi && vpn && metered);
        return (mobile ? CELL : wifi ? WIFI : 0) | (valid ? VALID : 0) | (saver ? SAVER : 0);
    }

    static boolean updateAllowed(int flags) {
        return (flags & (WIFI | CELL | VALID)) == (WIFI | VALID);
    }

    static boolean continueUpdate(boolean cancelled, boolean sameNetwork, int currentFlags) {
        return !cancelled && sameNetwork && updateAllowed(currentFlags);
    }

    // Some EMUI builds don't validate Wi-Fi via the platform probe. Only a
    // foreground request may try the real GitHub HTTPS endpoint in that case.
    static boolean manualWifi(int flags, boolean internet, boolean captive, boolean vpn) {
        return (flags & (WIFI | CELL)) == WIFI && internet && !captive && !vpn;
    }

    static boolean requiresConsent(int flags) { return (flags & CELL) != 0; }
}
