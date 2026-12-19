// Ejemplo mínimo: panel demo en YAML, tema conmutable y VU sintético.
import { useState } from "react";
import { SinterPanel } from "../src/index";

const PANEL_YAML = `
schema: 1
title: SINTER KIT
theme: classic
rows:
  - - { id: cutoff, kind: knob, model: chicken_head, label: CUTOFF, bind: filter.cutoff, value: 0.72 }
    - { id: resonance, kind: knob, model: knurled_alu, label: RESONANCE, value: 0.45 }
    - { id: master, kind: vu_twin, label: MASTER, value: 0.8, value_r: 0.75 }
  - - { id: level, kind: fader, model: mixer_concave, label: LEVEL, value: 0.68 }
    - { id: send, kind: fader, model: chunky_color, color: "#e88c30", label: SEND, value: 0.42 }
`;

export default function App() {
  const [theme, setTheme] = useState("classic");
  const [last, setLast] = useState("");
  return (
    <main>
      <SinterPanel
        panelYaml={PANEL_YAML}
        theme={theme}
        width={760}
        onChange={(id, value, phase) => setLast(`${id} ${value.toFixed(3)} ${phase}`)}
        vuLevel={() => {
          const t = performance.now() / 1000;
          const rms = 0.1 + 0.07 * Math.sin(t * 2.1) * Math.cos(t * 0.37);
          return [Math.max(rms, 0.01), Math.max(rms * 0.92, 0.01)];
        }}
      />
      <button onClick={() => setTheme(theme === "classic" ? "modern" : "classic")}>
        Tema: {theme}
      </button>
      <output>{last}</output>
    </main>
  );
}
