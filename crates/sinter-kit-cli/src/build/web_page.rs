//! Página web generada: panel Canvas2D + instrumento WASM.

pub(super) fn index_html(panel: &str, theme: &str) -> String {
    let escape = |s: &str| {
        s.replace('\\', "\\\\")
            .replace('`', "\\`")
            .replace("${", "\\${")
    };
    format!(
        r#"<!doctype html><meta charset="utf-8"><title>Sinter Kit</title>
<canvas id="panel" width="720" height="360"></canvas>
<p><button id="start">Activar audio</button> Teclas A-K tocan.</p>
<script type="module">
import init, {{ WebInstrument, SinterPanelWeb }} from './instrument.js';
await init();
const panelYaml = `{}`;
const themeYaml = `{}`;
const canvas = document.getElementById('panel');
const panel = new SinterPanelWeb(canvas, panelYaml, themeYaml);
panel.set_viewport(720, 360, devicePixelRatio || 1);
let instrument = null;
panel.set_on_change((id, value) => {{
  const pairs = [...panelYaml.matchAll(/id:\s*(\S+)[\s\S]*?bind:\s*(\S+)/g)];
  const bindings = [...new Set(pairs.map(m => m[2]))];
  const pair = pairs.find(m => m[1] === id);
  const index = pair ? bindings.indexOf(pair[2]) : -1;
  if (instrument && index >= 0) instrument.set_param(index, value);
}});
const pos = e => {{ const r = canvas.getBoundingClientRect();
  return [(e.clientX - r.left) * 720 / r.width, (e.clientY - r.top) * 360 / r.height]; }};
canvas.onpointerdown = e => panel.pointer_down(...pos(e), performance.now());
canvas.onpointermove = e => panel.pointer_move(...pos(e), e.shiftKey);
canvas.onpointerup = () => panel.pointer_up();
document.getElementById('start').onclick = async () => {{
  const ctx = new AudioContext();
  instrument = new WebInstrument(ctx.sampleRate);
  const node = ctx.createScriptProcessor(1024, 2, 2);
  node.onaudioprocess = e => instrument.process(
    e.inputBuffer.getChannelData(0), e.inputBuffer.getChannelData(1),
    e.outputBuffer.getChannelData(0), e.outputBuffer.getChannelData(1));
  node.connect(ctx.destination);
}};
const notes = {{a:60,w:61,s:62,e:63,d:64,f:65,t:66,g:67,y:68,h:69,u:70,j:71,k:72}};
addEventListener('keydown', e => {{ const n = notes[e.key.toLowerCase()];
  if (instrument && n && !e.repeat) instrument.note_on(n, 0.9); }});
addEventListener('keyup', e => {{ const n = notes[e.key.toLowerCase()];
  if (instrument && n) instrument.note_off(n); }});
</script>
"#,
        escape(panel),
        escape(theme)
    )
}
