package app.aerimusic.android;

import android.app.*;
import android.content.*;
import android.media.*;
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
    private String title = "", artist = "";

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
        String track = intent.getStringExtra("track");
        if (track != null && !track.isEmpty()) {
            try {
                JSONArray fields = new JSONArray(track);
                title = fields.optString(0);
                artist = fields.optString(1);
                session.setMetadata(new MediaMetadata.Builder().putString(MediaMetadata.METADATA_KEY_TITLE, title)
                    .putString(MediaMetadata.METADATA_KEY_ARTIST, artist)
                    .putString(MediaMetadata.METADATA_KEY_ALBUM, fields.optString(2))
                    .putLong(MediaMetadata.METADATA_KEY_DURATION, fields.optLong(3))
                    .putString(MediaMetadata.METADATA_KEY_ART_URI, fields.optString(4)).build());
            } catch (JSONException ignored) {}
        }
        boolean wasPlaying = playing;
        if (intent.hasExtra("playing")) {
            playing = intent.getBooleanExtra("playing", false);
            session.setPlaybackState(new PlaybackState.Builder()
                .setActions(PlaybackState.ACTION_PLAY | PlaybackState.ACTION_PAUSE | PlaybackState.ACTION_PLAY_PAUSE
                    | PlaybackState.ACTION_SKIP_TO_NEXT | PlaybackState.ACTION_SKIP_TO_PREVIOUS | PlaybackState.ACTION_SEEK_TO)
                .setState(playing ? PlaybackState.STATE_PLAYING : PlaybackState.STATE_PAUSED,
                    intent.getLongExtra("position", 0), playing ? 1 : 0).build());
        }
        PendingIntent open = PendingIntent.getActivity(this, 0, new Intent(this, AeriActivity.class), PendingIntent.FLAG_IMMUTABLE);
        Notification note = new Notification.Builder(this, CHANNEL).setSmallIcon(R.drawable.icon)
            .setContentTitle(title).setContentText(artist).setContentIntent(open)
            .addAction(button("prev", android.R.drawable.ic_media_previous))
            .addAction(playing ? button("pause", android.R.drawable.ic_media_pause)
                : button("play", android.R.drawable.ic_media_play))
            .addAction(button("next", android.R.drawable.ic_media_next))
            .setStyle(new Notification.MediaStyle().setMediaSession(session.getSessionToken())
                .setShowActionsInCompactView(0, 1, 2))
            .setOnlyAlertOnce(true).build();
        startForeground(1, note);
        if (playing && !wasPlaying) audio.requestAudioFocus(focus);
        if (!playing) {
            if (!resume) audio.abandonAudioFocusRequest(focus);
            stopForeground(STOP_FOREGROUND_DETACH);
        }
        return START_NOT_STICKY;
    }

    private Notification.Action button(String action, int icon) {
        Intent intent = new Intent(this, Playback.class).setAction(action);
        PendingIntent pending = PendingIntent.getService(this, 0, intent, PendingIntent.FLAG_IMMUTABLE);
        String label = AeriActivity.label(action);
        return new Notification.Action.Builder(android.graphics.drawable.Icon.createWithResource(this, icon),
            label, pending).build();
    }

    @Override public void onDestroy() {
        unregisterReceiver(noisy);
        audio.abandonAudioFocusRequest(focus);
        session.release();
        getSystemService(NotificationManager.class).cancel(1);
        super.onDestroy();
    }

    @Override public IBinder onBind(Intent intent) { return null; }
}
