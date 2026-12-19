// Carcasa React fina de Sinter Kit: monta el canvas, reenvía eventos al
// núcleo WASM y expone cambios de parámetro. Cero lógica de widget en TS:
// gesto, balística, temas y dibujo viven en Rust (sinter-kit-ui/web).

import { useEffect, useRef } from "react";
import init, { SinterPanelWeb } from "sinter-kit-web-wasm";

export type PanelPhase = "begin" | "change" | "end" | "cancel";

export interface SinterPanelProps {
  /** Panel declarado en YAML (esquema de sinter-kit-ui). */
  panelYaml: string;
  /** Tema YAML opcional sobre el tema nombrado en el panel. */
  themeYaml?: string;
  /** Tema builtin (`classic`/`modern`); cambiarlo repinta una vez. */
  theme?: string;
  /** Ancho CSS; el alto sigue la proporción natural del panel. */
  width?: number;
  onChange?: (id: string, value: number, phase: PanelPhase) => void;
  /**
   * Nivel RMS lineal [L, R] para los VU. Si se pasa, un rAF alimenta la
   * balística; sin nivel no hay bucle y el panel no repinta en reposo.
   */
  vuLevel?: () => [number, number];
  ariaLabel?: string;
}

let wasmReady: Promise<unknown> | null = null;
function ensureWasm(): Promise<unknown> {
  wasmReady ??= init();
  return wasmReady;
}

export function SinterPanel(props: SinterPanelProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const panelRef = useRef<SinterPanelWeb | null>(null);
  const propsRef = useRef(props);
  propsRef.current = props;

  useEffect(() => {
    let disposed = false;
    let raf = 0;
    let last = performance.now();
    const canvas = canvasRef.current;
    if (!canvas) return;
    void ensureWasm().then(() => {
      if (disposed) return;
      const panel = new SinterPanelWeb(
        canvas,
        propsRef.current.panelYaml,
        propsRef.current.themeYaml,
      );
      panelRef.current = panel;
      panel.set_on_change((id, value, phase) =>
        propsRef.current.onChange?.(id, value, phase as PanelPhase),
      );
      if (propsRef.current.theme) panel.set_theme(propsRef.current.theme);
      const [pw, ph] = panel.panel_size();
      const width = propsRef.current.width ?? pw;
      canvas.style.width = `${width}px`;
      canvas.style.height = `${(width * ph) / pw}px`;
      panel.set_viewport(width, (width * ph) / pw, window.devicePixelRatio || 1);
      const loop = (now: number) => {
        const level = propsRef.current.vuLevel;
        if (level) {
          const [l, r] = level();
          panel.tick(Math.min((now - last) / 1000, 0.05), l, r);
          raf = requestAnimationFrame(loop);
        }
        last = now;
      };
      if (propsRef.current.vuLevel) raf = requestAnimationFrame(loop);
    });
    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      panelRef.current?.free();
      panelRef.current = null;
    };
    // El panel YAML define la estructura: remontar si cambia.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [props.panelYaml, props.themeYaml]);

  useEffect(() => {
    if (props.theme) panelRef.current?.set_theme(props.theme);
  }, [props.theme]);

  const pos = (e: React.PointerEvent | React.WheelEvent) => {
    const rect = canvasRef.current!.getBoundingClientRect();
    return [e.clientX - rect.left, e.clientY - rect.top] as const;
  };

  return (
    <canvas
      ref={canvasRef}
      role="application"
      aria-label={props.ariaLabel ?? "Panel Sinter Kit"}
      tabIndex={0}
      style={{ touchAction: "none", display: "block" }}
      onPointerDown={(e) => {
        e.currentTarget.setPointerCapture(e.pointerId);
        e.currentTarget.focus();
        const [x, y] = pos(e);
        panelRef.current?.pointer_down(x, y, performance.now());
      }}
      onPointerMove={(e) => {
        const [x, y] = pos(e);
        panelRef.current?.pointer_move(x, y, e.shiftKey);
      }}
      onPointerUp={() => panelRef.current?.pointer_up()}
      onPointerCancel={() => panelRef.current?.key("Escape", false)}
      onWheel={(e) => {
        const [x, y] = pos(e);
        panelRef.current?.wheel(x, y, -Math.sign(e.deltaY), e.shiftKey);
      }}
      onKeyDown={(e) => {
        if (e.key.startsWith("Arrow") || e.key.startsWith("Page") || e.key === "Escape") {
          e.preventDefault();
          panelRef.current?.key(e.key, e.shiftKey);
        }
      }}
    />
  );
}
