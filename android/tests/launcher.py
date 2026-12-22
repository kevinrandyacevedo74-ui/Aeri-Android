"""Run the production Launcher code against a small in-memory PackageManager."""
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory

stubs = {
    "android/os/Build.java": """
package android.os;
public class Build { public static class VERSION { public static int SDK_INT; } }
""",
    "android/content/Context.java": """
package android.content;
import android.content.pm.PackageManager;
public class Context {
    private final PackageManager pm = new PackageManager();
    public String getPackageName() { return "app.aerimusic.android"; }
    public PackageManager getPackageManager() { return pm; }
}
""",
    "android/content/ComponentName.java": """
package android.content;
public class ComponentName {
    public final String name;
    public ComponentName(Context ctx, String name) { this.name = name; }
    public boolean equals(Object obj) { return obj instanceof ComponentName && ((ComponentName)obj).name.equals(name); }
    public int hashCode() { return name.hashCode(); }
}
""",
    "android/content/pm/PackageManager.java": """
package android.content.pm;
import android.content.ComponentName;
import java.util.*;

public class PackageManager {
    public static final int COMPONENT_ENABLED_STATE_DEFAULT = 0, COMPONENT_ENABLED_STATE_ENABLED = 1,
        COMPONENT_ENABLED_STATE_DISABLED = 2, DONT_KILL_APP = 1;
    public final Set<String> active = new HashSet<>(Arrays.asList("app.aerimusic.android.Launcher_classic"));
    public int batches, writes;
    private final Map<String,Integer> values = new HashMap<>();
    public int getComponentEnabledSetting(ComponentName name) { return values.getOrDefault(name.name,0); }
    public void setComponentEnabledSetting(ComponentName name, int state, int flags) {
        writes++;
        apply(name, state, flags);
        if (active.isEmpty()) throw new AssertionError("No launcher during switch");
    }
    private void apply(ComponentName name, int state, int flags) {
        if (!name.name.startsWith("app.aerimusic.android.Launcher_") || flags != DONT_KILL_APP)
            throw new AssertionError("Unexpected component or restart");
        values.put(name.name, state);
        if (state == COMPONENT_ENABLED_STATE_ENABLED) active.add(name.name);
        else active.remove(name.name);
    }
    public static class ComponentEnabledSetting {
        final ComponentName name;
        final int state, flags;
        public ComponentEnabledSetting(ComponentName n,int s,int f) { name=n; state=s; flags=f; }
    }
    public void setComponentEnabledSettings(List<ComponentEnabledSetting> items) {
        batches++;
        for (ComponentEnabledSetting item : items) apply(item.name, item.state, item.flags);
    }
}
""",
    "app/aerimusic/android/LauncherTest.java": """
package app.aerimusic.android;
import android.content.Context;
import android.content.pm.PackageManager;
import android.os.Build;

public class LauncherTest {
    public static void main(String[] variants) {
        for (int api : new int[] {28, 32, 33, 35}) {
            Build.VERSION.SDK_INT = api;
            Context context = new Context();
            PackageManager pm = context.getPackageManager();
            for (int i = 0; i <= variants.length; ++i) {
                String id = variants[i % variants.length];
                for (int attempt = 0; attempt < 2; ++attempt) {
                    if (!Launcher.select(context, id).equals(id)) throw new AssertionError(id);
                    if (!Launcher.select(context, "invalid").isEmpty()) throw new AssertionError("Invalid choice");
                    if (pm.active.size()!=1 || !pm.active.contains(context.getPackageName()+".Launcher_"+id))
                        throw new AssertionError(pm.active);
                }
            }
            if (pm.batches != (api >= 33 ? variants.length : 0) || pm.writes != (api < 33 ? 2*variants.length : 0))
                throw new AssertionError("Redundant writes or wrong API");
        }
        System.out.println("Launcher simulation OK on API 28, 32, 33 and 35");
    }
}
"""
}


def verify(compiler, variants):
    with TemporaryDirectory() as root:
        sources = [Path(__file__).resolve().parents[1] / "java/app/aerimusic/android/Launcher.java"]
        for name, body in stubs.items():
            path = Path(root) / name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_text(body)
            sources.append(path)
        sp.run(compiler + ["-d", root, *sources], check=True)
        sp.run(["java", "-cp", root, "app.aerimusic.android.LauncherTest", *variants], check=True)
