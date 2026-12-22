package app.aerimusic.android;

import java.io.*;

final class Folder {
    static File resolve(File root, String text) throws IOException {
        String path = text.trim();
        if (path.isEmpty() || path.length() > 240 || path.contains("\\") || path.indexOf(0) >= 0)
            throw new IOException();
        for (String part : path.split("/", -1))
            if (part.isEmpty() || part.equals(".") || part.equals("..")) throw new IOException();
        File dir = new File(root, path).getCanonicalFile();
        if (!dir.getPath().startsWith(root.getCanonicalPath() + "/")) throw new IOException();
        return dir;
    }
}
