package com.c4.tvremote;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.hardware.ConsumerIrManager;
import android.net.wifi.WifiManager;
import android.opengl.GLES20;
import android.opengl.GLSurfaceView;
import android.opengl.GLUtils;
import android.os.Build;
import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.text.InputType;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.ArrayAdapter;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Spinner;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

public class MainActivity extends Activity implements GLSurfaceView.Renderer {

    static {
        System.loadLibrary("c4_remote");
    }

    private GLSurfaceView glView;
    private ConsumerIrManager irManager;
    private Vibrator vibrator;
    private WifiManager.MulticastLock multicastLock;

    private int texStatic = 0;
    private int texDyn = 0;
    private float density = 3.0f;

    // Reusable 1024x64 dynamic text slot rasterizer (zero GC per slot update)
    private Bitmap slotBmp;
    private Canvas slotCanvas;
    private Paint slotPaint;

    private final Runnable requestRenderTask = new Runnable() {
        @Override
        public void run() {
            if (glView != null) {
                glView.requestRender();
            }
        }
    };

    private native void nativeInit(String saveDir, boolean hasIr, int freqMin, int freqMax, float density, float topInset, float botInset);
    private native void nativeSetInsets(float topInset, float botInset);
    private native void nativeOnSurfaceCreated(int texStatic, int texDyn);
    private native void nativeOnSurfaceChanged(int width, int height);
    private native void nativeRegisterAtlas(int[] ids, float[] coords);
    private native boolean nativeOnDrawFrame();
    private native void nativeOnTouch(int action, float x, float y, int pointerCount);
    private native void nativeOnVolumeKey(boolean up);
    private native void nativeSubmitText(String text);
    private native void nativeSubmitPin(String pin);
    private native void nativeAddManualTv(String ip, int kindIdx, String name);

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        Window w = getWindow();
        w.addFlags(WindowManager.LayoutParams.FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS);
        w.setStatusBarColor(0xFF06080E);
        w.setNavigationBarColor(0xFF06080E);

        density = getResources().getDisplayMetrics().density;
        if (density < 1.0f) density = 1.0f;
        SslBridge.init(getFilesDir());

        boolean hasIr = false;
        int fMin = 30000;
        int fMax = 60000;
        try {
            irManager = (ConsumerIrManager) getSystemService(Context.CONSUMER_IR_SERVICE);
            if (irManager != null && irManager.hasIrEmitter()) {
                hasIr = true;
                ConsumerIrManager.CarrierFrequencyRange[] ranges = irManager.getCarrierFrequencies();
                if (ranges != null && ranges.length > 0) {
                    fMin = ranges[0].getMinFrequency();
                    fMax = ranges[0].getMaxFrequency();
                }
            }
        } catch (Throwable ignored) {}

        try {
            vibrator = (Vibrator) getSystemService(Context.VIBRATOR_SERVICE);
        } catch (Throwable ignored) {}

        try {
            WifiManager wm = (WifiManager) getApplicationContext().getSystemService(Context.WIFI_SERVICE);
            if (wm != null) {
                multicastLock = wm.createMulticastLock("C4TvRemoteScan");
                multicastLock.setReferenceCounted(false);
            }
        } catch (Throwable ignored) {}

        slotBmp = Bitmap.createBitmap(1024, 64, Bitmap.Config.ARGB_8888);
        slotCanvas = new Canvas(slotBmp);
        slotPaint = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG);
        slotPaint.setColor(Color.WHITE);
        slotPaint.setTextAlign(Paint.Align.LEFT);

        nativeInit(
            getFilesDir().getAbsolutePath(),
            hasIr,
            fMin,
            fMax,
            density,
            32f * density,
            24f * density
        );

        glView = new GLSurfaceView(this) {
            @Override
            public boolean onTouchEvent(final MotionEvent ev) {
                final int act = ev.getActionMasked();
                final float x = ev.getX();
                final float y = ev.getY();
                final int pc = ev.getPointerCount();
                queueEvent(new Runnable() {
                    @Override
                    public void run() {
                        nativeOnTouch(act, x, y, pc);
                    }
                });
                requestRender();
                return true;
            }
        };
        glView.setEGLContextClientVersion(3);
        glView.setEGLConfigChooser(8, 8, 8, 8, 0, 0);
        glView.setRenderer(this);
        glView.setRenderMode(GLSurfaceView.RENDERMODE_WHEN_DIRTY);

        glView.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
            @Override
            public WindowInsets onApplyWindowInsets(View v, WindowInsets insets) {
                final float top = insets.getSystemWindowInsetTop();
                final float bot = insets.getSystemWindowInsetBottom();
                glView.queueEvent(new Runnable() {
                    @Override
                    public void run() {
                        nativeSetInsets(top, bot);
                    }
                });
                glView.requestRender();
                return insets;
            }
        });

        setContentView(glView);
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (glView != null) {
            glView.onResume();
            glView.requestRender();
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (glView != null) {
            glView.onPause();
        }
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN) {
            final boolean up = (keyCode == KeyEvent.KEYCODE_VOLUME_UP);
            if (glView != null) {
                glView.queueEvent(new Runnable() {
                    @Override
                    public void run() {
                        nativeOnVolumeKey(up);
                    }
                });
                glView.requestRender();
            }
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    public void onSurfaceCreated(GL10 gl, EGLConfig config) {
        int[] tex = new int[2];
        GLES20.glGenTextures(2, tex, 0);
        texStatic = tex[0];
        texDyn = tex[1];

        AtlasBuilder.Result res = AtlasBuilder.buildStaticAtlas(texStatic, density);

        // Allocate empty 2048x2048 RGBA texture for 64 dynamic 1024x64 slots
        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, texDyn);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_LINEAR);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_LINEAR);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_S, GLES20.GL_CLAMP_TO_EDGE);
        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE);
        GLES20.glTexImage2D(GLES20.GL_TEXTURE_2D, 0, GLES20.GL_RGBA, 2048, 2048, 0, GLES20.GL_RGBA, GLES20.GL_UNSIGNED_BYTE, null);

        nativeOnSurfaceCreated(texStatic, texDyn);
        nativeRegisterAtlas(res.ids, res.coords);
    }

    @Override
    public void onSurfaceChanged(GL10 gl, int width, int height) {
        nativeOnSurfaceChanged(width, height);
    }

    @Override
    public void onDrawFrame(GL10 gl) {
        boolean animating = nativeOnDrawFrame();
        if (animating && glView != null) {
            glView.postOnAnimation(requestRenderTask);
        }
    }

    // ---- JNI Callbacks invoked from Rust ----

    public void jniTransmitIr(int freqHz, int[] pattern) {
        if (irManager == null || pattern == null || pattern.length == 0) return;
        try {
            irManager.transmit(freqHz, pattern);
        } catch (Throwable ignored) {}
    }

    public void jniHaptic(int style) {
        if (vibrator == null) return;
        try {
            long ms = style == 1 ? 18L : 10L;
            if (Build.VERSION.SDK_INT >= 26) {
                int amp = style == 1 ? 170 : 90;
                vibrator.vibrate(VibrationEffect.createOneShot(ms, amp));
            } else {
                vibrator.vibrate(ms);
            }
        } catch (Throwable ignored) {}
    }

    public void jniSetMulticast(boolean enable) {
        if (multicastLock == null) return;
        try {
            if (enable && !multicastLock.isHeld()) {
                multicastLock.acquire();
            } else if (!enable && multicastLock.isHeld()) {
                multicastLock.release();
            }
        } catch (Throwable ignored) {}
    }

    public void jniRequestRender() {
        if (glView != null) {
            glView.postOnAnimation(requestRenderTask);
        }
    }

    public int jniRasterTextSlot(int slot, String text, float pxSize, boolean bold) {
        if (slotBmp == null || text == null || text.isEmpty()) return 0;
        slotBmp.eraseColor(Color.TRANSPARENT);
        slotPaint.setTypeface(Typeface.create(Typeface.SANS_SERIF, bold ? Typeface.BOLD : Typeface.NORMAL));
        slotPaint.setTextSize(pxSize);
        Paint.FontMetrics fm = slotPaint.getFontMetrics();
        int w = Math.max(8, Math.min(1020, (int) Math.ceil(slotPaint.measureText(text)) + 6));
        int h = Math.max(12, Math.min(62, (int) Math.ceil(fm.descent - fm.ascent) + 4));
        slotCanvas.drawText(text, 3f, -fm.ascent + 2f, slotPaint);

        int col = slot % 2;
        int row = slot / 2;
        GLES20.glActiveTexture(GLES20.GL_TEXTURE1);
        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, texDyn);
        GLUtils.texSubImage2D(GLES20.GL_TEXTURE_2D, 0, col * 1024, row * 64, slotBmp);
        return (w << 16) | (h & 0xFFFF);
    }

    public void jniOpenDialog(final int kind) {
        runOnUiThread(new Runnable() {
            @Override
            public void run() {
                if (kind == 0) {
                    showTextDialog();
                } else if (kind == 1) {
                    showPinDialog();
                } else if (kind == 2) {
                    showManualIpDialog();
                }
            }
        });
    }

    private void showTextDialog() {
        final EditText et = new EditText(this);
        et.setHint("Nhập chữ gửi lên TV...");
        et.setSingleLine(true);
        new AlertDialog.Builder(this, AlertDialog.THEME_DEVICE_DEFAULT_DARK)
            .setTitle("Nhập phím lên Smart TV")
            .setView(et)
            .setPositiveButton("Gửi", new DialogInterface.OnClickListener() {
                @Override
                public void onClick(DialogInterface d, int w) {
                    final String txt = et.getText().toString();
                    glView.queueEvent(new Runnable() {
                        @Override public void run() { nativeSubmitText(txt); }
                    });
                    glView.requestRender();
                }
            })
            .setNegativeButton("Đóng", null)
            .show();
    }

    private void showPinDialog() {
        final EditText et = new EditText(this);
        et.setHint("Ví dụ: A1B2C3");
        et.setSingleLine(true);
        et.setInputType(InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS);
        new AlertDialog.Builder(this, AlertDialog.THEME_DEVICE_DEFAULT_DARK)
            .setTitle("Nhập mã PIN trên màn hình TV")
            .setMessage("Android / Google TV đang hiển thị mã gồm 6 ký tự trên màn hình.")
            .setView(et)
            .setPositiveButton("Ghép nối", new DialogInterface.OnClickListener() {
                @Override
                public void onClick(DialogInterface d, int w) {
                    final String pin = et.getText().toString().trim();
                    glView.queueEvent(new Runnable() {
                        @Override public void run() { nativeSubmitPin(pin); }
                    });
                    glView.requestRender();
                }
            })
            .setNegativeButton("Hủy", null)
            .show();
    }

    private void showManualIpDialog() {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        int p = Math.round(16f * density);
        box.setPadding(p, p / 2, p, 0);

        final EditText ipEt = new EditText(this);
        ipEt.setHint("Địa chỉ IP TV (vd: 192.168.1.50)");
        ipEt.setSingleLine(true);
        box.addView(ipEt);

        final EditText nameEt = new EditText(this);
        nameEt.setHint("Tên TV (tùy chọn)");
        nameEt.setSingleLine(true);
        box.addView(nameEt);

        final Spinner spin = new Spinner(this);
        String[] kinds = new String[] {
            "LG webOS (3000/3001)",
            "Samsung Tizen (8001/8002)",
            "Android / Google TV (6466)",
            "Toshiba / Hisense VIDAA (36669)",
            "Sony Bravia IP (80)",
            "Roku TV (8060)",
            "Philips JointSpace (1925)",
            "DLNA / UPnP"
        };
        ArrayAdapter<String> adapter = new ArrayAdapter<String>(this, android.R.layout.simple_spinner_item, kinds);
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        spin.setAdapter(adapter);
        box.addView(spin);

        new AlertDialog.Builder(this, AlertDialog.THEME_DEVICE_DEFAULT_DARK)
            .setTitle("Thêm Smart TV thủ công")
            .setView(box)
            .setPositiveButton("Kết nối", new DialogInterface.OnClickListener() {
                @Override
                public void onClick(DialogInterface d, int w) {
                    final String ip = ipEt.getText().toString().trim();
                    final String nm = nameEt.getText().toString().trim();
                    final int kindIdx = spin.getSelectedItemPosition();
                    glView.queueEvent(new Runnable() {
                        @Override public void run() { nativeAddManualTv(ip, kindIdx, nm); }
                    });
                    glView.requestRender();
                }
            })
            .setNegativeButton("Hủy", null)
            .show();
    }

    public long jniTlsConnect(String host, int port, int timeoutMs) {
        return SslBridge.connect(host, port, timeoutMs);
    }

    public boolean jniTlsWrite(long handle, byte[] data) {
        return SslBridge.write(handle, data);
    }

    public int jniTlsRead(long handle, byte[] buf) {
        return SslBridge.read(handle, buf);
    }

    public void jniTlsSetTimeout(long handle, int ms) {
        SslBridge.setTimeout(handle, ms);
    }

    public void jniTlsClose(long handle) {
        SslBridge.close(handle);
    }

    public byte[] jniComputeAtvSecret(long handle, String pinHex) {
        return SslBridge.computeAtvSecret(handle, pinHex);
    }
}
