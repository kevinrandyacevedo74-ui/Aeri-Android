package app.aerimusic.android;

import android.graphics.ImageFormat;
import android.graphics.Rect;
import android.media.*;
import android.os.Build;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.util.Locale;

// All methods run on one native video worker. Audio remains the playback clock.
// Keep the output Image alive while Rust reads the planes, until the next input.
final class Avc {
    private final MediaCodec codec;
    private final MediaCodec.BufferInfo info = new MediaCodec.BufferInfo();
    private int held = -1, outstanding;
    private Image image;
    final int[] layout = new int[10];
    ByteBuffer y, u, v;

    static Avc open(int width, int height, byte[] params) throws IOException {
        int split = 0;
        for (int i = 4; i + 4 < params.length; i++) {
            if (params[i] == 0 && params[i+1] == 0 && params[i+2] == 0 && params[i+3] == 1
                    && (params[i+4] & 31) == 8) { split = i; break; }
        }
        if (split == 0 || width < 1 || height < 1) return null;
        MediaFormat fmt = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, width, height);
        fmt.setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible);
        String name = new MediaCodecList(MediaCodecList.REGULAR_CODECS).findDecoderForFormat(fmt);
        if (name == null) return null;
        String lower = name.toLowerCase(Locale.ROOT);
        if (lower.startsWith("omx.google.") || lower.startsWith("c2.android.")) return null;
        fmt.setByteBuffer("csd-0", ByteBuffer.wrap(params, 0, split).slice());
        fmt.setByteBuffer("csd-1", ByteBuffer.wrap(params, split, params.length - split).slice());
        MediaCodec codec = MediaCodec.createByCodecName(name);
        try {
            if (Build.VERSION.SDK_INT >= 29 && !codec.getCodecInfo().isHardwareAccelerated()) {
                codec.release();
                return null;
            }
            codec.configure(fmt, null, null, 0);
            codec.start();
            return new Avc(codec);
        } catch (RuntimeException failure) {
            codec.release();
            throw failure;
        }
    }

    private Avc(MediaCodec codec) { this.codec = codec; }

    private void releaseFrame() {
        y = u = v = null;
        if (image != null) { image.close(); image = null; }
        if (held >= 0) { codec.releaseOutputBuffer(held, false); held = -1; }
    }

    @SuppressWarnings("deprecation")
    private int output(long waitUs) {
        int slot;
        do {
            slot = codec.dequeueOutputBuffer(info, waitUs);
        } while (slot == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED || slot == MediaCodec.INFO_OUTPUT_BUFFERS_CHANGED);
        return slot;
    }

    long decode(byte[] packet, long pts) {
        releaseFrame();
        int input = codec.dequeueInputBuffer(0);
        if (input < 0) {
            held = output(5000);
            input = codec.dequeueInputBuffer(30000);
        }
        if (input < 0 || outstanding > 32) throw new IllegalStateException("AVC queue stalled");
        ByteBuffer buf = codec.getInputBuffer(input);
        buf.clear();
        buf.put(packet);
        codec.queueInputBuffer(input, 0, packet.length, pts, 0);
        outstanding++;
        if (held < 0) held = output(outstanding > 5 ? 4000 : 0);
        if (held < 0) return Long.MIN_VALUE;
        outstanding--;
        image = codec.getOutputImage(held);
        if (image == null || image.getFormat() != ImageFormat.YUV_420_888)
            throw new IllegalStateException("AVC output is not flexible YUV");
        Rect crop = image.getCropRect();
        layout[0] = crop.width();
        layout[1] = crop.height();
        layout[2] = crop.left;
        layout[3] = crop.top;
        Image.Plane[] p = image.getPlanes();
        for (int i = 0; i < 3; i++) {
            layout[4+i] = p[i].getRowStride();
            layout[7+i] = p[i].getPixelStride();
        }
        y = p[0].getBuffer().slice();
        u = p[1].getBuffer().slice();
        v = p[2].getBuffer().slice();
        return info.presentationTimeUs;
    }

    void close() {
        try { releaseFrame(); } finally { codec.release(); }
    }
}
