// Tipos del módulo generado por wasm-pack desde crates/sinter-kit-web
// (pkg/sinter_kit_web). Se declara aquí para no versionar el generado.
declare module "sinter-kit-web-wasm" {
  export class SinterPanelWeb {
    constructor(canvas: HTMLCanvasElement, panelYaml: string, themeYaml?: string);
    set_on_change(cb: (id: string, value: number, phase: string) => void): void;
    set_viewport(cssW: number, cssH: number, dpr: number): void;
    panel_size(): Float64Array;
    is_dirty(): boolean;
    draw(): void;
    pointer_down(x: number, y: number, nowMs: number): void;
    pointer_move(x: number, y: number, fine: boolean): void;
    pointer_up(): void;
    wheel(x: number, y: number, notches: number, fine: boolean): void;
    key(name: string, fine: boolean): void;
    set_value(id: string, value: number): void;
    set_theme(name: string): void;
    tick(dt: number, rmsL: number, rmsR: number): boolean;
    free(): void;
  }
  export default function init(input?: unknown): Promise<unknown>;
}
