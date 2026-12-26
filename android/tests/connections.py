"""Exercise the production network callbacks with a persistent fake preference store."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess as sp

stubs = {
    "android/os/Looper": "public class Looper { public static Looper getMainLooper() { return null; } }",
    "android/os/Handler": "public class Handler { public Handler(Looper l) {} }",
    "android/content/SharedPreferences": """
        public class SharedPreferences {
            private Boolean saved;
            public boolean getBoolean(String key, boolean fallback) {
                assert key.equals("saver");
                return saved == null ? fallback : saved;
            }
            public SharedPreferences edit() { return this; }
            public SharedPreferences putBoolean(String key, boolean b) {
                assert key.equals("saver");
                saved=b;
                return this;
            }
            public void apply() {}
        }""",
    "android/net/Network": "public class Network {}",
    "android/net/NetworkCapabilities": """
        public class NetworkCapabilities {
            public static final int TRANSPORT_WIFI=1, TRANSPORT_CELLULAR=2, TRANSPORT_VPN=4;
            public static final int NET_CAPABILITY_NOT_METERED=8,
                NET_CAPABILITY_INTERNET=16, NET_CAPABILITY_VALIDATED=32;
            public int bits;
            public boolean hasTransport(int flag) { return (bits & flag)!=0; }
            public boolean hasCapability(int flag) { return (bits & flag)!=0; }
        }""",
    "android/net/ConnectivityManager": """
        public class ConnectivityManager {
            public Network active;
            public NetworkCapabilities caps=new NetworkCapabilities();
            public Network getActiveNetwork() { return active; }
            public NetworkCapabilities getNetworkCapabilities(Network n) { return caps; }
            public void registerDefaultNetworkCallback(NetworkCallback cb, android.os.Handler h) {}
            public void unregisterNetworkCallback(NetworkCallback cb) {}
            public static class NetworkCallback {
                public void onAvailable(Network n) {}
                public void onCapabilitiesChanged(Network n, NetworkCapabilities c) {}
                public void onLost(Network n) {}
            }
        }""",
    "app/aerimusic/android/ConnectionsTest": """
        import android.content.SharedPreferences;
        import android.net.*;
        import static android.net.NetworkCapabilities.*;
        class AeriActivity {
            final SharedPreferences store=new SharedPreferences();
            final ConnectivityManager cm=new ConnectivityManager();
            static long snapshot;
            static int count;
            SharedPreferences getSharedPreferences(String name,int mode) {
                assert name.equals("connectivity");
                return store;
            }
            <T> T getSystemService(Class<T> c) { return c.cast(cm); }
            static void command(String name,long value) {
                assert name.equals("network");
                snapshot=value;
                ++count;
            }
        }
        public class ConnectionsTest {
            static long epoch() { return AeriActivity.snapshot >> 4; }
            static int flags() { return (int) AeriActivity.snapshot & 15; }
            public static void main(String[] args) {
                AeriActivity host=new AeriActivity();
                ConnectivityManager cm=host.cm;
                Connections c=new Connections(host);
                assert flags()==0;
                int seen=AeriActivity.count;
                c.resume();
                assert seen==AeriActivity.count;
                cm.active=new Network();
                cm.caps.bits=TRANSPORT_WIFI | NET_CAPABILITY_INTERNET;
                c.onAvailable(cm.active);
                assert !Route.updateAllowed(flags());
                c.onCapabilitiesChanged(cm.active,cm.caps);
                assert flags()==Route.WIFI && !Route.updateAllowed(flags());
                long wifi=epoch();
                cm.caps.bits|=NET_CAPABILITY_VALIDATED;
                c.onCapabilitiesChanged(cm.active,cm.caps);
                assert Route.updateAllowed(flags()) && epoch()==wifi;
                c.saver(true);
                assert flags()==(Route.WIFI|Route.VALID|Route.SAVER) && epoch()==wifi;
                Network before=cm.active;
                cm.active=new Network();
                cm.caps.bits=TRANSPORT_CELLULAR | NET_CAPABILITY_INTERNET | NET_CAPABILITY_VALIDATED;
                Network cell=cm.active;
                cm.active=before; // Simulate stale synchronous manager data.
                c.onAvailable(cell);
                assert !Route.updateAllowed(flags());
                c.onCapabilitiesChanged(cell,cm.caps);
                seen=AeriActivity.count;
                NetworkCapabilities late=new NetworkCapabilities();
                late.bits=TRANSPORT_WIFI | NET_CAPABILITY_INTERNET | NET_CAPABILITY_VALIDATED;
                c.onCapabilitiesChanged(before,late);
                c.onLost(before);
                assert seen==AeriActivity.count;
                cm.active=cell;
                assert epoch()>wifi && flags()==(Route.CELL|Route.VALID|Route.SAVER);
                assert !Route.updateAllowed(flags());
                c.close();
                c=new Connections(host);
                assert flags()==(Route.CELL|Route.VALID|Route.SAVER);
                c.saver(false);
                c.close();
                c=new Connections(host);
                assert flags()==(Route.CELL|Route.VALID);
                before=cm.active;
                cm.active=null;
                c.onLost(before);
                assert flags()==0;
                c.close();
                seen=AeriActivity.count;
                cm.active=new Network();
                c.onAvailable(cm.active);
                assert AeriActivity.count==seen;
                System.out.println("Saver persistence and default network handover simulation OK");
            }
        }""",
}


def verify(compiler):
    folder = Path(__file__).resolve().parents[1] / "java/app/aerimusic/android"
    with TemporaryDirectory() as root:
        sources = [folder / "Connections.java", folder / "Route.java"]
        for name, body in stubs.items():
            path = Path(root) / (name + ".java")
            path.parent.mkdir(exist_ok=True, parents=True)
            package = name.rsplit("/", 1)[0].replace("/", ".")
            path.write_text(f"package {package};\n{body}")
            sources.append(path)
        sp.run(compiler + ["-d", root, *sources], check=True)
        sp.run(["java", "-ea", "-cp", root, "app.aerimusic.android.ConnectionsTest"], check=True)
