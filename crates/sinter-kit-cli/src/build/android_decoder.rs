//! Fuente Java del decodificador de display list a Canvas.
//! Espejo del codificador Rust `android/encode.rs` (formato v1).

pub(super) const DISPLAY_DECODER_JAVA: &str = r#"package com.sinterkit.app;

import android.graphics.Canvas;
import android.graphics.LinearGradient;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RadialGradient;
import android.graphics.RectF;
import android.graphics.Shader;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;

/**
 * Interpreta la display list binaria del SDK (formato v1, ver
 * sinter-kit-host android/encode.rs) sobre un Canvas. Las texturas
 * procedurales se aproximan con patrón; el resto es fiel.
 */
final class DisplayDecoder {
    private final ByteBuffer in;
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private final RectF rect = new RectF();

    private DisplayDecoder(byte[] data) {
        in = ByteBuffer.wrap(data).order(ByteOrder.LITTLE_ENDIAN);
    }

    static void draw(Canvas canvas, byte[] data, float scale, float ox, float oy) {
        DisplayDecoder decoder = new DisplayDecoder(data);
        decoder.in.get(); // versión
        decoder.in.getFloat(); // ancho lógico
        decoder.in.getFloat(); // alto lógico
        canvas.save();
        canvas.translate(ox, oy);
        canvas.scale(scale, scale);
        decoder.shapes(canvas, Integer.MAX_VALUE);
        canvas.restore();
    }

    private void shapes(Canvas canvas, int count) {
        for (int i = 0; i < count; i++) {
            int op = in.get() & 0xff;
            if (op == 0) return;
            shape(canvas, op);
        }
    }

    private void shape(Canvas canvas, int op) {
        switch (op) {
            case 1: { // path
                path.reset();
                int cmds = in.getShort() & 0xffff;
                for (int i = 0; i < cmds; i++) {
                    int kind = in.get() & 0xff;
                    if (kind == 0) path.moveTo(in.getFloat(), in.getFloat());
                    else if (kind == 1) path.lineTo(in.getFloat(), in.getFloat());
                    else if (kind == 2) path.quadTo(
                            in.getFloat(), in.getFloat(), in.getFloat(), in.getFloat());
                    else if (kind == 3) path.cubicTo(
                            in.getFloat(), in.getFloat(), in.getFloat(),
                            in.getFloat(), in.getFloat(), in.getFloat());
                    else path.close();
                }
                fillAndStroke(canvas);
                break;
            }
            case 2: { // círculo
                float cx = in.getFloat(), cy = in.getFloat(), r = in.getFloat();
                path.reset();
                path.addCircle(cx, cy, r, Path.Direction.CW);
                fillAndStroke(canvas);
                break;
            }
            case 3: { // elipse
                float cx = in.getFloat(), cy = in.getFloat();
                float rx = in.getFloat(), ry = in.getFloat();
                path.reset();
                rect.set(cx - rx, cy - ry, cx + rx, cy + ry);
                path.addOval(rect, Path.Direction.CW);
                fillAndStroke(canvas);
                break;
            }
            case 4: { // rect redondeado
                float x = in.getFloat(), y = in.getFloat();
                float w = in.getFloat(), h = in.getFloat(), r = in.getFloat();
                path.reset();
                rect.set(x, y, x + w, y + h);
                path.addRoundRect(rect, r, r, Path.Direction.CW);
                fillAndStroke(canvas);
                break;
            }
            case 5: { // línea
                float x1 = in.getFloat(), y1 = in.getFloat();
                float x2 = in.getFloat(), y2 = in.getFloat();
                path.reset();
                path.moveTo(x1, y1);
                path.lineTo(x2, y2);
                strokeOnly(canvas);
                break;
            }
            case 6: // texto
                text(canvas);
                break;
            case 7: { // sombra
                float cx = in.getFloat(), cy = in.getFloat();
                float rx = in.getFloat(), ry = in.getFloat(), alpha = in.getFloat();
                int a = (int) (alpha * 255);
                paint.reset();
                paint.setAntiAlias(true);
                paint.setShader(new RadialGradient(cx, cy, Math.max(rx, ry),
                        new int[] {a << 24, 0}, new float[] {0f, 1f},
                        Shader.TileMode.CLAMP));
                rect.set(cx - rx, cy - ry, cx + rx, cy + ry);
                canvas.drawOval(rect, paint);
                break;
            }
            case 8: { // recorte
                float x = in.getFloat(), y = in.getFloat();
                float w = in.getFloat(), h = in.getFloat(), r = in.getFloat();
                int count = in.getShort() & 0xffff;
                canvas.save();
                path.reset();
                rect.set(x, y, x + w, y + h);
                path.addRoundRect(rect, r, r, Path.Direction.CW);
                canvas.clipPath(path);
                shapes(canvas, count);
                canvas.restore();
                break;
            }
            case 9: { // capa (sin caché en Canvas: se dibuja tal cual)
                in.get(); // dinámica
                shapes(canvas, in.getShort() & 0xffff);
                break;
            }
            default:
                throw new IllegalStateException("opcode desconocido: " + op);
        }
    }

    private int color() {
        int r = in.get() & 0xff, g = in.get() & 0xff;
        int b = in.get() & 0xff, a = in.get() & 0xff;
        return (a << 24) | (r << 16) | (g << 8) | b;
    }

    /** Lee un paint y lo deja en {@code paint}; false si no hay relleno. */
    private boolean readPaint() {
        int kind = in.get() & 0xff;
        paint.reset();
        paint.setAntiAlias(true);
        paint.setStyle(Paint.Style.FILL);
        switch (kind) {
            case 0:
                return false;
            case 1:
                paint.setColor(color());
                return true;
            case 2: {
                float x1 = in.getFloat(), y1 = in.getFloat();
                float x2 = in.getFloat(), y2 = in.getFloat();
                int n = in.get() & 0xff;
                float[] pos = new float[n];
                int[] colors = new int[n];
                for (int i = 0; i < n; i++) {
                    pos[i] = in.getFloat();
                    colors[i] = color();
                }
                paint.setShader(new LinearGradient(x1, y1, x2, y2, colors, pos,
                        Shader.TileMode.CLAMP));
                return true;
            }
            case 3: {
                float cx = in.getFloat(), cy = in.getFloat(), r = in.getFloat();
                int n = in.get() & 0xff;
                float[] pos = new float[n];
                int[] colors = new int[n];
                for (int i = 0; i < n; i++) {
                    pos[i] = in.getFloat();
                    colors[i] = color();
                }
                paint.setShader(new RadialGradient(cx, cy, Math.max(r, 0.01f),
                        colors, pos, Shader.TileMode.CLAMP));
                return true;
            }
            default: { // textura procedural: base + patrón aproximado
                int texture = in.get() & 0xff;
                int base = color();
                float pitch = in.getFloat();
                paint.setColor(base);
                textureKind = texture;
                texturePitch = pitch;
                textured = true;
                return true;
            }
        }
    }

    private boolean textured;
    private int textureKind;
    private float texturePitch;

    private void fillAndStroke(Canvas canvas) {
        textured = false;
        if (readPaint()) {
            canvas.drawPath(path, paint);
            if (textured) pattern(canvas);
        }
        strokeOnly(canvas);
    }

    /** Moleteado/estrías aproximados: líneas oscuras recortadas a la forma. */
    private void pattern(Canvas canvas) {
        if (textureKind > 1 || texturePitch <= 0) return;
        RectF bounds = new RectF();
        path.computeBounds(bounds, true);
        canvas.save();
        canvas.clipPath(path);
        paint.reset();
        paint.setAntiAlias(true);
        paint.setColor(0x33000000);
        paint.setStrokeWidth(Math.max(0.6f, texturePitch * 0.25f));
        for (float y = bounds.top; y < bounds.bottom; y += texturePitch) {
            canvas.drawLine(bounds.left, y, bounds.right, y, paint);
            if (textureKind == 0) {
                canvas.drawLine(bounds.left, y, bounds.right,
                        y + bounds.height() * 0.15f, paint);
            }
        }
        canvas.restore();
    }

    private void strokeOnly(Canvas canvas) {
        if ((in.get() & 0xff) == 0) return;
        int color = color();
        float width = in.getFloat();
        paint.reset();
        paint.setAntiAlias(true);
        paint.setStyle(Paint.Style.STROKE);
        paint.setStrokeCap(Paint.Cap.ROUND);
        paint.setStrokeJoin(Paint.Join.ROUND);
        paint.setColor(color);
        paint.setStrokeWidth(width);
        canvas.drawPath(path, paint);
    }

    private void text(Canvas canvas) {
        float x = in.getFloat(), y = in.getFloat(), size = in.getFloat();
        int color = color();
        int anchor = in.get() & 0xff;
        boolean bold = (in.get() & 0xff) != 0;
        float spacing = in.getFloat();
        int len = in.getShort() & 0xffff;
        byte[] bytes = new byte[len];
        in.get(bytes);
        paint.reset();
        paint.setAntiAlias(true);
        paint.setColor(color);
        paint.setTextSize(size);
        paint.setFakeBoldText(bold);
        paint.setLetterSpacing(size > 0 ? spacing / size : 0f);
        paint.setTextAlign(anchor == 1 ? Paint.Align.CENTER
                : anchor == 2 ? Paint.Align.RIGHT : Paint.Align.LEFT);
        canvas.drawText(new String(bytes, StandardCharsets.UTF_8), x, y, paint);
    }
}
"#;
