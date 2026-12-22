package app.aerimusic.android;

import android.content.ComponentName;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;
import java.util.ArrayList;
import java.util.Arrays;

final class Launcher {
    private static final String[] IDS = {"classic", "official", "smilering", "gear", "wave", "vinyl", "lyrics", "duet", "kawarp", "fluent"};

    private static ComponentName alias(Context ctx, String id) {
        return new ComponentName(ctx, ctx.getPackageName() + ".Launcher_" + id);
    }

    private static boolean enabled(Context ctx, String id) {
        int state = ctx.getPackageManager().getComponentEnabledSetting(alias(ctx, id));
        return state == PackageManager.COMPONENT_ENABLED_STATE_ENABLED ||
            (state == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT && id.equals("classic"));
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
            else for (ComponentName c : changes)
                pm.setComponentEnabledSetting(c, state(c.equals(chosen)), PackageManager.DONT_KILL_APP);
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
