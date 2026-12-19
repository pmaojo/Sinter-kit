//! Fuente Java de la vista del panel: letterbox, toques a Rust y
//! repintado solo cuando la display list cambia (gesto o VU).

pub(super) const PANEL_VIEW_JAVA: &str = r#"package com.sinterkit.app;

import android.content.Context;
import android.graphics.Canvas;
import android.view.Choreographer;
import android.view.MotionEvent;
import android.view.View;

/** Panel táctil: dibuja la display list del SDK y reenvía toques. */
final class PanelView extends View implements Choreographer.FrameCallback {
    private final long handle;
    private final float[] panel = new float[2];
    private byte[] display;
    private float scale = 1f;
    private float offsetX;
    private float offsetY;
    private long lastFrameNs;

    PanelView(Context context, long handle) {
        super(context);
        this.handle = handle;
        Native.panelSize(handle, panel);
        setBackgroundColor(0xFF141414);
    }

    @Override
    protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        lastFrameNs = 0;
        Choreographer.getInstance().postFrameCallback(this);
    }

    @Override
    protected void onDetachedFromWindow() {
        Choreographer.getInstance().removeFrameCallback(this);
        super.onDetachedFromWindow();
    }

    /** Tick de frame: agujas VU y gesto; en reposo no se repinta. */
    @Override
    public void doFrame(long frameTimeNs) {
        float dt = lastFrameNs == 0 ? 0.016f
                : Math.min(0.05f, (frameTimeNs - lastFrameNs) / 1e9f);
        lastFrameNs = frameTimeNs;
        byte[] next = Native.display(handle, dt);
        if (next != null) {
            display = next;
            invalidate();
        }
        Choreographer.getInstance().postFrameCallback(this);
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldW, int oldH) {
        super.onSizeChanged(w, h, oldW, oldH);
        if (panel[0] > 0 && panel[1] > 0) {
            scale = Math.min(w / panel[0], h / panel[1]);
            offsetX = (w - panel[0] * scale) / 2f;
            offsetY = (h - panel[1] * scale) / 2f;
        }
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        if (display == null) display = Native.display(handle, 0.016f);
        if (display != null) {
            DisplayDecoder.draw(canvas, display, scale, offsetX, offsetY);
        }
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        float x = (event.getX() - offsetX) / scale;
        float y = (event.getY() - offsetY) / scale;
        int action;
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                action = 0;
                break;
            case MotionEvent.ACTION_MOVE:
                action = 1;
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_CANCEL:
                action = 2;
                break;
            default:
                return false;
        }
        Native.pointer(handle, action, x, y, event.getEventTime());
        return true;
    }
}
"#;
