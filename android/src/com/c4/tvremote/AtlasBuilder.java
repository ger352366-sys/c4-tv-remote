package com.c4.tvremote;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.opengl.GLES20;
import android.opengl.GLUtils;
import java.util.ArrayList;
import java.util.List;

public class AtlasBuilder {

    public static class Result {
        public int[] ids;
        public float[] coords;
    }

    private static final int ATLAS_W = 2048;
    private static final int ATLAS_H = 2048;

    private static class PackState {
        int x = 4;
        int y = 4;
        int rowH = 0;
        final List<Integer> ids = new ArrayList<Integer>();
        final List<Float> coords = new ArrayList<Float>();
        final Canvas canvas;
        final Paint iconStroke = new Paint(Paint.ANTI_ALIAS_FLAG);
        final Paint iconFill = new Paint(Paint.ANTI_ALIAS_FLAG);
        final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG);
        final float density;

        PackState(Canvas c, float d) {
            this.canvas = c;
            this.density = d;
            iconStroke.setColor(Color.WHITE);
            iconStroke.setStyle(Paint.Style.STROKE);
            iconStroke.setStrokeCap(Paint.Cap.ROUND);
            iconStroke.setStrokeJoin(Paint.Join.ROUND);

            iconFill.setColor(Color.WHITE);
            iconFill.setStyle(Paint.Style.FILL);

            textPaint.setColor(Color.WHITE);
            textPaint.setTextAlign(Paint.Align.LEFT);
        }

        void reserve(int id, int w, int h, float drawW, float drawH) {
            if (x + w + 4 >= ATLAS_W) {
                x = 4;
                y += rowH + 6;
                rowH = 0;
            }
            if (h > rowH) rowH = h;
            ids.add(id);
            coords.add(x / (float) ATLAS_W);
            coords.add(y / (float) ATLAS_H);
            coords.add((x + w) / (float) ATLAS_W);
            coords.add((y + h) / (float) ATLAS_H);
            coords.add(drawW);
            coords.add(drawH);
        }

        void advance(int w) {
            x += w + 6;
        }
    }

    public static Result buildStaticAtlas(int texId, float density) {
        Bitmap bmp = Bitmap.createBitmap(ATLAS_W, ATLAS_H, Bitmap.Config.ARGB_8888);
        bmp.eraseColor(Color.TRANSPARENT);
        Canvas canvas = new Canvas(bmp);
        PackState st = new PackState(canvas, density);

        int iconPx = Math.max(64, Math.min(112, Math.round(36f * density)));
        for (int id = 0; id <= 33; id++) {
            drawIcon(st, id, iconPx);
        }

        // Static Vietnamese labels rasterized at exact physical pixels
        addLabel(st, 100, "ĐIỀU KHIỂN", 11.5f, true);
        addLabel(st, 101, "PHÍM SỐ", 11.5f, true);
        addLabel(st, 102, "SMART APPS", 11.5f, true);
        addLabel(st, 103, "THIẾT BỊ", 11.5f, true);
        addLabel(st, 104, "OK", 17.5f, true);
        addLabel(st, 105, "ÂM LƯỢNG", 10.5f, true);
        addLabel(st, 106, "KÊNH", 10.5f, true);
        addLabel(st, 107, "Quay lại", 13.0f, true);
        addLabel(st, 108, "Trang chủ", 13.0f, true);
        addLabel(st, 109, "Menu", 13.0f, true);
        addLabel(st, 110, "Nguồn vào", 13.0f, true);
        addLabel(st, 111, "D-Pad", 13.5f, true);
        addLabel(st, 112, "Touchpad", 13.5f, true);
        addLabel(st, 113, "Gõ chữ", 13.0f, true);
        addLabel(st, 114, "Tắt tiếng", 13.0f, true);
        addLabel(st, 115, "Cài đặt TV", 14.5f, true);
        addLabel(st, 116, "Thông tin", 13.0f, true);
        addLabel(st, 117, "Thoát", 13.0f, true);
        addLabel(st, 118, "Quét Wi-Fi", 12.5f, true);
        addLabel(st, 119, "Đang quét...", 12.5f, true);
        addLabel(st, 120, "Dò TV thường", 12.5f, true);
        addLabel(st, 121, "Nhập IP", 12.5f, true);
        addLabel(st, 122, "SMART TV TRÊN MẠNG LAN", 11.5f, true);
        addLabel(st, 123, "TV THƯỜNG • HỒNG NGOẠI (IR)", 11.5f, true);
        addLabel(st, 124, "CHẠM DI CHUYỂN • NHẤN CHỌN OK", 12.0f, true);
        addLabel(st, 125, "CHẠM 2 NGÓN ĐỂ QUAY LẠI", 11.0f, false);
        addLabel(st, 126, "ỨNG DỤNG TRÊN TV", 11.5f, true);
        addLabel(st, 127, "ĐIỀU KHIỂN MEDIA", 11.5f, true);
        addLabel(st, 128, "CỔNG KẾT NỐI NHANH", 11.5f, true);
        addLabel(st, 129, "PHÍM CHỨC NĂNG MÀU", 11.5f, true);
        addLabel(st, 130, "YouTube", 15.0f, true);
        addLabel(st, 131, "Netflix", 15.0f, true);
        addLabel(st, 132, "Prime Video", 15.0f, true);
        addLabel(st, 133, "Trình duyệt", 15.0f, true);
        addLabel(st, 134, "Spotify", 15.0f, true);
        addLabel(st, 135, "Gõ chữ trực tiếp lên TV", 15.0f, true);
        addLabel(st, 136, "Xóa", 13.0f, true);
        addLabel(st, 137, "Kết nối", 13.0f, true);
        addLabel(st, 138, "Bật WoL", 12.5f, true);
        addLabel(st, 139, "Thử Nguồn", 14.5f, true);
        addLabel(st, 140, "TV có phản hồi — Lưu lại", 14.5f, true);
        addLabel(st, 141, "Thử mã kế", 13.5f, true);
        addLabel(st, 142, "Hủy", 13.5f, true);
        for (int d = 0; d <= 9; d++) {
            addLabel(st, 143 + d, String.valueOf(d), 22.0f, true);
        }
        addLabel(st, 153, "HDMI 1", 13.5f, true);
        addLabel(st, 154, "HDMI 2", 13.5f, true);
        addLabel(st, 155, "HDMI 3", 13.5f, true);
        addLabel(st, 156, "AV / TV", 13.5f, true);
        addLabel(st, 157, "IR", 11.5f, true);
        addLabel(st, 158, "Wi-Fi", 11.5f, true);
        addLabel(st, 159, "Đang dùng", 12.5f, true);

        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, texId);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_LINEAR);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_LINEAR);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_S, GLES20.GL_CLAMP_TO_EDGE);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE);
        GLUtils.texImage2D(GLES20.GL_TEXTURE_2D, 0, bmp, 0);
        bmp.recycle();

        Result res = new Result();
        res.ids = new int[st.ids.size()];
        for (int i = 0; i < st.ids.size(); i++) res.ids[i] = st.ids.get(i);
        res.coords = new float[st.coords.size()];
        for (int i = 0; i < st.coords.size(); i++) res.coords[i] = st.coords.get(i);
        return res;
    }

    private static void addLabel(PackState st, int id, String text, float sp, boolean bold) {
        st.textPaint.setTypeface(bold ? Typeface.create(Typeface.SANS_SERIF, Typeface.BOLD)
                                      : Typeface.create(Typeface.SANS_SERIF, Typeface.NORMAL));
        st.textPaint.setTextSize(sp * st.density);
        Paint.FontMetrics fm = st.textPaint.getFontMetrics();
        int w = Math.max(8, (int) Math.ceil(st.textPaint.measureText(text)) + 6);
        int h = Math.max(12, (int) Math.ceil(fm.descent - fm.ascent) + 4);
        st.reserve(id, w, h, (float) w, (float) h);
        st.canvas.drawText(text, st.x + 3f, st.y - fm.ascent + 2f, st.textPaint);
        st.advance(w);
    }

    private static void drawIcon(PackState st, int id, int sz) {
        st.reserve(id, sz, sz, (float) sz, (float) sz);
        float ox = st.x;
        float oy = st.y;
        float s = sz;
        float cx = ox + s * 0.5f;
        float cy = oy + s * 0.5f;
        float r = s * 0.34f;
        st.iconStroke.setStrokeWidth(Math.max(3.0f, s * 0.085f));
        Canvas c = st.canvas;

        switch (id) {
            case 0: { // Power
                RectF arc = new RectF(cx - r, cy - r, cx + r, cy + r);
                c.drawArc(arc, -55f, 290f, false, st.iconStroke);
                c.drawLine(cx, cy - r * 1.15f, cx, cy - r * 0.1f, st.iconStroke);
                break;
            }
            case 1: { // Mute
                Path p = new Path();
                p.moveTo(cx - r * 0.85f, cy - r * 0.3f);
                p.lineTo(cx - r * 0.35f, cy - r * 0.3f);
                p.lineTo(cx + r * 0.15f, cy - r * 0.78f);
                p.lineTo(cx + r * 0.15f, cy + r * 0.78f);
                p.lineTo(cx - r * 0.35f, cy + r * 0.3f);
                p.lineTo(cx - r * 0.85f, cy + r * 0.3f);
                p.close();
                c.drawPath(p, st.iconStroke);
                c.drawLine(cx + r * 0.42f, cy - r * 0.32f, cx + r * 0.92f, cy + r * 0.32f, st.iconStroke);
                c.drawLine(cx + r * 0.92f, cy - r * 0.32f, cx + r * 0.42f, cy + r * 0.32f, st.iconStroke);
                break;
            }
            case 2: { // Home
                Path p = new Path();
                p.moveTo(cx - r * 0.9f, cy - r * 0.05f);
                p.lineTo(cx, cy - r * 0.88f);
                p.lineTo(cx + r * 0.9f, cy - r * 0.05f);
                p.lineTo(cx + r * 0.65f, cy - r * 0.05f);
                p.lineTo(cx + r * 0.65f, cy + r * 0.8f);
                p.lineTo(cx - r * 0.65f, cy + r * 0.8f);
                p.lineTo(cx - r * 0.65f, cy - r * 0.05f);
                p.close();
                c.drawPath(p, st.iconStroke);
                break;
            }
            case 3: { // Back arrow
                c.drawLine(cx - r * 0.7f, cy, cx + r * 0.8f, cy, st.iconStroke);
                c.drawLine(cx - r * 0.7f, cy, cx - r * 0.1f, cy - r * 0.58f, st.iconStroke);
                c.drawLine(cx - r * 0.7f, cy, cx - r * 0.1f, cy + r * 0.58f, st.iconStroke);
                break;
            }
            case 4: { // Menu 3 bars
                c.drawLine(cx - r * 0.75f, cy - r * 0.5f, cx + r * 0.75f, cy - r * 0.5f, st.iconStroke);
                c.drawLine(cx - r * 0.75f, cy, cx + r * 0.75f, cy, st.iconStroke);
                c.drawLine(cx - r * 0.75f, cy + r * 0.5f, cx + r * 0.75f, cy + r * 0.5f, st.iconStroke);
                break;
            }
            case 5: { // Source HDMI box + arrow
                c.drawRoundRect(new RectF(cx - r * 0.65f, cy - r * 0.65f, cx + r * 0.85f, cy + r * 0.65f), r * 0.25f, r * 0.25f, st.iconStroke);
                c.drawLine(cx - r * 1.0f, cy, cx + r * 0.25f, cy, st.iconStroke);
                c.drawLine(cx + r * 0.25f, cy, cx - r * 0.1f, cy - r * 0.35f, st.iconStroke);
                c.drawLine(cx + r * 0.25f, cy, cx - r * 0.1f, cy + r * 0.35f, st.iconStroke);
                break;
            }
            case 6: { // Wifi waves
                c.drawCircle(cx, cy + r * 0.62f, r * 0.14f, st.iconFill);
                c.drawArc(new RectF(cx - r * 0.48f, cy + r * 0.14f, cx + r * 0.48f, cy + r * 1.1f), -135f, 90f, false, st.iconStroke);
                c.drawArc(new RectF(cx - r * 0.92f, cy - r * 0.30f, cx + r * 0.92f, cy + r * 1.54f), -135f, 90f, false, st.iconStroke);
                break;
            }
            case 7: // IR waves
            case 8: { // Radar
                c.drawCircle(cx, cy + r * 0.45f, r * 0.2f, st.iconFill);
                c.drawArc(new RectF(cx - r * 0.55f, cy - r * 0.1f, cx + r * 0.55f, cy + r * 1.0f), -145f, 110f, false, st.iconStroke);
                c.drawArc(new RectF(cx - r * 0.95f, cy - r * 0.55f, cx + r * 0.95f, cy + r * 1.35f), -145f, 110f, false, st.iconStroke);
                break;
            }
            case 9: { // Touchpad
                c.drawRoundRect(new RectF(cx - r * 0.85f, cy - r * 0.68f, cx + r * 0.85f, cy + r * 0.68f), r * 0.24f, r * 0.24f, st.iconStroke);
                c.drawCircle(cx, cy, r * 0.22f, st.iconStroke);
                break;
            }
            case 10: { // D-Pad
                c.drawCircle(cx, cy, r * 0.85f, st.iconStroke);
                c.drawCircle(cx, cy, r * 0.26f, st.iconFill);
                break;
            }
            case 11: { // Keyboard
                c.drawRoundRect(new RectF(cx - r * 0.95f, cy - r * 0.58f, cx + r * 0.95f, cy + r * 0.58f), r * 0.2f, r * 0.2f, st.iconStroke);
                c.drawLine(cx - r * 0.5f, cy + r * 0.25f, cx + r * 0.5f, cy + r * 0.25f, st.iconStroke);
                c.drawCircle(cx - r * 0.5f, cy - r * 0.15f, r * 0.08f, st.iconFill);
                c.drawCircle(cx, cy - r * 0.15f, r * 0.08f, st.iconFill);
                c.drawCircle(cx + r * 0.5f, cy - r * 0.15f, r * 0.08f, st.iconFill);
                break;
            }
            case 12: { // Numpad 3x3 dots
                for (int gy = -1; gy <= 1; gy++) {
                    for (int gx = -1; gx <= 1; gx++) {
                        c.drawCircle(cx + gx * r * 0.54f, cy + gy * r * 0.54f, r * 0.15f, st.iconFill);
                    }
                }
                break;
            }
            case 13: { // Apps 2x2 rounded squares
                float d = r * 0.44f;
                float g = r * 0.46f;
                c.drawRoundRect(new RectF(cx - g - d * 0.6f, cy - g - d * 0.6f, cx - g + d * 0.8f, cy - g + d * 0.8f), r * 0.15f, r * 0.15f, st.iconStroke);
                c.drawRoundRect(new RectF(cx + g - d * 0.8f, cy - g - d * 0.6f, cx + g + d * 0.6f, cy - g + d * 0.8f), r * 0.15f, r * 0.15f, st.iconStroke);
                c.drawRoundRect(new RectF(cx - g - d * 0.6f, cy + g - d * 0.8f, cx - g + d * 0.8f, cy + g + d * 0.6f), r * 0.15f, r * 0.15f, st.iconStroke);
                c.drawRoundRect(new RectF(cx + g - d * 0.8f, cy + g - d * 0.8f, cx + g + d * 0.6f, cy + g + d * 0.6f), r * 0.15f, r * 0.15f, st.iconStroke);
                break;
            }
            case 14:
            case 30: { // TV
                c.drawRoundRect(new RectF(cx - r * 0.92f, cy - r * 0.62f, cx + r * 0.92f, cy + r * 0.48f), r * 0.2f, r * 0.2f, st.iconStroke);
                c.drawLine(cx - r * 0.45f, cy + r * 0.78f, cx + r * 0.45f, cy + r * 0.78f, st.iconStroke);
                c.drawLine(cx, cy + r * 0.48f, cx, cy + r * 0.78f, st.iconStroke);
                break;
            }
            case 15: { // Remote capsule
                c.drawRoundRect(new RectF(cx - r * 0.48f, cy - r * 0.9f, cx + r * 0.48f, cy + r * 0.9f), r * 0.45f, r * 0.45f, st.iconStroke);
                c.drawCircle(cx, cy - r * 0.35f, r * 0.16f, st.iconFill);
                c.drawCircle(cx, cy + r * 0.35f, r * 0.13f, st.iconFill);
                break;
            }
            case 16: { // Play
                Path p = new Path();
                p.moveTo(cx - r * 0.45f, cy - r * 0.65f);
                p.lineTo(cx + r * 0.72f, cy);
                p.lineTo(cx - r * 0.45f, cy + r * 0.65f);
                p.close();
                c.drawPath(p, st.iconFill);
                break;
            }
            case 17: { // Pause
                c.drawRoundRect(new RectF(cx - r * 0.52f, cy - r * 0.62f, cx - r * 0.15f, cy + r * 0.62f), 4f, 4f, st.iconFill);
                c.drawRoundRect(new RectF(cx + r * 0.15f, cy - r * 0.62f, cx + r * 0.52f, cy + r * 0.62f), 4f, 4f, st.iconFill);
                break;
            }
            case 18: { // Stop
                c.drawRoundRect(new RectF(cx - r * 0.58f, cy - r * 0.58f, cx + r * 0.58f, cy + r * 0.58f), r * 0.14f, r * 0.14f, st.iconFill);
                break;
            }
            case 19: { // Rew
                Path p = new Path();
                p.moveTo(cx, cy - r * 0.55f); p.lineTo(cx - r * 0.75f, cy); p.lineTo(cx, cy + r * 0.55f); p.close();
                p.moveTo(cx + r * 0.7f, cy - r * 0.55f); p.lineTo(cx - r * 0.05f, cy); p.lineTo(cx + r * 0.7f, cy + r * 0.55f); p.close();
                c.drawPath(p, st.iconFill);
                break;
            }
            case 20: { // FF
                Path p = new Path();
                p.moveTo(cx - r * 0.7f, cy - r * 0.55f); p.lineTo(cx + r * 0.05f, cy); p.lineTo(cx - r * 0.7f, cy + r * 0.55f); p.close();
                p.moveTo(cx, cy - r * 0.55f); p.lineTo(cx + r * 0.75f, cy); p.lineTo(cx, cy + r * 0.55f); p.close();
                c.drawPath(p, st.iconFill);
                break;
            }
            case 21: { // Plus
                c.drawLine(cx - r * 0.68f, cy, cx + r * 0.68f, cy, st.iconStroke);
                c.drawLine(cx, cy - r * 0.68f, cx, cy + r * 0.68f, st.iconStroke);
                break;
            }
            case 22: { // Minus
                c.drawLine(cx - r * 0.68f, cy, cx + r * 0.68f, cy, st.iconStroke);
                break;
            }
            case 23: { // Chev Up
                c.drawLine(cx - r * 0.6f, cy + r * 0.25f, cx, cy - r * 0.38f, st.iconStroke);
                c.drawLine(cx + r * 0.6f, cy + r * 0.25f, cx, cy - r * 0.38f, st.iconStroke);
                break;
            }
            case 24: { // Chev Down
                c.drawLine(cx - r * 0.6f, cy - r * 0.25f, cx, cy + r * 0.38f, st.iconStroke);
                c.drawLine(cx + r * 0.6f, cy - r * 0.25f, cx, cy + r * 0.38f, st.iconStroke);
                break;
            }
            case 25: { // Chev Left
                c.drawLine(cx + r * 0.25f, cy - r * 0.6f, cx - r * 0.38f, cy, st.iconStroke);
                c.drawLine(cx + r * 0.25f, cy + r * 0.6f, cx - r * 0.38f, cy, st.iconStroke);
                break;
            }
            case 26: { // Chev Right
                c.drawLine(cx - r * 0.25f, cy - r * 0.6f, cx + r * 0.38f, cy, st.iconStroke);
                c.drawLine(cx - r * 0.25f, cy + r * 0.6f, cx + r * 0.38f, cy, st.iconStroke);
                break;
            }
            case 27: { // Info
                c.drawCircle(cx, cy, r * 0.85f, st.iconStroke);
                c.drawCircle(cx, cy - r * 0.35f, r * 0.10f, st.iconFill);
                c.drawLine(cx, cy - r * 0.05f, cx, cy + r * 0.45f, st.iconStroke);
                break;
            }
            case 28:
            case 32: { // Exit / Clear X
                c.drawLine(cx - r * 0.55f, cy - r * 0.55f, cx + r * 0.55f, cy + r * 0.55f, st.iconStroke);
                c.drawLine(cx + r * 0.55f, cy - r * 0.55f, cx - r * 0.55f, cy + r * 0.55f, st.iconStroke);
                break;
            }
            case 29: { // Settings gear
                c.drawCircle(cx, cy, r * 0.45f, st.iconStroke);
                for (int i = 0; i < 6; i++) {
                    double a = i * Math.PI / 3.0;
                    c.drawLine(
                        cx + (float) Math.cos(a) * r * 0.55f,
                        cy + (float) Math.sin(a) * r * 0.55f,
                        cx + (float) Math.cos(a) * r * 0.88f,
                        cy + (float) Math.sin(a) * r * 0.88f,
                        st.iconStroke
                    );
                }
                break;
            }
            case 31: { // Checkmark
                c.drawLine(cx - r * 0.65f, cy + r * 0.05f, cx - r * 0.15f, cy + r * 0.55f, st.iconStroke);
                c.drawLine(cx - r * 0.15f, cy + r * 0.55f, cx + r * 0.72f, cy - r * 0.45f, st.iconStroke);
                break;
            }
            case 33: { // Magic sparkle / Auto-match
                c.drawLine(cx, cy - r * 0.82f, cx, cy + r * 0.82f, st.iconStroke);
                c.drawLine(cx - r * 0.82f, cy, cx + r * 0.82f, cy, st.iconStroke);
                c.drawLine(cx - r * 0.45f, cy - r * 0.45f, cx + r * 0.45f, cy + r * 0.45f, st.iconStroke);
                c.drawLine(cx + r * 0.45f, cy - r * 0.45f, cx - r * 0.45f, cy + r * 0.45f, st.iconStroke);
                break;
            }
        }
        st.advance(sz);
    }
}
