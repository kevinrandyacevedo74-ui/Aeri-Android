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
    private MediaSession session;
    private AudioManager audio;
    private AudioFocusRequest focus;
    private boolean playing, resume;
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

    static void clearCover() {
        cover.select("");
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
        session = new MediaSession(this, "Aeri");
        session.setCallback(new MediaSession.Callback() {
            @Override public void onPlay() { AeriActivity.command("play", 0); }
            @Override public void onPause() { AeriActivity.command("pause", 0); }
            @Override public void onSkipToNext() { AeriActivity.command("next", 0); }
            @Override public void onSkipToPrevious() { AeriActivity.command("prev", 0); }
            @Override public void onSeekTo(long ms) { AeriActivity.command("seek", ms); }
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
        boolean changed = readTrack(intent.getStringExtra("track"));
        boolean wasPlaying = playing;
        if (intent.hasExtra("playing")) {
            playing = intent.getBooleanExtra("playing", false);
            session.setPlaybackState(new PlaybackState.Builder()
                .setActions(PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE
                    | PlaybackState.ACTION_SKIP_TO_NEXT | PlaybackState.ACTION_SKIP_TO_PREVIOUS | PlaybackState.ACTION_SEEK_TO)
                .setState(playing ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED,
                    intent.getLongExtra("position", 0), playing ? 1 : 0).build());
        }
        if (playing && !wasPlaying) startForeground(1, notification());
        else if (changed || playing != wasPlaying) refreshNotification();
        if (playing && !wasPlaying) audio.requestAudioFocus(focus);
        if (!playing) {
            if (!resume) audio.abandonAudioFocusRequest(focus);
            stopForeground(STOP_FOREGROUND_DETACH);
        }
        return START_NOT_STICKY;
    }

    private Notification notification() {
        Notification.Builder builder = new Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.icon)
            .setCategory(Notification.CATEGORY_TRANSPORT)
            .setOngoing(playing).setShowWhen(false)
            .setContentTitle(title).setContentText(artist).setContentIntent(open)
            .addAction(button("prev", android.R.drawable.ic_media_previous))
            .addAction(playing ? button("pause", android.R.drawable.ic_media_pause)
                : button("play", android.R.drawable.ic_media_play))
            .addAction(button("next", android.R.drawable.ic_media_next))
            .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken())
                .setShowActionsInCompactView(0, 1, 2))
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

    @Override public void onDestroy() {
        if (active.get() == this) active.clear();
        unregisterReceiver(noisy);
        audio.abandonAudioFocusRequest(focus);
        session.release();
        getSystemService(NotificationManager.class).cancel(1);
        super.onDestroy();
    }

    @Override public IBinder onBind(Intent intent) { return null; }
}
