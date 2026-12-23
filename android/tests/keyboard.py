"""Exercise the real Keyboard input connection against a minimal Android view."""
from pathlib import Path
import subprocess as sp
from tempfile import TemporaryDirectory

stubs = {
    "android/R": """
        public class R {
            public static class id {
                public static final int copy=1, cut=2, paste=3, pasteAsPlainText=4, selectAll=5;
            }
        }""",
    "android/content/ClipboardManager": """
        public class ClipboardManager {
            public ClipData getPrimaryClip() { return new ClipData(); }
        }""",
    "android/content/ClipData": """
        public class ClipData {
            public int getItemCount() { return 1; }
            public ClipData getItemAt(int i) { return this; }
            public CharSequence getText() { return "Canción"; }
        }""",
    "android/content/Context": """
        public class Context {
            public <T> T getSystemService(Class<T> service) {
                if (service == ClipboardManager.class) return service.cast(new ClipboardManager());
                return service.cast(new android.view.inputmethod.InputMethodManager());
            }
        }""",
    "android/text/InputType": """
        public class InputType {
            public static final int TYPE_CLASS_TEXT = 1, TYPE_TEXT_FLAG_NO_SUGGESTIONS = 524288;
        }""",
    "android/view/View": """
        import android.content.Context;
        import android.view.inputmethod.*;
        public abstract class View {
            private final Context context;
            private boolean focused;
            static public final int IMPORTANT_FOR_ACCESSIBILITY_NO = 2;
            public View(Context context) { this.context = context; }
            public Context getContext() { return context; }
            public void setFocusableInTouchMode(boolean enabled) {}
            public void setImportantForAccessibility(int level) {}
            public boolean hasFocus() { return focused; }
            public boolean requestFocus() { focused = true; return true; }
            public void clearFocus() { focused = false; }
            public Object getWindowToken() { return this; }
            public abstract boolean onCheckIsTextEditor();
            public abstract InputConnection onCreateInputConnection(EditorInfo info);
        }""",
    "android/view/KeyEvent": """
        public class KeyEvent {
            public static final int ACTION_DOWN=0, ACTION_UP=1, KEYCODE_ENTER=66,
                KEYCODE_NUMPAD_ENTER=160, KEYCODE_DEL=67, KEYCODE_FORWARD_DEL=112;
            private final int action, key;
            public KeyEvent(int action, int key) { this.action=action; this.key=key; }
            public int getKeyCode() { return key; }
            public int getAction() { return action; }
        }""",
    "android/view/inputmethod/InputMethodManager": """
        public class InputMethodManager {
            public void restartInput(Object view) {}
            public void showSoftInput(Object view, int flags) {}
            public void hideSoftInputFromWindow(Object token, int flags) {}
        }""",
    "android/view/inputmethod/EditorInfo": """
        public class EditorInfo {
            public int imeOptions, inputType;
            public static final int IME_ACTION_SEARCH=3, IME_ACTION_DONE=6,
                IME_FLAG_NO_EXTRACT_UI=268435456, IME_FLAG_NO_FULLSCREEN=33554432;
        }""",
    "android/view/inputmethod/InputConnection": """
        public interface InputConnection {
            boolean setComposingText(CharSequence text, int cursor);
            boolean finishComposingText();
            boolean commitText(CharSequence text, int cursor);
            boolean deleteSurroundingText(int before, int after);
            boolean sendKeyEvent(android.view.KeyEvent key);
            boolean performEditorAction(int action);
            boolean performContextMenuAction(int id);
        }""",
    "android/view/inputmethod/BaseInputConnection": """
        public abstract class BaseInputConnection implements InputConnection {
            public BaseInputConnection(Object view, boolean editor) {}
            public boolean performContextMenuAction(int id) { return false; }
            public boolean sendKeyEvent(android.view.KeyEvent key) { return false; }
        }""",
    "app/aerimusic/android/KeyboardTest": r"""
        import android.view.inputmethod.*;
        import android.view.KeyEvent;
        class AeriActivity {
            static String events = "";
            static void edit(int type, String value) { events += type + value + "|"; }
        }
        public class KeyboardTest {
            public static void main(String[] args) {
                Keyboard keyboard = new Keyboard(new android.content.Context());
                EditorInfo info = new EditorInfo();
                keyboard.show("search");
                InputConnection first = keyboard.onCreateInputConnection(info);
                assert info.imeOptions == (EditorInfo.IME_ACTION_SEARCH
                    | EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI);
                assert first.setComposingText("Ma", 1);
                assert first.setComposingText("Malu", 1);
                assert first.commitText("Maluma", 1);
                assert first.setComposingText(" Remix", 1);
                assert first.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                assert first.finishComposingText();
                assert AeriActivity.events.equals("1Ma|1Malu|2Maluma|1 Remix|2 Remix|4|");
                InputConnection next = keyboard.onCreateInputConnection(info);
                assert !first.commitText("stale", 1);
                AeriActivity.events = "";
                assert next.commitText("A", 1);
                assert next.sendKeyEvent(new KeyEvent(0, KeyEvent.KEYCODE_DEL));
                assert next.sendKeyEvent(new KeyEvent(0, KeyEvent.KEYCODE_ENTER));
                assert next.sendKeyEvent(new KeyEvent(1, KeyEvent.KEYCODE_ENTER));
                assert next.commitText("\n", 1);
                assert AeriActivity.events.equals("0A|3|4|4|");
                keyboard.show("0");
                assert !next.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                keyboard.show("1");
                keyboard.onCreateInputConnection(info);
                assert (info.imeOptions & 255) == EditorInfo.IME_ACTION_DONE;
                keyboard.show("playlist");
                InputConnection list = keyboard.onCreateInputConnection(info);
                assert (info.imeOptions & 255) == EditorInfo.IME_ACTION_SEARCH;
                AeriActivity.events = "";
                assert list.setComposingText("Àlbum", 1);
                keyboard.show("playlist");
                assert list.performContextMenuAction(android.R.id.selectAll);
                assert list.performContextMenuAction(android.R.id.copy);
                assert list.performContextMenuAction(android.R.id.cut);
                assert list.performContextMenuAction(android.R.id.paste);
                assert list.performEditorAction(EditorInfo.IME_ACTION_SEARCH);
                assert AeriActivity.events.equals("1Àlbum|2Àlbum|10|7|8|9Canción|4|");
                keyboard.show("0");
                assert !list.performContextMenuAction(android.R.id.paste);
                System.out.println("Keyboard simulation OK");
            }
        }"""
}


def verify(compiler):
    with TemporaryDirectory() as root:
        sources = [Path(__file__).resolve().parents[1] / "java/app/aerimusic/android/Keyboard.java"]
        for name, body in stubs.items():
            path = Path(root) / (name + ".java")
            path.parent.mkdir(exist_ok=True, parents=True)
            package = name.rsplit("/", 1)[0].replace("/", ".")
            path.write_text(f"package {package};\n{body}")
            sources.append(path)
        sp.run(compiler + ["-d", root, *sources], check=True)
        sp.run(["java", "-ea", "-cp", root, "app.aerimusic.android.KeyboardTest"], check=True)
