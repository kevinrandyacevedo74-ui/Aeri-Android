package app.aerimusic.android;

import java.io.*;

final class Folder {
    static String mime(String file) {
        if (file.endsWith(".m4a")) return "audio/mp4";
        if (file.endsWith(".opus") || file.endsWith(".ogg")) return "audio/ogg";
        if (file.endsWith(".mp3")) return "audio/mpeg";
        if (file.endsWith(".flac")) return "audio/flac";
        if (file.endsWith(".wav")) return "audio/wav";
        return "audio/webm";
    }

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
