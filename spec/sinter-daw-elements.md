# Elementos de Sinter DAW frente a Sinter Kit

Inventario hecho el 2026-12-19 sobre el snapshot antiguo
`~/workspace/rackai-rs-full/frontend/src` (124 ficheros, no es main actual;
las superficies pueden haber crecido desde entonces). Cruce contra el
catálogo actual del kit: knobs ×18, faders, VU, botones ×6, LED, toggle,
rotary, jack, LCD, pad, step row, XY, slider, LED meter, piano, pitch/mod,
rocker, editores piano roll/timeline/onda, mixer strip, AHDSR y EQ.

Prioridad: P1 = bloquea migrar una superficie entera de Sinter; P2 = se
usa en varias superficies; P3 = nicho de instrumento concreto.

## Transporte y barra superior (`ui/TopBar.tsx`, 417 líneas)

| Elemento | Dónde | En el kit | Prioridad | Notas |
|---|---|---|---|---|
| Botones de transporte play/stop/record con estado | TopBar | Parcial (botón/LED) | P1 | Iconos serigrafiados, record armado/parpadeo, atajos |
| Display de posición compás.tiempo.semicorchea | TopBar | Parcial (LCD) | P1 | LCD numérico segmentado, editable por arrastre |
| Campo BPM con tap tempo y nudge ± | TopBar | No | P1 | Número editable drag/teclado + tap |
| Selector segmentado (cuantización, vistas, take length) | TopBar | No | P1 | Grupo excluyente con LED/etiqueta |
| Toggle de metrónomo, automation rec, MIDI learn, eco | TopBar | Parcial (toggle/LED) | P2 | Estado global con color propio |
| Undo/redo, panic, ayuda, proyectos, MIDI | TopBar | Parcial (botón) | P2 | Botón icono con tooltip y atajo |
| Selector de tema de color | TopBar | No | P3 | Swatches |
| Medidor master estéreo con readout max y limit LED | TopBar, `controls/Meters.tsx` | Parcial (LED meter/VU) | P1 | Peak hold, click reset, indicador limiter |

## Arreglo y sesión (`Arrangement.tsx` 770, `SessionView.tsx` 662, `SongSections.tsx`, `ProgressionBar.tsx`)

| Elemento | Dónde | En el kit | Prioridad | Notas |
|---|---|---|---|---|
| Cabecera de pista (nombre, color, mute/solo/arm, medidor mini) | Arrangement, Session | Parcial (mixer strip) | P1 | Renombrar inline, menú contextual |
| Clip de sesión lanzable con estado (stop/play/queued/record) | SessionView | No | P1 | Botón clip con LED de estado y cuantización |
| Secciones de canción / marcadores de arreglo | SongSections | No | P2 | Bloques de color sobre la regla, click salta |
| Barra de progresión de acordes | ProgressionBar, ChordFxPanel | No | P2 | Acordes editables, grado romano |
| Automation lanes con breakpoints | AutomationLanes 274, ClipAutomationEditor 255 | No | P1 | Curva por puntos arrastrables, valor en tooltip |
| Editor de clip de audio (warp, ganancia, fades) | AudioClipEditor, TimelineEditors 420 | Parcial (onda) | P1 | Fades, warp markers, pitch |
| Lane de vídeo con monitor | VideoLane | No | P3 | Miniatura + playhead |

## Piano roll (`PianoRoll.tsx`, 1.184 líneas, el fichero mayor)

| Elemento | Dónde | En el kit | Prioridad | Notas |
|---|---|---|---|---|
| Piano roll completo | PianoRoll | Sí (básico) | P1 ampliar | Faltan multi-selección, cuantizar, duplicar, velocidad |
| Lane de velocidad / CC bajo el roll | PianoRoll | No | P1 | Barras por nota arrastrables |
| Selector de escala/tonalidad y resaltado | PianoRoll, model/harmony | No | P2 | Filas fuera de escala atenuadas |
| Herramientas (lápiz, borrador, selección) | PianoRoll | No | P2 | Toolbar de iconos con estado |

## Mezcla y cadena de dispositivos (`MixerFx.tsx` 355, `DeviceChain.tsx` 689, `DeviceView.tsx` 441, `MasterInserts.tsx`, `ReasonRack.tsx` 683)

| Elemento | Dónde | En el kit | Prioridad | Notas |
|---|---|---|---|---|
| Mixer strip | MixerFx | Sí | — | Validar contra sends/retornos reales |
| Tarjeta de dispositivo en cadena (bypass, colapsar, arrastrar) | DeviceChain | No | P1 | Cabecera con LED bypass, drag reorder, menú |
| Rack unit con tornillos y panel | controls/RackUnit, ReasonRack | Parcial | P2 | Marco 19" reutilizable |
| Panel de efecto genérico desde catálogo | DeviceView, SpecControl | Parcial | P1 | ParamControl: knob/slider/select según spec |
| Selector desplegable / lista de opciones | SpecControl, PresetBar | No | P1 | Dropdown con búsqueda en listas largas |
| Campo numérico con unidad y rango | ParamControl | No | P1 | Drag vertical + teclear + doble clic reset |
| Checkbox / switch de parámetro | SpecControl | Parcial (toggle) | P2 | Versión pequeña de panel |
| Curva EQ, envolvente | DeviceView | Sí | — | — |

## Instrumentos y faceplates (`faceplate/`, `DrumSamplerView.tsx` 406, `GlitchView.tsx` 362, `RigView.tsx` 557, `Se70Panel.tsx`, `FomniHardware.tsx` 634)

| Elemento | Dónde | En el kit | Prioridad | Notas |
|---|---|---|---|---|
| Drawbars de órgano | faceplate/extras DrawbarBank | No | P2 | Faders invertidos con pies 16'–1', presets |
| Joystick vectorial | extras JoystickPad | Parcial (XY) | P2 | Retorno a centro, mezcla de 4 fuentes |
| Matriz de pines tipo Synthi | extras SynthiMatrix | No | P3 | Rejilla de conexiones con pines |
| Patchbay de cables | PatchBay 1.123 | Sí (2026-12-19) | P1 | Cables Bézier con catenaria, tipos audio/cv/gate/midi, fantasma, Delete, aristas al grafo; demo/panel-patchbay.png |
| Displays de instrumento (CS80, Fairlight, Mellotron, west coast, wavetable, vocoder spectrum, sampler scope, sub scope) | faceplate/displays 966 | Parcial (LCD/onda) | P2 | Osciloscopio, espectro, wavetable 3D, scope XY |
| Diagrama de algoritmo FM + EG graph + scaling graph | faceplate/dx7 | Parcial (AHDSR) | P3 | Grafo de operadores, curvas por operador |
| Pads de drum synth / sampler con forma de onda por pad | DrumSamplerView | Parcial (pad) | P2 | Mini onda dentro del pad, choke groups |
| Secuenciador ácido (pasos con acento/slide) | extras AcidSequencer | Parcial (step row) | P2 | Estados por paso: gate/accent/slide/octava |
| Pedales de piano / pedalboard de órgano | extras | No | P3 | Sustain/expresión |
| Sliders tipo Juno con LED de modo | extras JunoSliders/JunoModeLeds | Parcial (slider) | P3 | Grupo con serigrafía de sección |
| Panel hardware genérico desde layout | faceplate/HardwarePanel, hardwareLayouts | Parcial (DSL) | P1 | Es el consumidor natural del DSL de panel |
| Vocal pad / supersaw performance | extras | No | P3 | Superficies de interpretación |

## Navegador, presets y diálogos (`Browser.tsx`, `PresetBar.tsx`, `Dialogs.tsx` 494, `ContextMenu.tsx`, `MidiTools.tsx`)

| Elemento | Dónde | En el kit | Prioridad | Notas |
|---|---|---|---|---|
| Árbol de navegador con búsqueda y drag | Browser | No | P1 | Árbol colapsable, filtro, arrastrar a pista |
| Lista de presets con favorito y preview | PresetBar, PresetPicker | No | P1 | Fila seleccionable, estrella, flechas prev/next |
| Menú contextual | ContextMenu | No | P1 | Menú flotante con atajos y submenús |
| Diálogo modal (proyectos, MIDI, ayuda) | Dialogs | No | P1 | Overlay, foco, Esc, botones |
| Splitter arrastrable entre paneles | controls/Splitter | No | P2 | Divisor con mínimo y doble clic reset |
| Tooltip | repartido | No | P2 | Retardo, atajo en el texto |
| Tabla/lista de mapeos MIDI learn | MidiTools, MidiDialog | No | P2 | Filas editables, borrar, rango |
| Toasts / aviso de estado | App | No | P3 | Mensajes efímeros |

## Lectura

El kit cubre bien la capa hardware (controles y editores). Los huecos que
bloquean migrar Sinter Studio son de capa aplicación: transporte completo,
clips de sesión, automation lanes, tarjeta de dispositivo,
navegador/presets, menú contextual, diálogos, dropdown y campo
numérico. Después vienen lane de velocidad, drawbars, joystick y displays
de instrumento. Lo demás es nicho por instrumento.
