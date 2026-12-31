package app.aerimusic.android;

import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;
import java.util.ArrayList;
import java.util.Arrays;

final class Launcher {
    private static final String[] IDS = {"classic", "official", "smilering", "gear", "wave", "vinyl", "lyrics", "duet", "kawarp", "fluent",
        "aurora", "orbit", "pulse", "prisma", "note_white", "note_black", "white_on_red", "black_on_red"};

    private static ComponentName alias(Context ctx, String id) {
        return new ComponentName(ctx, ctx.getPackageName() + ".Launcher_" + id);
    }

    private static boolean enabled(Context ctx, String id) {
        int state = ctx.getPackageManager().getComponentEnabledSetting(alias(ctx, id));
        return state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED ||
            (state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && id.equals("classic"));
    }

    // A launcher change may outlive the process that saved the preference.
    // Trust Android when exactly one entry is active. Repair interrupted switches only.
    static synchronized String current(Context ctx, String fallback) {
        String first = null;
        int count = 0;
        for (String id : IDS) {
            if (!enabled(ctx, id)) continue;
            if (first == null || id.equals(fallback)) first = id;
            count++;
        }
        if (count == 1) return first;
        if (first == null) first = Arrays.asList(IDS).contains(fallback) ? fallback : "classic";
        return select(ctx, first);
    }

    // Never disable the actual NativeActivity. Older launchers must see the
    // replacement before the old alias disappears. Android 13 can swap atomically.
    static synchronized String select(Context ctx, String id) {
        if (!Arrays.asList(IDS).contains(id)) return "";
        PackageManager pm = ctx.getPackageManager();
        ArrayList<ComponentName> changes = new ArrayList<>();
        if (!enabled(ctx, id)) changes.add(alias(ctx, id));
        for (String other : IDS)
            if (!other.equals(id) && enabled(ctx, other)) changes.add(alias(ctx, other));
        if (!changes.isEmpty()) {
            ComponentName chosen = alias(ctx, id);
            if (Build.VERSION.SDK_INT >= 33) Batch.apply(pm, chosen, changes);
            else {
                boolean adding = changes.get(0).equals(chosen);
                if (adding) {
                    pm.setComponentEnabledSetting(chosen, state(true), PackageManager.DONT_KILL_APP);
                    if (!enabled(ctx, id)) return "";
                }
                for (ComponentName old : changes) {
                    if (old.equals(chosen)) continue;
                    try {
                        pm.setComponentEnabledSetting(old, state(false), PackageManager.DONT_KILL_APP);
                    } catch (RuntimeException failure) {
                        // Roll back only if there is still a working entry.
                        if (adding && pm.getComponentEnabledSetting(old) != state(false))
                            pm.setComponentEnabledSetting(chosen, state(false), PackageManager.DONT_KILL_APP);
                        return "";
                    }
                }
            }
        }
        return enabled(ctx, id) ? id : "";
    }

    private static int state(boolean selected) {
        return selected ? PackageManager.COMPONENT_ENABLED_STATE_ENABLED : PackageManager.COMPONENT_ENABLED_STATE_DISABLED;
    }

    private static final class Batch {
        static void apply(PackageManager pm, ComponentName chosen, ArrayList<ComponentName> changes) {
            ArrayList<PackageManager.ComponentEnabledSetting> batch = new ArrayList<>();
            for (ComponentName c : changes)
                batch.add(new PackageManager.ComponentEnabledSetting(c, state(c.equals(chosen)), PackageManager.DONT_KILL_APP));
            pm.setComponentEnabledSettings(batch);
        }
    }
}
