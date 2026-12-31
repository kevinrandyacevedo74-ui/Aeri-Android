package app.aerimusic.android;

import android.app.Activity;
import android.content.*;
import android.content.pm.PackageInstaller;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Bundle;
import android.provider.Settings;
import android.text.format.Formatter;
import android.view.*;
import android.widget.*;
import java.lang.ref.WeakReference;

// This dialog and the private InstallResult receiver share the :updates process.
// The system confirmation is only opened while the user is in this activity.
public final class UpdateActivity extends Activity {
    private static final int PERMISSION = 291;
    private static WeakReference<UpdateActivity> front = new WeakReference<>(null);
    private Updates task;
    private Release release;
    private TextView heading, status;
    private Button primary, github;
    private ProgressBar progress;
    private boolean awaitingPermission, installing;

    @Override protected void onCreate(Bundle state) {
        AppLanguage.restore(this);
        super.onCreate(state);
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        setFinishOnTouchOutside(false);
        ScrollView scroll = new ScrollView(this);
        LinearLayout body = new LinearLayout(this);
        body.setOrientation(LinearLayout.VERTICAL);
        body.setPadding(dp(22), dp(20), dp(22), dp(12));
        scroll.addView(body);
        heading = new TextView(this);
        heading.setTextSize(20);
        heading.setTypeface(Typeface.DEFAULT_BOLD);
        body.addView(heading);
        status = new TextView(this);
        status.setTextSize(15);
        status.setPadding(0, dp(12), 0, dp(12));
        body.addView(status);
        progress = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        progress.setMax(100);
        progress.setProgressTintList(android.content.res.ColorStateList.valueOf(0xffff647f));
        body.addView(progress, -1, dp(12));
        primary = new Button(this);
        primary.setAllCaps(false);
        primary.setMinHeight(dp(48));
        body.addView(primary);
        LinearLayout extra = new LinearLayout(this);
        github = new Button(this, null, android.R.attr.borderlessButtonStyle);
        github.setText("GitHub");
        github.setAllCaps(false);
        github.setOnClickListener(v -> openPage());
        Button cancel = new Button(this, null, android.R.attr.borderlessButtonStyle);
        cancel.setText(android.R.string.cancel);
        cancel.setAllCaps(false);
        cancel.setOnClickListener(v -> finish());
        extra.addView(github, new LinearLayout.LayoutParams(0, -2, 1));
        extra.addView(cancel, new LinearLayout.LayoutParams(0, -2, 1));
        body.addView(extra);
        setContentView(scroll);
        resize();
        lookup();
    }

    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }

    private void resize() {
        getWindow().setLayout(Math.min(dp(420), getResources().getDisplayMetrics().widthPixels - dp(24)),
            WindowManager.LayoutParams.WRAP_CONTENT);
    }

    @Override public void onConfigurationChanged(android.content.res.Configuration c) {
        super.onConfigurationChanged(c);
        resize();
    }

    private void show(int message, int action, Runnable click) {
        heading.setText(release == null ? getString(R.string.updates)
            : getString(R.string.update_title, release.displayVersion()));
        status.setText(message);
        boolean busy = click == null && message != R.string.no_new;
        progress.setVisibility(busy ? View.VISIBLE : View.GONE);
        progress.setIndeterminate(busy);
        github.setVisibility(busy ? View.GONE : View.VISIBLE);
        primary.setVisibility(click == null ? View.GONE : View.VISIBLE);
        if (click != null) {
            primary.setText(action);
            primary.setOnClickListener(v -> click.run());
        }
    }

    private void openPage() {
        try {
            startActivity(new Intent(Intent.ACTION_VIEW,
                Uri.parse(release == null ? Release.LATEST_PAGE : release.page())));
        } catch (RuntimeException missing) {
            Toast.makeText(this, R.string.update_error, Toast.LENGTH_LONG).show();
        }
    }

    private Updates begin() {
        if (task != null) task.cancel();
        task = new Updates(this, true);
        return task;
    }

    private void post(Updates run, Runnable next) {
        runOnUiThread(() -> {
            if (run == task && !isFinishing() && !isDestroyed()) next.run();
        });
    }

    private void error() { error(null); }

    private void error(Exception failure) {
        installing = false;
        int message = R.string.update_error;
        if (failure instanceof UpdatePackage.Invalid) {
            switch (((UpdatePackage.Invalid) failure).problem) {
                case SIGNATURE: message = R.string.update_signature; break;
                case COMPATIBILITY: message = R.string.update_incompatible; break;
                case READER: message = R.string.update_reader; break;
            }
        } else if (failure instanceof UpdateTransfer.Storage) {
            message = R.string.update_storage;
        } else if (failure instanceof java.net.ProtocolException || failure instanceof java.util.zip.ZipException) {
            message = R.string.update_corrupt;
        }
        show(message, R.string.retry_update, this::lookup);
    }

    private void lookup() {
        release = null;
        show(R.string.checking, 0, null);
        Updates run = begin();
        new Thread(() -> {
            try {
                Release r = run.latest();
                long installed = Updates.installed(this).getLongVersionCode();
                if (r == null) { post(run, this::error); return; }
                if (r.code <= installed) {
                    post(run, () -> show(R.string.no_new, 0, null));
                    return;
                }
                boolean ready = run.verified(this, r);
                post(run, () -> {
                    release = r;
                    if (ready) offer();
                    else {
                        show(R.string.install_question, R.string.download, this::download);
                        status.append("\n\n" + Formatter.formatFileSize(this, r.size));
                    }
                });
            } catch (Exception e) { post(run, () -> error(e)); }
        }, "aeri-release-info").start();
    }

    private void download() {
        show(R.string.downloading, 0, null);
        progress.setIndeterminate(false);
        progress.setProgress(0);
        Updates run = begin();
        Release r = release;
        new Thread(() -> {
            try {
                run.download(this, r, percent -> post(run, () -> {
                    if (percent == 100) {
                        show(R.string.verifying, 0, null);
                        return;
                    }
                    progress.setIndeterminate(false);
                    progress.setProgress(percent);
                    String done = Formatter.formatFileSize(this, r.size * percent / 100);
                    String total = Formatter.formatFileSize(this, r.size);
                    status.setText(getString(R.string.downloading) + "\n\n" + done + " / " + total + "  ·  " + percent + " %");
                }));
                post(run, this::offer);
            } catch (Exception e) { post(run, () -> error(e)); }
        }, "aeri-verify-update").start();
    }

    private void offer() {
        installing = false;
        show(R.string.update_message, R.string.install_update, this::requestInstall);
    }

    private boolean permitted() {
        try { return getPackageManager().canRequestPackageInstalls(); }
        catch (RuntimeException unavailable) { return false; }
    }

    private void requestInstall() {
        if (!Updates.online(this)) { error(); return; }
        if (!permitted()) {
            show(R.string.install_permission, R.string.review, this::permission);
            return;
        }
        installing = true;
        show(R.string.install_update, 0, null);
        Updates run = begin();
        Release r = release;
        new Thread(() -> {
            try {
                if (!run.install(this, r, true)) post(run, this::error);
            } catch (Exception unsupported) {
                post(run, this::openVerifiedFile);
            }
        }, "aeri-install").start();
    }

    private void permission() {
        Uri app = Uri.parse("package:" + getPackageName());
        for (Intent screen : new Intent[] {
            new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, app),
            new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES),
            new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, app)
        }) {
            try {
                awaitingPermission = true;
                startActivityForResult(screen, PERMISSION);
                return;
            } catch (RuntimeException missing) { awaitingPermission = false; }
        }
        show(R.string.install_permission, R.string.retry_update, this::requestInstall);
    }

    @Override protected void onResume() {
        super.onResume();
        front = new WeakReference<>(this);
        if (awaitingPermission) {
            awaitingPermission = false;
            requestInstall();
        }
    }

    @Override protected void onStop() {
        // Do not leave an inactive dialog stuck when a session callback
        // arrived while another activity was in front.
        if (installing) {
            task.cancel();
            offer();
        }
        super.onStop();
    }

    @Override protected void onPause() {
        if (front.get() == this) front.clear();
        super.onPause();
    }

    @SuppressWarnings("deprecation")
    static boolean handleResult(Intent event, int state) {
        UpdateActivity a = front.get();
        if (a == null || a.isFinishing() || !a.installing || a.release == null
                || !a.release.tag.equals(event.getStringExtra("tag"))
                || event.getIntExtra("session", -1) != event.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -2))
            return false;
        if (state == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            Intent confirm = android.os.Build.VERSION.SDK_INT >= 33
                ? event.getParcelableExtra(Intent.EXTRA_INTENT, Intent.class)
                : event.getParcelableExtra(Intent.EXTRA_INTENT);
            if (confirm != null && Updates.online(a) && a.permitted()) {
                try {
                    a.startActivity(confirm);
                    a.offer();
                    return true;
                } catch (RuntimeException unsupported) { /* try the private URI below */ }
            }
            int id = event.getIntExtra("session", -1);
            try { a.getPackageManager().getPackageInstaller().abandonSession(id); }
            catch (RuntimeException ignored) {}
        }
        a.installing = false;
        if (state == PackageInstaller.STATUS_FAILURE_ABORTED) a.offer();
        else if (state == PackageInstaller.STATUS_FAILURE_BLOCKED)
            a.show(R.string.install_permission, R.string.review, a::permission);
        else a.openVerifiedFile();
        return true;
    }

    // Some manufacturer installers support the APK viewer only. Verify the
    // exact cached package again before granting one read-only URI.
    private void openVerifiedFile() {
        installing = false;
        Updates run = begin();
        Release r = release;
        new Thread(() -> {
            try {
                if (!run.verified(this, r)) { post(run, this::error); return; }
                post(run, () -> {
                    if (front.get() != this || !permitted() || !Updates.online(this)) { offer(); return; }
                    Intent view = new Intent(Intent.ACTION_VIEW)
                        .setDataAndType(UpdateFile.URI, UpdateFile.TYPE)
                        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    view.setClipData(ClipData.newRawUri(Release.APK, UpdateFile.URI));
                    try { startActivity(view); finish(); }
                    catch (RuntimeException missing) { error(); }
                });
            } catch (Exception e) { post(run, () -> error(e)); }
        }, "aeri-installer-fallback").start();
    }

    @Override protected void onDestroy() {
        if (task != null) task.cancel();
        super.onDestroy();
    }
}
