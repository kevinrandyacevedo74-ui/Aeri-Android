"""Run the production SAF bridge against a fake document provider, without network or media."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

stubs = {
    "android/net/Uri": """
        public class Uri {
            public String path;
            public static Uri parse(String s) { Uri u=new Uri(); u.path=s; return u; }
            public String getScheme() { return path.split(":")[0]; }
            public String toString() { return path; }
        }""",
    "android/content/Intent": """
        import android.net.Uri;
        public class Intent {
            public static final int FLAG_GRANT_READ_URI_PERMISSION=1, FLAG_GRANT_WRITE_URI_PERMISSION=2,
                FLAG_GRANT_PERSISTABLE_URI_PERMISSION=64, FLAG_GRANT_PREFIX_URI_PERMISSION=128;
            public static final String ACTION_OPEN_DOCUMENT_TREE="tree", ACTION_VIEW="open";
            int bits; public String action; public Uri uri;
            public Intent(String action) { this.action=action; }
            public int getFlags(){ return bits; }
            public Uri getData(){ return uri; }
            public Intent addFlags(int f){ bits |= f; return this; }
            public Intent putExtra(String key, Uri v){ return this; }
            public Intent setDataAndType(Uri u,String t){ return this; }
        }""",
    "android/content/SharedPreferences": """
        public class SharedPreferences extends java.util.HashMap<String,String> {
            private static final long serialVersionUID=1;
            public String getString(String k, String d) { return getOrDefault(k,d); }
            public SharedPreferences edit(){ return this; }
            public SharedPreferences putString(String k,String v){ put(k,v); return this; }
            public boolean commit(){ return true; }
        }""",
    "android/database/Cursor": """
        public class Cursor implements AutoCloseable {
            public boolean moveToFirst(){ return true; }
            public int getInt(int column){return 8;}
            public void close(){}
        }""",
    "android/os/ParcelFileDescriptor": """
        public class ParcelFileDescriptor implements AutoCloseable {
            public int detachFd(){ return 34; }
            public void close(){}
        }""",
    "android/content/ContentResolver": """
        import android.net.Uri;
        import java.io.*;
        public class ContentResolver {
            public boolean revoked, full;
            public int grants, deletes;
            public ByteArrayOutputStream data;
            public android.database.Cursor query(Uri u, String[] columns, String a, String[] b, String c){
                if (revoked) throw new SecurityException();
                return new android.database.Cursor();
            }
            public void takePersistableUriPermission(Uri u,int f){assert f==3; ++grants;}
            public OutputStream openOutputStream(Uri u,String mode) throws IOException {
                if (full) throw new IOException();
                return data=new ByteArrayOutputStream();
            }
            public android.os.ParcelFileDescriptor openFileDescriptor(Uri u,String mode){
                return new android.os.ParcelFileDescriptor();
            }
        }""",
    "android/provider/DocumentsContract": """
        import android.net.Uri;
        import android.content.ContentResolver;
        public class DocumentsContract {
            public static final String EXTRA_INITIAL_URI="start";
            public static class Document {
                public static final String COLUMN_FLAGS="flags", COLUMN_DOCUMENT_ID="id", MIME_TYPE_DIR="dir";
                public static final int FLAG_DIR_SUPPORTS_CREATE=8;
            }
            public static boolean isTreeUri(Uri u){return u.path.contains("/tree/");}
            public static String getTreeDocumentId(Uri u){return u.path.substring(u.path.lastIndexOf('/')+1);}
            public static Uri buildDocumentUriUsingTree(Uri u,String id){return u;}
            public static Uri createDocument(ContentResolver c, Uri u, String mime, String name) {
                assert mime.equals("audio/mp4") && name.equals("Canción.m4a");
                return Uri.parse(u.path + "/" + name);
            }
            public static boolean deleteDocument(ContentResolver c, Uri u){ ++c.deletes; return true; }
        }""",
    "android/app/Activity": "public class Activity { public static int RESULT_OK=-1, RESULT_CANCELED=0; }",
    "android/R": "public class R { public static class string { public static int cancel; } }",
    "android/app/AlertDialog": """
        public class AlertDialog {
            public interface Click {void call(Object d,int i);}
            public interface Dismiss {void call(Object d);}
            public static class Builder {
                Click positive;
                public Builder(Object host){}
                public Builder setTitle(int i){return this;}
                public Builder setMessage(String s){return this;}
                public Builder setPositiveButton(int i,Click cb){positive=cb; return this;}
                public Builder setNegativeButton(int i,Click cb){return this;}
                public Builder setOnDismissListener(Dismiss cb){return this;}
                public void show(){positive.call(null,0);}
            }
        }""",
    "android/widget/Toast": """
        public class Toast {
            public static final int LENGTH_LONG=1, LENGTH_SHORT=0;
            public static Toast makeText(Object host,int text,int length){return new Toast();}
            public void show(){}
        }""",
    "app/aerimusic/android/MusicTest": """
        import android.content.*;
        import android.net.Uri;
        import java.io.*;
        import java.nio.file.Files;
        class R {static class string {static int mobile_download, download_question, download, folder_error, offline;}}
        class Connections {long state=28; long snapshot(){return state;}}
        class AeriActivity {
            SharedPreferences prefs=new SharedPreferences();
            ContentResolver storage=new ContentResolver();
            MusicTree tree;
            int flags=3, picks;
            String folder="content://test/tree/Música";
            SharedPreferences getSharedPreferences(String key,int mode){return prefs;}
            ContentResolver getContentResolver(){return storage;}
            void runOnUiThread(Runnable r){r.run();}
            boolean isDestroyed(){return false;}
            boolean isFinishing(){return false;}
            String getString(int i,String title){return title;}
            void startActivity(Intent i){}
            void startActivityForResult(Intent i,int code) {
                ++picks;
                assert i.action.equals("tree") && (i.getFlags() & 67)==67;
                if (folder==null) {tree.cancel(); return;}
                Intent data=new Intent("result").addFlags(flags);
                data.uri=Uri.parse(folder);
                tree.finish(code,-1,data);
            }
        }
        public class MusicTest {
            public static void main(String[] args) throws Exception {
                AeriActivity a=new AeriActivity(); Connections c=new Connections();
                MusicTree t=a.tree=new MusicTree(a);
                a.flags=1;
                assert !t.choose(false) && t.label().isEmpty();
                a.flags=3;
                assert t.permit("list",c).equals("0") && t.label().equals("Música");
                assert a.storage.grants==1;
                t=a.tree=new MusicTree(a);
                c.state=37;
                assert t.permit("track",c).equals("2") && a.picks==2;
                a.folder=null;
                assert !t.choose(true) && t.label().equals("Música");
                File part=new File(args[0],"Canción.m4a.part");
                byte[] data=new byte[131085]; data[131084]=55;
                Files.write(part.toPath(), data);
                String uri=t.store(part);
                assert uri.equals("content://test/tree/Música/Canción.m4a");
                assert java.util.Arrays.equals(data,a.storage.data.toByteArray());
                assert t.exists(uri) && t.open(uri).equals("34");
                a.storage.full=true;
                try {t.store(part); throw new AssertionError();} catch(IOException expected) {}
                assert a.storage.deletes==1;
                a.storage.revoked=true;
                assert !t.exists(uri) && t.permit("song",c).isEmpty();
                a.storage.revoked=false;
                a.folder="content://test/tree/SD"; assert t.choose(true);
                assert t.label().equals("SD") && a.storage.grants==2;
                System.out.println("Document tree grant, restart, consent, cancel, copy, rollback and reselection OK");
            }
        }""",
}


def verify(compiler):
    folder = Path(__file__).resolve().parents[1] / "java/app/aerimusic/android"
    code = (folder / "Documents.java").read_text()
    copy = code[code.index("    static void copy("):code.index("    void finish(")]
    stubs["app/aerimusic/android/Documents"] = "import java.io.*; class Documents {" + copy + "}"
    with TemporaryDirectory() as root:
        sources = [folder / name for name in ("MusicTree.java", "Folder.java", "Route.java")]
        for name, body in stubs.items():
            path = Path(root) / (name + ".java")
            path.parent.mkdir(exist_ok=True, parents=True)
            package = name.rsplit("/", 1)[0].replace("/", ".")
            path.write_text(f"package {package};\n{body}")
            sources.append(path)
        subprocess.run(compiler + ["-d", root, *sources], check=True)
        subprocess.run(["java", "-ea", "-cp", root, "app.aerimusic.android.MusicTest", root], check=True)
