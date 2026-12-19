//! Fuentes Java de la app Android generada: puente JNI y Activity
//! con hilo de audio AudioTrack (patrón de rackai `android/`).

pub(super) const NATIVE_JAVA: &str = r#"package com.sinterkit.app;

/** Puente JNI con el instrumento Rust (sinter-kit-host, feature android). */
final class Native {
    static {
        System.loadLibrary("sinter_export");
    }

    private Native() {}

    static native long create(int sampleRate);

    static native void destroy(long handle);

    /** Rellena {@code out} con {@code frames} frames estéreo intercalados. */
    static native void render(long handle, float[] out, int frames);

    /** Toque en coordenadas de panel: 0 abajo, 1 mueve, 2 arriba. */
    static native void pointer(long handle, int action, float x, float y, long nowMs);

    /** Bytes MIDI crudos de un puerto USB. */
    static native void midi(long handle, byte[] data, int count);

    /** Display list codificada si hay que repintar; null en reposo. */
    static native byte[] display(long handle, float dt);

    /** Tamaño lógico del panel en {@code out[0..1]}. */
    static native void panelSize(long handle, float[] out);
}
"#;

pub(super) const MAIN_ACTIVITY_JAVA: &str = r#"package com.sinterkit.app;

import android.app.Activity;
import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTrack;
import android.os.Bundle;
import android.os.Process;
import android.view.Window;
import android.view.WindowManager;

/**
 * Instrumento Sinter Kit en Android: panel táctil Canvas, audio por
 * AudioTrack bloqueante tirando bloques del motor Rust y MIDI USB.
 * Sin NDK ni Oboe (patrón probado en rackai android/).
 */
public final class MainActivity extends Activity {
    private long handle;
    private volatile boolean running;
    private Thread audioThread;
    private MidiUsb midi;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        int sampleRate = outputSampleRate();
        handle = Native.create(sampleRate);
        setContentView(new PanelView(this, handle));
        midi = new MidiUsb(this, handle);
        midi.start();
        running = true;
        // Sin lambdas: dalvik-exchange no desugara invokedynamic y ART
        // no tiene LambdaMetafactory (crash verificado en móvil real).
        final int rate = sampleRate;
        audioThread = new Thread(new Runnable() {
            @Override
            public void run() {
                audioLoop(rate);
            }
        }, "sinter-audio");
        audioThread.start();
    }

    @Override
    protected void onDestroy() {
        running = false;
        if (midi != null) midi.stop();
        if (audioThread != null) {
            try {
                audioThread.join(500);
            } catch (InterruptedException ignored) {
            }
        }
        if (handle != 0) Native.destroy(handle);
        super.onDestroy();
    }

    private int outputSampleRate() {
        AudioManager manager = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        if (manager != null) {
            String rate = manager.getProperty(AudioManager.PROPERTY_OUTPUT_SAMPLE_RATE);
            if (rate != null) {
                try {
                    return Integer.parseInt(rate);
                } catch (NumberFormatException ignored) {
                }
            }
        }
        return 48000;
    }

    /** Hilo de audio: pide bloques al motor Rust y los escribe bloqueando. */
    private void audioLoop(int sampleRate) {
        Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO);
        int frames = 256;
        int minBytes = AudioTrack.getMinBufferSize(
                sampleRate, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_FLOAT);
        AudioTrack.Builder builder = new AudioTrack.Builder()
                .setAudioAttributes(new AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build())
                .setAudioFormat(new AudioFormat.Builder()
                        .setEncoding(AudioFormat.ENCODING_PCM_FLOAT)
                        .setSampleRate(sampleRate)
                        .setChannelMask(AudioFormat.CHANNEL_OUT_STEREO)
                        .build())
                .setBufferSizeInBytes(Math.max(minBytes, frames * 2 * 4 * 4))
                .setTransferMode(AudioTrack.MODE_STREAM);
        // PERFORMANCE_MODE_LOW_LATENCY es API 26; la app compila contra 23.
        try {
            builder.getClass()
                    .getMethod("setPerformanceMode", int.class)
                    .invoke(builder, 1);
        } catch (ReflectiveOperationException ignored) {
        }
        AudioTrack track = builder.build();
        float[] buffer = new float[frames * 2];
        track.play();
        while (running) {
            Native.render(handle, buffer, frames);
            if (track.write(buffer, 0, buffer.length, AudioTrack.WRITE_BLOCKING) < 0) break;
        }
        track.stop();
        track.release();
    }
}
"#;
