package app.aerimusic.android;

import android.content.*;
import android.net.*;
import android.os.*;
import static android.net.NetworkCapabilities.*;

final class Connections extends ConnectivityManager.NetworkCallback {
    private final ConnectivityManager manager;
    private final SharedPreferences prefs;
    private final Handler main = new Handler(Looper.getMainLooper());
    private Network route;
    private int flags = -1;
    private long epoch;
    private boolean registered, closed;

    Connections(AeriActivity host) {
        manager = host.getSystemService(ConnectivityManager.class);
        prefs = host.getSharedPreferences("connectivity", 0);
        try {
            manager.registerDefaultNetworkCallback(this, main);
            registered = true;
        } catch (RuntimeException ignored) { /* recheck on resume */ }
        refresh();
    }

    static int flags(NetworkCapabilities caps, boolean saver) {
        return Route.flags(caps != null && caps.hasTransport(TRANSPORT_WIFI),
            caps != null && caps.hasTransport(TRANSPORT_CELLULAR),
            caps == null || !caps.hasCapability(NET_CAPABILITY_NOT_METERED),
            caps != null && caps.hasTransport(TRANSPORT_VPN),
            caps != null && caps.hasCapability(NET_CAPABILITY_INTERNET) && caps.hasCapability(NET_CAPABILITY_VALIDATED), saver);
    }

    @Override public void onAvailable(Network network) { refresh(); }
    @Override public void onCapabilitiesChanged(Network n, NetworkCapabilities c) { refresh(); }
    @Override public void onLost(Network network) { refresh(); }

    void resume() { refresh(); }

    void saver(boolean enabled) {
        prefs.edit().putBoolean("saver", enabled).apply();
        refresh();
    }

    private void refresh() {
        if (closed) return;
        Network active = manager.getActiveNetwork();
        int next = flags(active == null ? null : manager.getNetworkCapabilities(active), prefs.getBoolean("saver", false));
        boolean changed = !java.util.Objects.equals(route, active) || ((flags ^ next) & (Route.CELL | Route.WIFI)) != 0;
        if (changed) {
            route = active;
            ++epoch;
        }
        if (changed || flags != next) {
            flags = next;
            AeriActivity.command("network", (epoch << 4) | flags);
        }
    }

    void close() {
        closed = true;
        if (registered) manager.unregisterNetworkCallback(this);
    }
}
