package app.aerimusic.android;

import android.app.*;
import android.content.*;
import android.content.res.Configuration;
import android.media.AudioManager;
import android.net.Uri;
import android.os.*;
import android.util.Rational;
import android.view.*;
import android.webkit.*;
import java.util.concurrent.*;
import org.json.*;

public final class AeriActivity extends NativeActivity {
    static { System.loadLibrary("aeri"); }
    static native void insets(int left, int top, int right, int bottom);
    static native String label(String action);
    static native void edit(int action, String text);
    private Keyboard keyboard;
    private PlaylistEditor filter;
    private Connections connections;
    // <mobile-only>
    private static final int VOICE = 169, VOICE_PERMISSION = 170;
    private boolean voicePending, voiceAfterResume;
    // </mobile-only>
    private Edges edges;
    static native void command(String event, long position);
    // <mobile-only>
    private MusicTree music;
    // </mobile-only>
    private final Documents documents = new Documents(this);
    private final Handler main = new Handler(Looper.getMainLooper());
    private Dialog browser;
    // <mobile-only>
    private static final int MICROPHONE = 167;
    private boolean askingMic, startWhenResumed;
    // </mobile-only>
    private volatile boolean foreground;
    // <mobile-only>
    private volatile int generation;
    // </mobile-only>

    @Override protected void onResume() {
        super.onResume();
        foreground = true;
        connections.resume();
        // <mobile-only>
        if (voiceAfterResume) {
            voiceAfterResume = false;
            voice();
        }
        if (startWhenResumed) {
            startWhenResumed = false;
            command("microphone", 1);
        }
        // </mobile-only>
    }

    @Override protected void onPause() {
        foreground = false;
        command("save-state", 0);
        // <mobile-only>
        generation++;
        // </mobile-only>
        super.onPause();
    }

    // <mobile-only>
    private boolean allowed() {
        return checkSelfPermission(android.Manifest.permission.RECORD_AUDIO) ==
            android.content.pm.PackageManager.PERMISSION_GRANTED;
    }

    private void voice() {
        if (!foreground || askingMic || voicePending || isDestroyed()) return;
        keyboard.show("0");
        if (!allowed()) {
            requestPermissions(new String[]{android.Manifest.permission.RECORD_AUDIO}, VOICE_PERMISSION);
            return;
        }
        Intent speech = new Intent(android.speech.RecognizerIntent.ACTION_RECOGNIZE_SPEECH)
            .putExtra(android.speech.RecognizerIntent.EXTRA_LANGUAGE_MODEL, android.speech.RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            .putExtra(android.speech.RecognizerIntent.EXTRA_MAX_RESULTS, 1)
            .putExtra(android.speech.RecognizerIntent.EXTRA_PROMPT, getString(R.string.voice_prompt));
        try {
            voicePending = true;
            startActivityForResult(speech, VOICE);
        } catch (RuntimeException unavailable) {
            voicePending = false;
            notice(R.string.voice_unavailable);
        }
    }

    private void notice(int text) {
        android.widget.Toast.makeText(this, text, android.widget.Toast.LENGTH_LONG).show();
    }

    private void askMicrophone() {
        if (askingMic || isDestroyed()) return;
        if (!foreground) { command("microphone", 0); return; }
        askingMic = true;
        requestPermissions(new String[]{android.Manifest.permission.RECORD_AUDIO}, MICROPHONE);
    }

    @Override public void onRequestPermissionsResult(int code, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(code, permissions, results);
        if (code == VOICE_PERMISSION) {
            if (!allowed()) notice(R.string.mic_denied);
            else if (foreground) voice();
            else voiceAfterResume = true;
            return;
        }
        if (code != MICROPHONE || !askingMic) return;
        askingMic = false;
        boolean ok = results.length > 0 && allowed();
        if (ok && !foreground) startWhenResumed = true;
        else command("microphone", ok ? 1 : 0);
    }

    // Constructed and read exclusively on the recognizer's worker thread.
    public final class Microphone {
        private final int epoch = generation;
        private final android.media.AudioRecord input;

        Microphone() {
            if (!foreground || !allowed()) throw new SecurityException();
            int channel = android.media.AudioFormat.CHANNEL_IN_MONO;
            int format = android.media.AudioFormat.ENCODING_PCM_16BIT;
            int min = android.media.AudioRecord.getMinBufferSize(16000, channel, format);
            if (min <= 0) throw new IllegalStateException();
            input = new android.media.AudioRecord(android.media.MediaRecorder.AudioSource.MIC,
                16000, channel, format, Math.max(6400, min * 2));
            try {
                input.startRecording();
                if (input.getRecordingState() != android.media.AudioRecord.RECORDSTATE_RECORDING)
                    throw new IllegalStateException();
            } catch (RuntimeException e) {
                input.release();
                throw e;
            }
        }

        public int read(short[] pcm) {
            if (!foreground || generation != epoch) return -1;
            try { return input.read(pcm, 0, pcm.length, android.media.AudioRecord.READ_NON_BLOCKING); }
            catch (RuntimeException e) { return -1; }
        }

        public void close() { input.release(); }
    }

    public Microphone openMicrophone() { return new Microphone(); }
    // </mobile-only>


    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        AppLanguage.restore(this);
        // <mobile-only>
        music = new MusicTree(this);
        // </mobile-only>
        connections = new Connections(this);
        try { UpdateJob.schedule(this); }
        catch (RuntimeException e) { android.util.Log.w("Aeri", "JobScheduler unavailable"); }
        edges = new Edges(this);
        // Android owns PiP bounds. Redraw the actual resized surface, even
        // when paused, without feeding its size back as a new aspect ratio.
        getWindow().getDecorView().addOnLayoutChangeListener((v,l,t,r,b,ol,ot,or,ob) -> {
            if (isInPictureInPictureMode() && (r-l != or-ol || b-t != ob-ot))
                command("pip", 1);
        });
        filter = new PlaylistEditor(this);
        addContentView(filter, new android.widget.FrameLayout.LayoutParams(1, 1, Gravity.TOP | Gravity.LEFT));
        keyboard = new Keyboard(this);
        addContentView(keyboard, new ViewGroup.LayoutParams(1, 1));
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        route(getIntent());
    }

    @Override public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        // Navigation mode may have changed while the system settings were open.
        if (focused && edges != null) {
            edges.refresh();
            if (foreground && !isInPictureInPictureMode()
                // <mobile-only>
                && !askingMic && !voicePending
                // </mobile-only>
            )
                UpdateJob.reminder(this);
        }
    }

    @Override protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        route(intent);
    }

    private void route(Intent intent) {
        if (Intent.ACTION_VIEW.equals(intent.getAction()) && intent.getData() != null) {
            String scheme = intent.getScheme();
            if ("aeri".equals(scheme) || "ytm-rs".equals(scheme)) command(intent.getDataString(), 0);
        }
    }

    @Override protected void onActivityResult(int request, int result, Intent intent) {
        super.onActivityResult(request, result, intent);
        // <mobile-only>
        if (request == VOICE) {
            voicePending = false;
            if (result == RESULT_OK) {
                java.util.List<String> words = intent == null ? null :
                    intent.getStringArrayListExtra(android.speech.RecognizerIntent.EXTRA_RESULTS);
                if (words != null && !words.isEmpty() && words.get(0) != null && !words.get(0).trim().isEmpty())
                    edit(6, words.get(0).trim());
                else notice(R.string.voice_empty);
            }
            return;
        }
        music.finish(request, result, intent);
        // </mobile-only>
        documents.finish(request, result, intent);
    }

    @Override public void onPictureInPictureModeChanged(boolean on, Configuration config) {
        super.onPictureInPictureModeChanged(on, config);
        command("pip", on ? 1 : 0);
        getWindow().getDecorView().requestApplyInsets();
    }

    @Override public void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        getWindow().getDecorView().requestApplyInsets();
    }

    // Called from native workers, never from the main thread.
    public Avc decoder(int width, int height, byte[] setup) throws java.io.IOException {
        return Avc.open(width, height, setup);
    }

    public void artwork(String key, byte[] data) {
        android.graphics.Bitmap picture = Playback.decodeCover(data);
        if (picture != null) main.post(() -> {
            if (!isDestroyed()) Playback.picture(key, picture);
        });
    }

    @Override protected void onDestroy() {
        command("pip", 0);
        Playback.stop(this);
        if (browser != null) browser.dismiss();
        // <mobile-only>
        music.cancel();
        // </mobile-only>
        documents.cancel();
        connections.close();
        super.onDestroy();
    }

    // JNI calls arrive on Rust threads. Browser and document requests wait on workers only.
    // Ask about the media route, not every paired headset. Leave codec and
    // routing decisions to Android, including calls and noisy-device handling.
    private String mediaRate() {
        AudioManager audio = getSystemService(AudioManager.class);
        String preferred = audio.getProperty(AudioManager.PROPERTY_OUTPUT_SAMPLE_RATE);
        if (Build.VERSION.SDK_INT >= 33) {
            try {
                android.media.AudioAttributes music = new android.media.AudioAttributes.Builder()
                    .setUsage(android.media.AudioAttributes.USAGE_MEDIA)
                    .setContentType(android.media.AudioAttributes.CONTENT_TYPE_MUSIC).build();
                for (android.media.AudioDeviceInfo device : audio.getAudioDevicesForAttributes(music)) {
                    switch (device.getType()) {
                        case android.media.AudioDeviceInfo.TYPE_BLUETOOTH_A2DP:
                        case android.media.AudioDeviceInfo.TYPE_BLE_HEADSET:
                        case android.media.AudioDeviceInfo.TYPE_BLE_SPEAKER:
                        case android.media.AudioDeviceInfo.TYPE_BLE_BROADCAST:
                            return MediaRate.choose(preferred, device.getSampleRates());
                    }
                }
            } catch (RuntimeException ignored) { /* Route details unavailable on this device. */ }
        }
        return MediaRate.choose(preferred, null);
    }

    public String request(String op, String arg) throws Exception {
        switch (op) {
            case "media-rate": return mediaRate();
            case "pcm-priority":
                // Called synchronously by the decoder worker, never the UI.
                try { android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_AUDIO); }
                catch (RuntimeException ignored) { /* Some vendors restrict priority changes. */ }
                return "";
            case "system-languages": return android.content.res.Resources.getSystem().getConfiguration().getLocales().toLanguageTags();
            // <mobile-only>
            case "download-permit": return music.permit(arg, connections);
            case "music-choose": music.choose(true); return music.label();
            case "music-label": return music.label();
            case "music-store": return music.store(new java.io.File(arg));
            case "music-open": return music.open(arg);
            case "music-exists": return music.exists(arg) ? "1" : "0";
            case "music-delete": music.delete(arg); return "";
            case "music-browse": main.post(() -> music.browse(arg)); return "";
            // </mobile-only>
            case "launcher": return Launcher.select(this, arg);
            // <mobile-only>
            case "mic-access":
                if (allowed()) return foreground ? "ok" : "inactive";
                main.post(this::askMicrophone);
                return "pending";
            // </mobile-only>
            case "seal": case "unseal": return Vault.protect(arg, op.equals("seal"));
            case "login": case "lyrics":
                CompletableFuture<String> reply = new CompletableFuture<>();
                main.post(() -> openBrowser(op.equals("lyrics"), arg, reply));
                return reply.get();
            case "file": case "files": case "save": case "folder":
                return documents.pick(op, new JSONArray(arg));
            case "publish": documents.publish(arg); return "";
            default: main.post(() -> dispatch(op, arg)); return "";
        }
    }

    private PictureInPictureParams pipParams(String ratio) {
        int width = Math.min(2300, Math.max(435, Integer.parseInt(ratio)));
        PictureInPictureParams.Builder params = new PictureInPictureParams.Builder()
            .setAspectRatio(new Rational(width, 1000));
        if (Build.VERSION.SDK_INT >= 31) params.setSeamlessResizeEnabled(true);
        return params.build();
    }

    private void dispatch(String op, String arg) {
        if (isDestroyed()) return;
        try {
            switch (op) {
                case "error": new AlertDialog.Builder(this).setMessage(arg)
                        .setPositiveButton(android.R.string.ok, null).show(); break;
                case "forget": CookieManager.getInstance().removeAllCookies(null); break;
                case "url":
                    if (arg.startsWith("/")) { documents.browse(arg); break; }
                    Uri link = Uri.parse(arg);
                    if ("https".equals(link.getScheme()) || "http".equals(link.getScheme()))
                        startActivity(new Intent(Intent.ACTION_VIEW, link));
                    break;
                case "copy": getSystemService(ClipboardManager.class)
                        .setPrimaryClip(ClipData.newPlainText("Aeri", arg)); break;
                case "background": moveTaskToBack(true); break;
                case "pip":
                    boolean entered = false;
                    try {
                        if (foreground && getPackageManager().hasSystemFeature("android.software.picture_in_picture")) {
                            keyboard.show("0");
                            entered = enterPictureInPictureMode(pipParams(arg));
                        }
                    } catch (RuntimeException unavailable) { /* Disabled by the device or user. */ }
                    if (!entered) command("pip", -1);
                    break;
                case "pip-ratio":
                    if (isInPictureInPictureMode()) setPictureInPictureParams(pipParams(arg));
                    break;
                case "locale":
                    AppLanguage.save(this, arg);
                    break;
                case "data-saver": connections.saver("1".equals(arg)); break;
                // <mobile-only>
                case "voice": voice(); break;
                // </mobile-only>
                case "release-page":
                    startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(Release.LATEST_PAGE)));
                    break;
                case "updates": startActivity(new Intent(this, UpdateActivity.class)); break;
                case "playlist-field": filter.place(arg); break;
                case "playlist-close": filter.close(); break;
                case "keyboard": keyboard.show(arg); break;
                case "fullscreen": fullscreen(arg.equals("1")); break;
                case "awake":
                    if (arg.equals("1")) getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                    else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
                    break;
                case "track": Playback.trackChanged(arg); break;
                case "playing": case "paused":
                    Playback.publish(this, op.equals("playing"), Long.parseLong(arg));
                    break;
                case "stop": Playback.stop(this); break;
            }
        } catch (RuntimeException e) {
            android.util.Log.w("Aeri", op + " unavailable: " + e.getClass().getSimpleName());
        }
    }

    @SuppressWarnings("deprecation")
    private void fullscreen(boolean on) {
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController bars = getWindow().getInsetsController();
            if (bars == null) return;
            bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            if (on) bars.hide(WindowInsets.Type.systemBars());
            else bars.show(WindowInsets.Type.systemBars());
        } else {
            getWindow().getDecorView().setSystemUiVisibility(Edges.LAYOUT | (on ?
                View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY : View.SYSTEM_UI_FLAG_VISIBLE));
        }
    }

    private void openBrowser(boolean lyrics, String request, CompletableFuture<String> result) {
        if (isDestroyed() || browser != null) { result.complete(""); return; }
        try {
            JSONArray site = lyrics ? null : new JSONArray(request);
            String start = lyrics ? request : site.getString(0);
            Uri home = Uri.parse(lyrics ? start : site.getString(1));
            String key = lyrics ? "" : site.getString(2);
            Dialog dialog = new Dialog(this, android.R.style.Theme_Material_NoActionBar);
            WebView web = new WebView(this);
            browser = dialog;
            web.getSettings().setJavaScriptEnabled(true);
            web.getSettings().setDomStorageEnabled(true);
            web.getSettings().setAllowFileAccess(false);
            web.getSettings().setAllowContentAccess(false);
            dialog.setContentView(web);
            dialog.setOnDismissListener(d -> {
                browser = null;
                web.stopLoading();
                web.destroy();
                result.complete("");
            });
            web.setWebViewClient(new WebViewClient() {
                @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest req) {
                    return !"https".equals(req.getUrl().getScheme());
                }
                @Override public void onPageFinished(WebView v, String url) {
                    if (browser != dialog || !atHome(url)) return;
                    if (!lyrics && atHome(v.getUrl())) {
                        String all = CookieManager.getInstance().getCookie(home.toString());
                        if (all == null) return;
                        for (String part : all.split("; *")) {
                            if (!part.startsWith(key + "=") || part.length() <= key.length()+1) continue;
                            result.complete(key.equals("sp_dc") ? part.substring(key.length()+1) : all);
                            dialog.dismiss();
                            break;
                        }
                    }
                }
                boolean atHome(String url) {
                    if (url == null) return false;
                    Uri uri = Uri.parse(url);
                    return "https".equals(uri.getScheme()) && home.getAuthority().equals(uri.getAuthority());
                }
            });
            if (lyrics) {
                // The challenge posts to its parent. Check the origin before accepting a response.
                web.setWebChromeClient(new WebChromeClient() {
                    @Override public boolean onJsPrompt(WebView v, String url, String msg, String value, JsPromptResult prompt) {
                        prompt.cancel();
                        if (browser == dialog && start.equals(url) && start.equals(v.getUrl())
                                && "turnstile-token".equals(msg) && value != null && !value.isEmpty()) {
                            result.complete(value);
                            main.post(dialog::dismiss);
                        }
                        return true;
                    }
                });
                String script = "window.addEventListener('message',e=>{if(e.origin===location.origin"
                    + "&&e.data&&e.data.type==='turnstile-token')prompt(e.data.type,e.data.token)})";
                web.setWebViewClient(new WebViewClient() {
                    @Override public void onPageStarted(WebView v, String url, android.graphics.Bitmap icon) {
                        if (start.equals(url)) v.evaluateJavascript(script, null);
                    }
                    @Override public void onPageFinished(WebView v, String url) {
                        if (start.equals(url)) v.evaluateJavascript(script, null);
                    }
                });
                main.postDelayed(() -> { if (browser == dialog) dialog.dismiss(); }, 120000);
            }
            dialog.show();
            if (lyrics) {
                dialog.getWindow().getDecorView().setAlpha(0);
                dialog.getWindow().clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND);
                dialog.getWindow().addFlags(WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE | WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE);
                main.postDelayed(() -> {
                    if (browser == dialog) {
                        dialog.getWindow().clearFlags(WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE | WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE);
                        dialog.getWindow().getDecorView().setAlpha(1);
                    }
                }, 15000);
            }
            web.loadUrl(start);
        } catch (Exception error) {
            result.completeExceptionally(error);
            if (browser != null) browser.dismiss();
        }
    }
}
