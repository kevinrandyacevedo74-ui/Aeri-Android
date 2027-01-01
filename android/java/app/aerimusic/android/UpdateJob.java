package app.aerimusic.android;

import android.app.*;
import android.app.job.*;
import android.content.*;
import android.net.*;
import android.os.*;
import java.util.concurrent.TimeUnit;

public final class UpdateJob extends JobService {
    private static final int ID = 908;
    private static final String CHANNEL = "updates";
    private static final long INTERVAL = TimeUnit.HOURS.toMillis(6);
    private volatile Updates running;

    static void schedule(Activity a) {
        JobScheduler jobs = a.getSystemService(JobScheduler.class);
        JobInfo old = jobs.getPendingJob(ID);
        if (old != null && old.getIntervalMillis() == INTERVAL) return;
        NetworkRequest wifi = new NetworkRequest.Builder().addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
            .addCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET).build();
        jobs.schedule(new JobInfo.Builder(ID, new ComponentName(a, UpdateJob.class))
            .setRequiredNetwork(wifi).setPersisted(true).setPeriodic(INTERVAL)
            .setBackoffCriteria(TimeUnit.HOURS.toMillis(1), JobInfo.BACKOFF_POLICY_EXPONENTIAL).build());
    }

    @Override public boolean onStartJob(JobParameters params) {
        AppLanguage.restore(this);
        Updates run = new Updates(this);
        running = run;
        Handler main = new Handler(getMainLooper());
        new Thread(() -> {
            boolean retry = false;
            try {
                long code = Updates.installed(this).getLongVersionCode();
                Release r = run.scheduledAfter(code);
                if (r != null && r.code > code && running == run) {
                    run.download(this, r);
                    run.check();
                    boolean sent = false;
                    if (running == run) {
                        try { sent = run.automatic(this, r); }
                        catch (Exception requiresUser) { run.check(); }
                    }
                    if (!sent && running == run) notifyRelease(this, r.tag, r.code);
                }
            } catch (Exception offline) { retry = true; }
            boolean reschedule = retry;
            main.post(() -> {
                if (running == run) { running = null; jobFinished(params, reschedule); }
            });
        }, "aeri-wifi-update").start();
        return true;
    }

    @Override public boolean onStopJob(JobParameters params) {
        if (running != null) running.cancel();
        running = null;
        return true;
    }

    static void notifyRelease(Context ctx, String tag, long code) throws Exception {
        if (code <= Updates.installed(ctx).getLongVersionCode()) return;
        // Keep a private reminder for the next launch if notifications are disabled.
        try (java.io.DataOutputStream marker = new java.io.DataOutputStream(ctx.openFileOutput("release-ready", MODE_PRIVATE))) {
            marker.writeUTF(tag);
            marker.writeLong(code);
        }
        NotificationManager nm = ctx.getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel(CHANNEL, ctx.getString(R.string.updates), NotificationManager.IMPORTANCE_DEFAULT));
        if (!nm.areNotificationsEnabled()) return;
        PendingIntent open = PendingIntent.getActivity(ctx, ID, new Intent(ctx, UpdateActivity.class),
            PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        nm.notify(ID, new Notification.Builder(ctx, CHANNEL)
            .setSmallIcon(android.R.drawable.stat_sys_download_done)
            .setContentTitle(ctx.getString(R.string.update_title, tag))
            .setContentText(ctx.getString(R.string.update_message))
            .setContentIntent(open).setAutoCancel(true).build());
    }

    static void reminder(Activity a) {
        if (!a.getFileStreamPath("release-ready").exists()) {
            if (Build.VERSION.SDK_INT >= 33 && a.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS)
                    != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                SharedPreferences prefs = a.getSharedPreferences("connectivity", MODE_PRIVATE);
                if (!prefs.getBoolean("notification_requested", false)) {
                    ConnectivityManager cm = a.getSystemService(ConnectivityManager.class);
                    Network active = cm.getActiveNetwork();
                    if (active != null && Route.updateAllowed(Connections.flags(cm.getNetworkCapabilities(active), false))) {
                        prefs.edit().putBoolean("notification_requested", true).apply();
                        a.requestPermissions(new String[]{android.Manifest.permission.POST_NOTIFICATIONS}, 171);
                    }
                }
            }
            return;
        }
        if (!Updates.online(a)) return;
        try (java.io.DataInputStream in = new java.io.DataInputStream(a.openFileInput("release-ready"))) {
            String tag = in.readUTF();
            long next = in.readLong();
            a.deleteFile("release-ready");
            if (next <= Updates.installed(a).getLongVersionCode()) return;
            new AlertDialog.Builder(a).setTitle(a.getString(R.string.update_title, tag))
                .setMessage(R.string.update_message)
                .setPositiveButton(R.string.review, (d,i) -> a.startActivity(new Intent(a, UpdateActivity.class)))
                .setNegativeButton(android.R.string.cancel, null).show();
        } catch (Exception ignored) { /* try again after the next check */ }
    }
}
