//! Fuente Java del MIDI USB: MidiManager abre los dispositivos con
//! puerto de salida (hacia la app) y reenvía bytes crudos a Rust.

pub(super) const MIDI_USB_JAVA: &str = r#"package com.sinterkit.app;

import android.content.Context;
import android.media.midi.MidiDevice;
import android.media.midi.MidiDeviceInfo;
import android.media.midi.MidiManager;
import android.media.midi.MidiOutputPort;
import android.media.midi.MidiReceiver;
import android.os.Handler;
import android.os.Looper;
import java.io.IOException;
import java.util.HashMap;
import java.util.Map;

/** MIDI USB/BLE vía MidiManager: cada dispositivo con salida se abre y suena. */
final class MidiUsb {
    private final Context context;
    private final long handle;
    private final Map<Integer, MidiDevice> open = new HashMap<>();
    private MidiManager manager;
    private MidiManager.DeviceCallback callback;

    MidiUsb(Context context, long handle) {
        this.context = context;
        this.handle = handle;
    }

    void start() {
        manager = (MidiManager) context.getSystemService(Context.MIDI_SERVICE);
        if (manager == null) return;
        callback = new MidiManager.DeviceCallback() {
            @Override
            public void onDeviceAdded(MidiDeviceInfo info) {
                openDevice(info);
            }

            @Override
            public void onDeviceRemoved(MidiDeviceInfo info) {
                MidiDevice device = open.remove(info.getId());
                if (device != null) {
                    try {
                        device.close();
                    } catch (IOException ignored) {
                    }
                }
            }
        };
        manager.registerDeviceCallback(callback, new Handler(Looper.getMainLooper()));
        for (MidiDeviceInfo info : manager.getDevices()) openDevice(info);
    }

    void stop() {
        if (manager != null && callback != null) {
            manager.unregisterDeviceCallback(callback);
        }
        for (MidiDevice device : open.values()) {
            try {
                device.close();
            } catch (IOException ignored) {
            }
        }
        open.clear();
    }

    private void openDevice(final MidiDeviceInfo info) {
        if (info.getOutputPortCount() < 1 || open.containsKey(info.getId())) return;
        // Sin lambdas: dalvik-exchange no desugara invokedynamic.
        manager.openDevice(info, new MidiManager.OnDeviceOpenedListener() {
            @Override
            public void onDeviceOpened(MidiDevice device) {
                if (device == null) return;
                MidiOutputPort port = device.openOutputPort(0);
                if (port == null) return;
                open.put(info.getId(), device);
                port.connect(new MidiReceiver() {
                    @Override
                    public void onSend(byte[] data, int offset, int count, long timestamp) {
                        byte[] copy = new byte[count];
                        System.arraycopy(data, offset, copy, 0, count);
                        Native.midi(handle, copy, count);
                    }
                });
            }
        }, new Handler(Looper.getMainLooper()));
    }
}
"#;

#[cfg(test)]
mod tests {
    /// dalvik-exchange no desugara: una lambda Java llega al dex como
    /// invokedynamic LambdaMetafactory y ART crashea al arrancar
    /// (verificado en móvil real, 2026-12-19). Cero lambdas.
    #[test]
    fn java_sources_have_no_lambdas() {
        for source in [
            super::super::android_java::NATIVE_JAVA,
            super::super::android_java::MAIN_ACTIVITY_JAVA,
            super::super::android_view::PANEL_VIEW_JAVA,
            super::super::android_decoder::DISPLAY_DECODER_JAVA,
            super::MIDI_USB_JAVA,
        ] {
            assert!(!source.contains("->"), "lambda en fuente Java");
            assert!(!source.contains("::"), "method reference en fuente Java");
        }
    }
}
