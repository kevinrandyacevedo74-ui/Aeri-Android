package app.aerimusic.android;

import android.app.AlertDialog;
import android.content.*;
import android.net.*;
import android.os.*;
import java.util.ArrayDeque;
import java.util.concurrent.CompletableFuture;
import static android.net.NetworkCapabilities.*;

final class Connections extends ConnectivityManager.NetworkCallback {
    private final AeriActivity host;
    private final ConnectivityManager manager;
    private final SharedPreferences prefs;
    private final Handler main = new Handler(Looper.getMainLooper());
    private Network route;
    private int flags = -1;
    private long epoch;
    private boolean resumed, closed, asked, registered, localized;
    private AlertDialog dialog;
    private final ArrayDeque<Request> pending = new ArrayDeque<>();

    private static final class Request {
        final String title;
        final CompletableFuture<String> reply = new CompletableFuture<>();
        Request(String name) { title = name; }
    }

    Connections(AeriActivity host) {
        this.host = host;
        manager = host.getSystemService(ConnectivityManager.class);
        prefs = host.getSharedPreferences("connectivity", 0);
        try {
            manager.registerDefaultNetworkCallback(this, main);
            registered = true;
        } catch (RuntimeException ignored) { /* recheck on resume and every download */ }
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

    void resume(boolean active) {
        resumed = active;
        if (active) refresh();
    }

    boolean decided() { return asked; }
    void ready() { localized = true; refresh(); }

    void saver(boolean enabled) {
        asked = true;
        prefs.edit().putBoolean("saver", enabled).apply();
        refresh();
    }

    private void refresh() {
        if (closed) return;
        Network active = manager.getActiveNetwork();
        int next = flags(active == null ? null : manager.getNetworkCapabilities(active), !asked || prefs.getBoolean("saver", false));
        boolean changed = !java.util.Objects.equals(route, active) || ((flags ^ next) & (Route.CELL | Route.WIFI)) != 0;
        if (changed) {
            route = active;
            ++epoch;
        }
        if (changed || flags != next) {
            flags = next;
            AeriActivity.command("network", (epoch << 4) | flags);
            if (changed && dialog != null) {
                dialog.dismiss();
                dialog = null;
            }
        }
        advance();
    }

    // Called only by a Rust blocking worker. Requests share one dialog queue.
    String permit(String name) throws Exception {
        Request r = new Request(name);
        main.post(() -> {
            if (closed || host.isFinishing()) { r.reply.complete(""); return; }
            pending.add(r);
            refresh();
        });
        return r.reply.get();
    }

    private void advance() {
        if (closed || dialog != null || host.isFinishing()) return;
        if (!asked && route != null) {
            if (!localized || !resumed || host.isInPictureInPictureMode()) return;
            boolean saved = prefs.getBoolean("saver", false);
            int title = (flags & Route.WIFI) != 0 ? R.string.wifi_saver
                : (flags & Route.CELL) != 0 ? R.string.cell_saver : R.string.saver;
            dialog = new AlertDialog.Builder(host).setTitle(title).setMessage(R.string.saver_details)
                .setPositiveButton(R.string.enable, (d, i) -> saver(true))
                .setNegativeButton(R.string.normal_playback, (d, i) -> saver(false))
                .setOnCancelListener(d -> saver(saved)).create();
            showDialog();
            return;
        }
        if (!Route.requiresConsent(flags)) {
            if (route == null && !pending.isEmpty() && resumed)
                android.widget.Toast.makeText(host, R.string.offline, android.widget.Toast.LENGTH_SHORT).show();
            while (!pending.isEmpty()) pending.remove().reply.complete(route != null ? "0" : "");
            return;
        }
        if (!resumed || host.isInPictureInPictureMode()) return;
        if (!pending.isEmpty()) {
            Request r = pending.element();
            long approved = epoch;
            dialog = new AlertDialog.Builder(host).setTitle(R.string.mobile_download)
                .setMessage(host.getString(R.string.download_question, r.title))
                .setPositiveButton(R.string.download, (d,i) -> {
                    if (approved == epoch && pending.remove(r)) r.reply.complete(Long.toString(approved));
                })
                .setNegativeButton(android.R.string.cancel, (d,i) -> reject(r))
                .setOnCancelListener(d -> reject(r)).create();
        } else return;
        showDialog();
    }

    private void showDialog() {
        dialog.setOnDismissListener(d -> {
            if (dialog == d) { dialog = null; main.post(this::advance); }
        });
        dialog.show();
    }

    private void reject(Request r) {
        if (pending.remove(r)) r.reply.complete("");
    }

    void close() {
        closed = true;
        if (registered) manager.unregisterNetworkCallback(this);
        if (dialog != null) dialog.dismiss();
        while (!pending.isEmpty()) pending.remove().reply.complete("");
    }
}
