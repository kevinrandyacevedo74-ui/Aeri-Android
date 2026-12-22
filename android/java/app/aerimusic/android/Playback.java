package app.aerimusic.android;

import android.app.*;
import android.content.*;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.media.*;
import java.lang.ref.WeakReference;
import android.media.session.*;
import android.os.*;
import org.json.*;

public final class Playback extends Service {
    private static final String CHANNEL = "playback";
    private static boolean removed;
    private MediaSession session;
    private AudioManager audio;
    private AudioFocusRequest focus;
    private boolean playing, resume, foreground, started;
    private PowerManager.WakeLock cpu;
    private static final SessionState latest = new SessionState();
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Runnable demote = () -> {
        if (!playing && foreground) {
            stopForeground(STOP_FOREGROUND_DETACH);
            foreground = false;
        }
    };
    private final BroadcastReceiver noisy = new BroadcastReceiver() {
        @Override public void onReceive(Context context, Intent intent) {
            if (playing && AudioManager.ACTION_AUDIO_BECOMING_NOISY.equals(intent.getAction()))
                AeriActivity.command("pause", 0);
        }
    };
    // Accessed only on Android's main thread. Art can arrive before the service,
    // after a pause, or after the next track has already replaced it.
    private static WeakReference<Playback> active = new WeakReference<>(null);
    private static final ArtworkSlot<Bitmap> cover = new ArtworkSlot<>();
    private String title = "", artist = "", album = "", key = "", metadata = "";
    private long duration;
    private PendingIntent open;

    static Bitmap decodeCover(byte[] bytes) {
        BitmapFactory.Options opts = new BitmapFactory.Options();
        opts.inJustDecodeBounds = true;
        BitmapFactory.decodeByteArray(bytes, 0, bytes.length, opts);
        if (opts.outWidth <= 0 || opts.outHeight <= 0) return null;
        opts.inJustDecodeBounds = false;
        opts.inSampleSize = 1;
        final int side = 256;
        while (Math.max(opts.outWidth, opts.outHeight) / opts.inSampleSize > side * 2)
            opts.inSampleSize *= 2;
        Bitmap source = BitmapFactory.decodeByteArray(bytes, 0, bytes.length, opts);
        if (source == null) return null;
        int size = Math.min(source.getHeight(), source.getWidth());
        Bitmap square = Bitmap.createBitmap(source, (source.getWidth()-size)/2,
            (source.getHeight()-size)/2, size, size);
        return size <= side ? square : Bitmap.createScaledBitmap(square, side, side, true);
    }

    static void stop(Context context) {
        latest.reset();
        cover.select("");
        context.stopService(new Intent(context, Playback.class));
    }

    static void publish(Context context, boolean playing, long position) {
        if (removed) return;
        Playback service = active.get();
        if (latest.update(playing, position, service != null)) {
            try {
                context.startForegroundService(new Intent(context, Playback.class));
            } catch (RuntimeException error) {
                latest.connected(); // Allow another start attempt.
                throw error;
            }
        } else if (service != null) {
            // A seek, track change or pause needs no new service start.
            service.syncSession();
        }
    }

    static void picture(String id, Bitmap bitmap) {
        if (!cover.accept(id, bitmap)) return;
        Playback service = active.get();
        if (service != null && id.equals(service.key)) {
            service.updateMetadata();
            service.refreshNotification();
        }
    }

    static void trackChanged(String track) {
        try {
            String id = new JSONArray(track).optString(4);
            latest.track = track;
            cover.select(id);
            Playback service = active.get();
            if (service != null && service.readTrack(track)) service.refreshNotification();
        } catch (JSONException ignored) {}
    }

    private boolean readTrack(String data) {
        if (data == null || data.isEmpty() || data.equals(metadata)) return false;
        try {
            JSONArray fields = new JSONArray(data);
            metadata = data;
            title = fields.optString(0);
            artist = fields.optString(1);
            album = fields.optString(2);
            duration = fields.optLong(3);
            key = fields.optString(4);
            updateMetadata();
            return true;
        } catch (JSONException invalid) { return false; }
    }

    private Bitmap currentCover() { return cover.get(key); }

    private void updateMetadata() {
        MediaMetadata.Builder meta = new MediaMetadata.Builder()
            .putString(MediaMetadata.METADATA_KEY_TITLE, title)
            .putString(MediaMetadata.METADATA_KEY_ARTIST, artist)
            .putString(MediaMetadata.METADATA_KEY_DISPLAY_TITLE, title)
            .putString(MediaMetadata.METADATA_KEY_DISPLAY_SUBTITLE, artist)
            .putString(MediaMetadata.METADATA_KEY_ALBUM, album)
            .putString(MediaMetadata.METADATA_KEY_MEDIA_ID, key.substring(0, (key + "|").indexOf('|')))
            .putLong(MediaMetadata.METADATA_KEY_DURATION, duration);
        Bitmap picture = currentCover();
        if (picture != null) {
            meta.putBitmap(MediaMetadata.METADATA_KEY_ALBUM_ART, picture)
                .putBitmap(MediaMetadata.METADATA_KEY_ART, picture)
                .putBitmap(MediaMetadata.METADATA_KEY_DISPLAY_ICON, picture);
        }
        session.setMetadata(meta.build());
    }

    @Override public void onCreate() {
        super.onCreate();
        IntentFilter filter = new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY);
        if (Build.VERSION.SDK_INT >= 33) registerReceiver(noisy, filter, Context.RECEIVER_NOT_EXPORTED);
        else registerReceiver(noisy, filter);
        cpu = getSystemService(PowerManager.class).newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "Aeri:Playback");
        cpu.setReferenceCounted(false);
        session = new MediaSession(this, "Aeri");
        session.setCallback(new MediaSession.Callback() {
            @Override public void onPlay() { AeriActivity.command("play", 0); }
            @Override public void onPause() { AeriActivity.command("pause", 0); }
            @Override public void onSkipToNext() { AeriActivity.command("next", 0); }
            @Override public void onSkipToPrevious() { AeriActivity.command("prev", 0); }
            @Override public void onSeekTo(long ms) { AeriActivity.command("seek", ms); }
            @Override public void onFastForward() { AeriActivity.command("forward", 0); }
            @Override public void onRewind() { AeriActivity.command("rewind", 0); }
            @Override public void onCustomAction(String action, Bundle extras) {
                if ("forward".equals(action)) onFastForward();
                else if ("rewind".equals(action)) onRewind();
            }
        });
        active = new WeakReference<>(this);
        open = PendingIntent.getActivity(this, 0, new Intent(this, AeriActivity.class), PendingIntent.FLAG_IMMUTABLE);
        session.setSessionActivity(open);
        session.setActive(true);
        audio = getSystemService(AudioManager.class);
        focus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
            .setOnAudioFocusChangeListener(change -> {
                if (change == AudioManager.AUDIOFOCUS_GAIN && resume) {
                    resume = false;
                    AeriActivity.command("play", 0);
                } else if (change == AudioManager.AUDIOFOCUS_LOSS || change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
                    resume = playing && change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT;
                    AeriActivity.command("pause", 0);
                }
            }).build();
        getSystemService(NotificationManager.class).createNotificationChannel(
            new NotificationChannel(CHANNEL, "Aeri", NotificationManager.IMPORTANCE_LOW));
    }

    @Override public int onStartCommand(Intent intent, int flags, int id) {
        if (intent == null) return START_NOT_STICKY;
        if (intent.getAction() != null) {
            AeriActivity.command(intent.getAction(), 0);
            return START_NOT_STICKY;
        }
        latest.connected();
        // A pause may have overtaken startForegroundService. Fulfil its
        // foreground contract before allowing a paused session to demote.
        syncSession();
        return START_NOT_STICKY;
    }

    private void syncSession() {
        boolean first = !started;
        boolean changed = readTrack(latest.track);
        boolean wasPlaying = playing;
        playing = latest.playing;
        long position = duration > 0 ? Math.min(latest.position, duration) : latest.position;
        PlaybackState.Builder state = new PlaybackState.Builder()
            .setActions(PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE
                | PlaybackState.ACTION_SKIP_TO_NEXT | PlaybackState.ACTION_SKIP_TO_PREVIOUS
                | PlaybackState.ACTION_SEEK_TO | PlaybackState.ACTION_FAST_FORWARD | PlaybackState.ACTION_REWIND)
            .setState(playing ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED,
                position, playing ? 1f : 0f, SystemClock.elapsedRealtime());
        // From Android 13, System UI uses session actions for slots four and five.
        if (Build.VERSION.SDK_INT >= 33) {
            state.addCustomAction("rewind", AeriActivity.label("rewind"), android.R.drawable.ic_media_rew);
            state.addCustomAction("forward", AeriActivity.label("forward"), android.R.drawable.ic_media_ff);
        }
        session.setPlaybackState(state.build());
        if (!foreground && (playing || first)) {
            startForeground(1, notification());
            foreground = started = true;
        } else if (changed || playing != wasPlaying) {
            refreshNotification();
        }
        if (playing) {
            main.removeCallbacks(demote);
            if (!wasPlaying) {
                // Only the CPU stays awake, including the gap between songs.
                if (!cpu.isHeld()) cpu.acquire();
                audio.requestAudioFocus(focus);
            }
        } else {
            if (cpu.isHeld()) cpu.release();
            if (!resume && wasPlaying) audio.abandonAudioFocusRequest(focus);
            if (foreground && (wasPlaying || first)) {
                main.removeCallbacks(demote);
                main.postDelayed(demote, 30000L);
            }
        }
    }

    private Notification notification() {
        Notification.Builder builder = new Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.icon)
            .setCategory(Notification.CATEGORY_TRANSPORT)
            .setOngoing(playing).setShowWhen(false)
            .setContentTitle(title).setContentText(artist).setContentIntent(open)
            .addAction(button("prev", android.R.drawable.ic_media_previous))
            .addAction(button("rewind", android.R.drawable.ic_media_rew))
            .addAction(playing ? button("pause", android.R.drawable.ic_media_pause)
                : button("play", android.R.drawable.ic_media_play))
            .addAction(button("forward", android.R.drawable.ic_media_ff))
            .addAction(button("next", android.R.drawable.ic_media_next))
            .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken())
                .setShowActionsInCompactView(0, 2, 4))
            .setOnlyAlertOnce(true);
        if (Build.VERSION.SDK_INT >= 31)
            builder.setForegroundServiceBehavior(Notification.FOREGROUND_SERVICE_IMMEDIATE);
        Bitmap picture = currentCover();
        if (picture != null) builder.setLargeIcon(picture);
        return builder.build();
    }

    private void refreshNotification() {
        getSystemService(NotificationManager.class).notify(1, notification());
    }

    private Notification.Action button(String action, int icon) {
        Intent intent = new Intent(this, Playback.class).setAction(action);
        PendingIntent pending = PendingIntent.getService(this, 0, intent, PendingIntent.FLAG_IMMUTABLE);
        String label = AeriActivity.label(action);
        return new Notification.Action.Builder(android.graphics.drawable.Icon.createWithResource(this, icon),
            label, pending).build();
    }

    @Override public void onTaskRemoved(Intent root) {
        // Only a discarded task reaches this method. Home, PiP and screen
        // lock must leave the audio renderer and media session running.
        removed = true;
        latest.reset();
        main.removeCallbacks(demote);
        session.setActive(false);
        stopForeground(STOP_FOREGROUND_REMOVE);
        getSystemService(NotificationManager.class).cancel(1);
        stopSelf();
        super.onTaskRemoved(root);
        // NativeActivity owns the audio thread and the async runtime, not
        // this Service. A service stop alone leaves both of them running.
        android.os.Process.killProcess(android.os.Process.myPid());
    }

    @Override public void onDestroy() {
        if (active.get() == this) active.clear();
        main.removeCallbacks(demote);
        if (cpu.isHeld()) cpu.release();
        unregisterReceiver(noisy);
        audio.abandonAudioFocusRequest(focus);
        session.release();
        getSystemService(NotificationManager.class).cancel(1);
        super.onDestroy();
    }

    @Override public IBinder onBind(Intent intent) { return null; }
}
