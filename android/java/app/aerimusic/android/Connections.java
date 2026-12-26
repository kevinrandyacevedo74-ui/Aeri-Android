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

    // Android 9+ delivers capabilities immediately after onAvailable. A
    // synchronous manager query inside a callback may still see the old Wi-Fi.
    @Override public void onAvailable(Network network) {
        if (!network.equals(route)) publish(network, null);
    }

    @Override public void onCapabilitiesChanged(Network n, NetworkCapabilities c) {
        if (n.equals(route)) publish(n, c);
    }

    @Override public void onLost(Network network) {
        if (network.equals(route)) publish(null, null);
    }

    long snapshot() { return (epoch << 4) | flags; }

    void resume() { refresh(); }

    void saver(boolean enabled) {
        prefs.edit().putBoolean("saver", enabled).apply();
        if (!registered) refresh();
        else publish(route, enabled ? flags | Route.SAVER : flags & ~Route.SAVER);
    }

    private void refresh() {
        if (closed) return;
        try {
            Network active = manager.getActiveNetwork();
            publish(active, active == null ? null : manager.getNetworkCapabilities(active));
        } catch (RuntimeException unavailable) {
            publish(null, null);
        }
    }

    private void publish(Network active, NetworkCapabilities caps) {
        publish(active, flags(caps, prefs.getBoolean("saver", false)));
    }

    private void publish(Network active, int next) {
        if (closed) return;
        int transports = Route.CELL | Route.WIFI;
        boolean changed = !java.util.Objects.equals(route, active)
            || ((flags & transports) != 0 && ((flags ^ next) & transports) != 0);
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
        if (registered) {
            try { manager.unregisterNetworkCallback(this); }
            catch (RuntimeException ignored) { /* service already disconnected */ }
        }
    }
}
