# Sinter Kit — Plan de copia renombrada de componentes esenciales de rackai

Estado: auditoría y plan, sin copiar código y sin subir nada. Orden de Pelayo (2026-12-18): «la copia desde rackai con renombrado de los componentes esenciales de audio. Solid».

## 0. Fuente, antigüedad y límites de esta auditoría

- Fuente auditada: snapshot de texto `~/workspace/rackai-rs-full`, main antiguo `c115449`, 1.477 ficheros de texto, 663 binarios omitidos y sin `instruments.json`. **No es un clon y no prueba paridad con el main actual de rackai-rs**, que ha avanzado desde entonces (MPC, Connect, RG y más). Antes de copiar hay que repetir el inventario sobre el main vigente o aceptar explícitamente copiar desde este snapshot.
- Método: lectura de `Cargo.toml` de los 85 crates, conteo de líneas Rust (incluye tests y ejemplos dentro del crate), grep de referencias `rackai`/`Mpc`, traits públicos, `include_str!/include_bytes!`, patrones de secreto y lectura de las fronteras (`engine.rs`, `event.rs`, `protocol`, `module-sdk`, `core/lib.rs`, `core/instruments.rs`, `deny.toml`, `AGENTS.md` del snapshot).
- No verificado: compilación (no se ejecutó código del snapshot), historial git (posibles secretos o assets en commits antiguos), binarios omitidos, licencias transitivas completas de cada dependencia externa, y estado actual en main.

## 1. Veredicto

La copia renombrada es viable y barata para las hojas, y cara solo donde rackai mezcla producto con infraestructura:

| Crate origen | Líneas Rust | Nombre propuesto | Veredicto |
|---|---:|---|---|
| `rackai-dsp` | 1.614 | `sinter-kit-dsp` | Copiar casi tal cual. Solo depende de `libm`; `rackai-synth-api` es dev-dependency. |
| `rackai-module-sdk` | 212 | `sinter-kit-module-sdk` | Copiar. Contratos `no_std/no_alloc` ya segregados por capacidad; solo arrastra `StereoFrame` de synth-api. |
| `rackai-protocol` | 224 | `sinter-kit-protocol` | Copiar con poda: fuera comandos de producto (MiniChord, Pad Perform) o a un módulo `performance` opcional. Solo depende de `serde`. |
| `rackai-synth-api` | 7.061 | `sinter-kit-synth-api` | Copiar con cirugía SOLID: el trait `SynthEngine` y el enum `MpcEvent`/`EngineTarget` acoplan el contrato al roster de instrumentos de rackai. Es el trabajo real. |
| `rackai-core` | 19.979 | `sinter-kit-engine` (no `-core`) | **No copiar tal cual.** Depende de ~40 crates, incluidos 30 instrumentos, efectos, sampler y transporte; su registro `Instrument` es un enum cerrado con cada motor de rackai. Se extrae un motor fino sobre traits o se copia por módulos seleccionados. Decisión de Pelayo. |

Segunda capa recomendada, en este orden: `sinter-kit-mixer` (1.731, solo synth-api+libm), `sinter-kit-automation` (1.153, solo synth-api), `sinter-kit-sequencer` (2.467, synth-api+serde), `sinter-kit-midi-bus` (1.872, synth-api + `midir` opcional), `sinter-kit-resample` (190, rubato), `sinter-kit-sample-edit` (953, hound+timestretch), `sinter-kit-patchbay` (1.409, automation+cv-gate), `sinter-kit-session` (712, sequencer+linear-arranger+motion), `sinter-kit-transport` (4.956, 10 crates internos: orquestador de producto, entra tarde o se reescribe fino), `sinter-kit-effects` (24.015, suite enorme con fundsp/NAM/resample: entra por módulos, no entera), `sinter-kit-project` (1.519, depende de drum-sampler/pad-matrix/motion: formato de proyecto de rackai, último o nunca).

## 2. Inventario y clasificación

85 crates en el snapshot. Clasificación: **esencial** (fundacional, candidato a copia), **segunda capa** (genérico pero no fundacional), **candidato genérico** (reutilizable en teoría, no copiar aún sin decisión), **privado/no copiar** (instrumentos, samples, presets, apps, studio, web, android, firmware, MCP, forge). El detalle completo con líneas, dependencias directas declaradas y descripción está en el apéndice A. Las dependencias listadas son las declaradas en cada `Cargo.toml` (incluidas dev y target-specific cuando el parser las ve); no es el grafo transitivo.

Resumen por clase: 5 esenciales, 11 de segunda capa, 18 candidatos genéricos, 51 privados/no copiar.

## 3. Acoplamientos por esencial y refactor SOLID mínimo

Principio aplicado (skill arquitectura-eficiencia): SOLID solo donde elimina un acoplamiento concreto y medible; nada de interfaces por ceremonia. Cada propuesta nombra el acoplamiento que mata.

### 3.1 `rackai-dsp` → `sinter-kit-dsp` (1.614 líneas)

- Acoplamiento: prácticamente nulo. Dependencia real: `libm`. `rackai-synth-api` solo en dev-dependencies (tests de curvas de referencia). 10 referencias textuales a «rackai», en comentarios/descripción.
- Renombrado: mecánico. Coste bajo (una pasada de búsqueda/reemplazo + revisar doc-comments).
- SOLID: ninguno necesario. Es primitivas puras zero-allocation (filtros ZDF/TPT, ADAA, osciladores, Hermite, drift). Responsabilidad única ya cumplida. No inventar traits sobre funciones libres.
- Riesgo: `src/analysis.rs` (835 líneas, más de la mitad del crate) conviene revisar si es análisis offline o primitiva RT; si es offline, feature `analysis` apagada por defecto para no inflar el núcleo. Verificar al copiar, no asumir.

### 3.2 `rackai-module-sdk` → `sinter-kit-module-sdk` (212 líneas)

- Acoplamiento: depende de `rackai-synth-api` (sin default features) solo por `StereoFrame`. Descripción menciona «RackAI/FM-1».
- Ya es el ejemplo bueno de segregación de interfaces: `ModuleCore` + capacidades `EventModule`, `AudioGeneratorModule`, `AudioEffectModule`, con `EventSink` de capacidad fija `no_alloc`. No tocar el diseño.
- SOLID mínimo: inversión de dependencia trivial — mover `StereoFrame` (un par de `f32`) a este crate o a un tipo propio `Frame` y que synth-api lo reexporte en rackai; así el SDK queda sin dependencias y puede ser la hoja del grafo. Alternativa aceptable: mantener la dependencia si synth-api entra antes; pero la hoja limpia es mejor para embedded.
- Duplicación a resolver: `ParamDescriptor` existe aquí (id/label/kind) y otro distinto en synth-api (name/rango/default/unidad). Al copiar, unificar vocabulario o declarar cuál es el canónico público; dos descriptores con el mismo nombre en crates hermanos es deuda de API desde el día uno.

### 3.3 `rackai-protocol` → `sinter-kit-protocol` (224 líneas)

- Acoplamiento: solo `serde`. Pero el contenido es de producto: `PerformanceCommand` incluye `MiniChordMatrix`, `MiniChordSharp`, `MiniChordHarp`, `PerformPad` y convenciones de pads GM/MPC; `RuntimeCommand`/`RuntimeSnapshot` modelan patrones/pistas de rackai. 7 referencias a «rackai» en doc-comments.
- SOLID mínimo: responsabilidad única por capas de vocabulario. Núcleo genérico (`TransportTelemetry`, comandos play/pause/bpm, snapshot observable) en el crate; comandos de performance específicos tras feature `performance` o fuera, en la aplicación. No crear traits: son tipos de datos POD serializables, y eso está bien.
- Renombrado: mecánico; revisar nombres que filtran producto (`program_id` 0..15 asume roster de 16; documentar como índice opaco o generalizar a `u16`).

### 3.4 `rackai-synth-api` → `sinter-kit-synth-api` (7.061 líneas)

El crate valioso y el acoplado. Dependencia externa única: `libm`. El acoplamiento es semántico, no de Cargo:

1. **`MpcEvent` y `EngineTarget` (event.rs, 1.295 líneas)**: el evento que recibe todo motor nombra el roster cerrado de instrumentos de rackai (VintageSampler, Mellotron, Fairlight, DrumSampler…) con `program_id` y nombres estables serializables. Copiarlo tal cual publica el catálogo privado de rackai como API pública y obliga a todo consumidor a conocerlo. Es el acoplamiento duro nº 1.
2. **`SynthEngine` gordo (engine.rs)**: ~20 métodos mezclando tres responsabilidades — render RT (`prepare/process_block/note_on/note_off/reset`), introspección de UI (`params/set_param/get_param/name`), presets (`factory_presets/load_preset/...`), envíos por voz a buses concretos del mixer de rackai (`process_extra_sends`, `process_extra_sends_fx34` nombran reverb/delay/chorus/eco espacial), entrada de audio (`feed_input`) y carga de muestras (`handle_sample_command`). Casi todo con default vacío, así que implementarlo es fácil; el problema es que el contrato público promete buses y conceptos de rackai.
3. **Módulos de apoyo mezclados con el contrato**: voces (`voice.rs` 562, `voice_mode.rs` 464), envolventes, LFO, mod matrix, smoother, pitch/tuning, pad sends, sample snapshot/command, measure. Útiles y genéricos en su mayoría, pero `pad_sends` y `sample_*` huelen a producto.
4. 70 referencias a «rackai» y 41 a «Mpc» en el crate.

Refactor SOLID mínimo, en orden de palanca:

- **Inversión de dependencias en el evento (DIP)**: el motor no debe conocer el roster. `process_block` recibe eventos genéricos de nota/parámetro/transporte con destino opaco (`EngineId(u16)` o genérico), y el enrutado por instrumento vive en el motor/host, no en el contrato. En la práctica: nuevo `EngineEvent` mínimo (NoteOn/NoteOff/Param/Transport/Custom) y `MpcEvent` se queda en rackai como tipo de aplicación que se traduce en la frontera. Esto elimina el acoplamiento al catálogo y es la única cirugía imprescindible.
- **Segregación de interfaces (ISP)**: partir `SynthEngine` en núcleo RT (`prepare/process_block/note_on/note_off/reset/active_voice_count/latency_samples`) y capacidades opcionales con traits separados: `Parameterized` (params/set/get), `PresetBank`, `AudioInput`, `SampleLoading`, `VoiceSends`. El host pide la capacidad que necesita; un oscilador de ejemplo implementa 6 métodos, no 20. Los envíos por voz dejan de nombrar buses de rackai: `process_sends(&mut [SendBus])` con buses opacos indexados, o fuera del contrato fundacional si el mixer público no los necesita aún.
- **Responsabilidad única (SRP) por módulos**: contrato (`engine`, `event`, descriptores) separado de utilidades DSP de apoyo (voice/envelope/lfo/smoother/mod_matrix), que pueden vivir en `sinter-kit-dsp` o en un módulo `voice` del mismo crate con feature. Decisión al copiar según quién consume qué; no crear crates nuevos por reflejo.
- Lo que **no** hacer: genéricos `SynthEngine<E: Event>` «por si acaso» si el evento genérico concreto basta; cada parámetro público es deuda de compatibilidad.

Coste estimado: renombrado mecánico bajo; cirugía de evento+trait, el grueso del trabajo de la fase fundacional, con tests de contrato (`engine_conformance.rs`, `rt_safety.rs`) copiados y adaptados como red.

### 3.5 `rackai-core` → no copiar tal cual (19.979 líneas)

- Acoplamiento duro: su `Cargo.toml` depende de ~40 crates internos: mixer, automation, patchbay, cv-gate, effects, midi-fx, sequencer, session, transport, sample-edit y **30 instrumentos** (drum-sampler, drum-synth, dfam, cs80, synthi, vintage-sampler, west-coast, wdf-drums, foley, neural-synth, drum-atlas, mellotron, fairlight, dubstep, piano, tube, bassline, 808bass, electric-piano, fm, wavetable, organ, rustysynth, minichord, juno, ms20, polisixy, cz, fomni-core, supra, vocoder). Externas: `cpal` (no Android), `rtrb`, `audio_thread_priority`; dev: `assert_no_alloc`, `hound`, `symphonia` (MPL-2.0).
- `instruments.rs` es un enum cerrado `Instrument` con una variante por motor de rackai y `as_engine()` con match exhaustivo: es el roster privado convertido en tipo. Junto a `MpcEvent`/`EngineTarget`, forma el triángulo de acoplamiento al catálogo.
- 633 referencias a «rackai», 258 a «Mpc». Ejemplos (17 ficheros, miles de líneas) son demos de producto: no copiar.
- Lo genérico y valioso dentro: grafo de audio (`audio_graph.rs`), stream cpal (`audio_stream.rs`), puertos de comandos por preocupación con rtrb (`ports.rs`: ya segregados — `AudioCommandPort`, `SampleCommandPort`, `AutomationCommandPort`, `PatchBayCommandPort`, `TransportCommandPort`, `TelemetryPort`), reclaimers de liberación diferida, `level_meter`, `callback_load`, denormales, PDC, master bus, insert chain, render pool. Eso es un motor RT serio y es justo lo que un starter necesita.
- SOLID mínimo si entra: **inversión de dependencias en el registro** — el motor posee `Vec<Box<dyn SynthEngine>>` (o slots genéricos) y la aplicación registra sus instrumentos; desaparece el enum cerrado y con él las 30 dependencias. La variante `External(Box<dyn SynthEngine>)` ya demuestra que el patrón funciona dentro del propio código. Los puertos ya están segregados; se copian tal cual renombrando tipos de comando que nombren producto (sample control de drum, synth LFO con destinos amp/cutoff/pan).
- Alternativa: `sinter-kit-engine` fino nuevo (stream + grafo + puertos + reclaimers + telemetría, ~3.000–5.000 líneas seleccionadas) y dejar fuera sample control plane, insert chain acoplada a efectos de rackai, synth LFO y demos. Recomendada frente a copiar 20k líneas y podar.
- Decisión de Pelayo: motor fino extraído, copia podada de core, o core fuera de la v1 y starter solo con contratos+DSP+mixer.

### 3.6 Segunda capa: acoplamientos a vigilar

- `mixer` y `automation`: limpios (solo synth-api). Automation ya invierte con `AutomationSink`. Copia mecánica tras synth-api.
- `sequencer`: synth-api+serde; 36 referencias a «Mpc» (PPQN/swing estilo MPC en nombres/comentarios). Renombrar vocabulario, no solo el crate.
- `midi-bus`: traduce a `MpcEvent` (72 referencias): depende de la cirugía de evento de synth-api; entra después de ella. `midir` opcional tras feature, bien hecho.
- `patchbay`: depende de `automation` y `cv-gate` (candidato genérico de 212 líneas: entra con él o se absorbe). Ya tiene `PatchBaySink`.
- `session`: depende de `sequencer`, `linear-arranger` y `motion` (candidatos): o entran los tres o session se reescribe fino.
- `transport`: orquestador que posee session+sequencer+arpeggiator+note-repeat+chord-scales+minichord+motion+linear-arranger y emite `MpcEvent` a core. Es composición de producto; como starter vale más un ejemplo de composición que el crate tal cual.
- `effects`: 24.015 líneas, fundsp+fft-convolver+resample+nam+rtrb. `rackai-nam` es runtime de capturas NAM (genérico en teoría, pero es otro producto). Entrar por módulos seleccionados con feature por efecto; no volcar la suite.
- `project`: formato de proyecto de rackai (depende de drum-sampler, pad-matrix, motion, linear-arranger, sample-edit). Publicarlo congela un formato privado; último o nunca.
- `sample-edit`/`resample`: hojas limpias (hound/timestretch, rubato/audioadapter-buffers). Revisar licencia de `timestretch` antes de publicar.

## 4. Riesgos de publicación

- **Secretos**: grep de patrones obvios (`api_key`, `secret`, `password`, `private_key`, cabeceras PEM, tokens `ghp_`/`github_pat_`/`sk-`) sobre los 16 crates esencial+segunda capa: **sin hallazgos**. No verificado: historial git, binarios omitidos, ficheros fuera de `crates/`. Antes de publicar el repo con código copiado: escaneo de historial de la copia (la copia nace sin historial, así que el riesgo es solo lo que entre en los ficheros copiados).
- **Samples/presets de terceros**: en los esenciales no hay `include_str!/include_bytes!` ni assets (solo `.rs`/`.toml`/`.md`); los presets viven en los instrumentos, que no se copian. `FactoryPreset` es solo el tipo. Riesgo bajo en fundacionales; alto si algún día entran instrumentos (kits sin licencia acreditada, presets Casio CZ, bancos Mellotron/CMI: ya auditado el 2026-12-13, siguen fuera).
- **Licencias de dependencias**: el workspace declara MIT y `deny.toml` prohíbe copyleft con excepciones MPL-2.0 concretas (`audio_thread_priority`, `symphonia` y familia, `option-ext`). Para Sinter Kit dual MIT OR Apache-2.0: `libm`, `serde`, `rtrb`, `cpal`, `midir`, `hound`, `rubato` son permisivas conocidas; **sin verificar una a una en esta auditoría**: `timestretch`, `fft-convolver`, `fundsp`, `audioadapter-buffers`, `assert_no_alloc` (dev). `audio_thread_priority` es MPL-2.0: compatible como dependencia, pero debe declararse en NOTICE y no copiarse su código. `symphonia` solo dev/ejemplo: fuera de la copia.
- **Procedencia dudosa dentro de esenciales**: no se vieron cabeceras de terceros en lo leído; los algoritmos DSP (ZDF/TPT, ADAA, Hermite) son literatura pública implementada en casa según descripciones. Sin verificar: autoría línea a línea y si algún módulo se portó de otro proyecto sin acreditar (el `AGENTS.md` del snapshot exige acreditar ports; el caso conocido, MiniChord BSD-3, está fuera de los esenciales).
- **Marcas y nombres**: `MpcEvent`, «estilo MPC», nombres de instrumentos en `EngineTarget` y descripciones con marcas (Casio, Moog, Roland…) no deben entrar en la API pública; la cirugía de §3.4 los elimina de raíz. En segunda capa, limpiar doc-comments con marcas.
- **Email personal**: los commits de rackai llevan el email de Pelayo; la copia debe nacer con autoría y NOTICE propios, sin arrastrar historial.

## 5. Plan de copia por fases (hojas primero)

Regla de oro: cada fase compila y testea **fuera** del workspace de rackai, en el repo Sinter-kit, antes de empezar la siguiente. Nada se sube sin sí de Pelayo por fase (aprobación con coste).

| Fase | Contenido | Criterio de aceptación |
|---|---|---|
| 0. Re-verificación | Repetir inventario sobre main actual de rackai (o aceptar snapshot por escrito); fijar nombres y licencia | Diff de inventario declarado; decisiones §6 cerradas |
| 1. Hojas | `sinter-kit-dsp`, `sinter-kit-module-sdk` (con `StereoFrame` propio), `sinter-kit-protocol` podado | `cargo test` verde standalone; grep `rackai`/`Mpc` = 0 salvo atribución en NOTICE; sin dependencias internas |
| 2. Contrato | `sinter-kit-synth-api` con `EngineEvent` genérico, `SynthEngine` segregado, descriptores unificados | Tests de contrato y RT copiados en verde; un motor de ejemplo de <100 líneas implementa solo el núcleo; cero nombres de instrumento en la API |
| 3. Segunda capa limpia | `mixer`, `automation`, `sequencer`, `resample`, `sample-edit`, `midi-bus` sobre el evento nuevo | Tests verdes; ejemplo que toca una nota por MIDI-bus → sequencer → mixer sin rackai |
| 4. Motor fino | `sinter-kit-engine`: stream cpal, grafo, puertos rtrb, reclaimers, telemetría, master bus; registro abierto `Box<dyn SynthEngine>` | Test de cero asignaciones en `process_block` en verde; bounce offline = mismo camino que directo; ejemplo standalone suena |
| 5. Opcionales | `patchbay`+`cv-gate`, `session`/`transport` finos, módulos de `effects` seleccionados | Cada uno con su sí; ninguno bloquea la v1 |
| Nunca (sin decisión nueva) | Instrumentos, samples, presets, studio, project format, forge, MCP, android, web | — |

Renombrado: `rackai-<x>` → `sinter-kit-<x>` salvo `core` → `sinter-kit-engine` (core no dice nada y colisiona con el núcleo de UI ya diseñado). Coste mecánico total estimado: bajo en hojas (decenas de referencias), medio en synth-api/sequencer/midi-bus (vocabulario MPC), alto solo si se intentara core tal cual (633 referencias + 30 dependencias), que es lo que el plan evita.

## 6. Decisiones para Pelayo

1. **Alcance exacto de esenciales**: ¿fundacionales = dsp + module-sdk + protocol + synth-api (recomendado), con mixer/automation/sequencer en segunda oleada? ¿O entra también effects por módulos desde el principio?
2. **Core**: ¿motor fino extraído `sinter-kit-engine` (recomendado), copia podada de `rackai-core`, o sin motor en v1?
3. **Nombres**: ¿`sinter-kit-*` para todo y `sinter-kit-engine` para el motor? ¿O prefijo más corto para crates de audio (`sinter-audio-*`)?
4. **Evento genérico**: ¿aceptas que `MpcEvent`/`EngineTarget` no entren y el contrato público use evento genérico con destino opaco? Es la cirugía que hace publicable el resto; rackai seguiría usando su `MpcEvent` internamente traduciendo en la frontera.
5. **Fuente**: ¿copiar desde este snapshot antiguo o re-auditar contra main actual antes de la fase 1 (recomendado)?
6. **Licencia de lo copiado**: dual MIT OR Apache-2.0 como el resto de Sinter Kit, con NOTICE de origen rackai.

## Apéndice A. Inventario completo del snapshot (85 crates)

Líneas = líneas Rust del crate incluyendo tests/ejemplos. Dependencias = declaradas directas en su `Cargo.toml`. Descripción truncada a 110 caracteres.

| Crate | Clase | Líneas | Dependencias directas | Descripción |
|---|---|---:|---|---|
| `rackai-808bass` | privado/no copiar | 1222 | `rackai-synth-api`, `rackai-dsp`, `rackai-module-sdk`, `libm` | Sintetizador monofónico de bajo 808 (TR-808 kick-as-bass): senoide subgrave afinable, envolvente de pitch perc |
| `rackai-ableton-link` | candidato genérico (no copiar aún) | 83 | `rackai-synth-api` | Sincronización de tempo, compás y fase de red estilo Ableton Link para rackai-rs |
| `rackai-amp-android` | privado/no copiar | 3421 | `rackai-synth-api`, `rackai-effects`, `rackai-nam`, `rackai-android-params`, `rtrb`, `jni`, `assert_no_alloc`, `serde_json` | App de ampli de guitarra para móvil: entrada de micro/interfaz USB, puerta de ruido, captura Neural Amp Modele |
| `rackai-android` | privado/no copiar | 1184 | `rackai-synth-api`, `rackai-bassline`, `rackai-drum-synth`, `rackai-effects`, `rackai-android-params`, `rtrb`, `jni`, `serde_json` | Rack estilo ReBirth (2x TB-303 + TR-808 + TR-909) sobre los motores de rackai, con puente JNI para Android |
| `rackai-android-params` | privado/no copiar | 235 | `rackai-synth-api`, `serde_json` | Descriptores de parámetros de motores y efectos de rackai como JSON para el editor de parámetros de las apps A |
| `rackai-app` | candidato genérico (no copiar aún) | 1148 | `rackai-core`, `rackai-midi-fx`, `rackai-synth-api`, `rackai-mixer`, `rackai-automation`, `rackai-patchbay`, `rackai-settings`, `rackai-transport`, `rackai-project`, `rackai-drum-sampler`, `rackai-piano-synth`, `rackai-tube-synth`, `rackai-bassline`, `rackai-808bass`, `rackai-electric-piano`, `rackai-fm-synth`, `rackai-wavetable-synth`, `rackai-organ-synth`, `rackai-rustysynth`, `rackai-minichord`, `rackai-supra`, `rackai-vocoder`, `rtrb`, `serde`, `serde_json` | Composición de la aplicación: ensambla settings + motor + transporte + canales para cualquier frontend (Tauri, |
| `rackai-arpeggiator` | candidato genérico (no copiar aún) | 715 | `rackai-synth-api`, `rackai-chord-scales` | Motor de arpegiador polifónico analógico y rítmico estilo MPC / Moog para rackai-rs |
| `rackai-arpeggio-lab` | privado/no copiar | 600 | — | Arpeggio Lab: arpegiador con patrón rítmico de pasos (silencios, ligaduras, acentos, octava por paso) separado |
| `rackai-arrange` | candidato genérico (no copiar aún) | 526 | `serde` | Matemáticas de la vista Arrange: clips, recortes, warp y compilación del timeline a lanzamientos del motor |
| `rackai-automation` | segunda capa | 1153 | `rackai-synth-api` | Sistema de automatización de parámetros (lanes/eventos + reproductor en tiempo real) para rackai-rs (Gap 1: MP |
| `rackai-bassline` | privado/no copiar | 1656 | `rackai-dsp`, `rackai-synth-api`, `rackai-module-sdk`, `libm` | Sintetizador monofónico de bajo estilo TB-303 con circuito de Slide, Accent y filtro Diode Ladder |
| `rackai-chord-scales` | candidato genérico (no copiar aún) | 3488 | `rackai-synth-api` | Generador armónico de acordes (Chord Mode) y cuantizador de escalas musicales (Scale Lock) estilo MPC Key 32 |
| `rackai-clip-player` | candidato genérico (no copiar aún) | 1101 | `rackai-synth-api`, `rtrb` | Reproductor de clips de audio por pista (Session View estilo Ableton) con grabación de la entrada, lock-free |
| `rackai-core` | esencial | 19979 | `rackai-synth-api`, `rackai-mixer`, `rackai-automation`, `rackai-patchbay`, `rackai-cv-gate`, `rackai-effects`, `rackai-midi-fx`, `rackai-sequencer`, `rackai-session`, `rackai-drum-sampler`, `rackai-drum-synth`, `rackai-dfam`, `rackai-cs80`, `rackai-synthi`, `rackai-vintage-sampler`, `rackai-west-coast`, `rackai-wdf-drums`, `rackai-foley`, `rackai-neural-synth`, `rackai-drum-atlas`, `rackai-mellotron`, `rackai-fairlight`, `rackai-dubstep-synth`, `rackai-sample-edit`, `rackai-piano-synth`, `rackai-tube-synth`, `rackai-bassline`, `rackai-808bass`, `rackai-electric-piano`, `rackai-fm-synth`, `rackai-wavetable-synth`, `rackai-organ-synth`, `rackai-rustysynth`, `rackai-minichord`, `rackai-juno-synth`, `rackai-ms20-synth`, `rackai-polisixy`, `rackai-cz-synth`, `rackai-fomni-core`, `rackai-supra`, `rackai-vocoder`, `rackai-transport`, `audio_thread_priority`, `rtrb`, `cpal`, `rackai-dsp`, `assert_no_alloc`, `hound`, `rackai-resample`, `rackai-tr909`, `rackai-chord-scales`, `rackai-arpeggio-lab`, `rackai-arpeggiator`, `symphonia` | Motor de audio en tiempo real, mezclador con 8 submixes estéreo y streaming vía cpal |
| `rackai-cs80` | privado/no copiar | 1077 | `rackai-synth-api`, `rackai-dsp`, `rackai-module-sdk`, `libm` | Sintetizador polifónico estilo Yamaha CS-80 (1977): dos canales por voz, cascada HPF+LPF, ring modulator con n |
| `rackai-cv-gate` | candidato genérico (no copiar aún) | 212 | `rackai-synth-api` | Módulo de control de voltaje analógico virtual (CV/Gate & Sync) estilo 4 salidas CV/Gate del Akai MPC Key 32 |
| `rackai-cz-synth` | privado/no copiar | 5180 | `rackai-synth-api` | Sintetizador de distorsión de fase estilo Casio CZ-101 (dos líneas DCO/DCW/DCA con envolventes de 8 pasos, DLF |
| `rackai-dfam` | privado/no copiar | 2174 | `rackai-synth-api`, `rackai-dsp`, `serde`, `hound`, `rackai-wdf-drums` | Moog DFAM (Drummer From Another Mother) authentic analog semi-modular percussion synthesizer |
| `rackai-drum-atlas` | privado/no copiar | 10494 | `rackai-neural`, `rackai-synth-api`, `assert_no_alloc`, `hound`, `rackai-dubstep-synth`, `serde_json` | Neural drum synth: a conditional flow-matching network draws a fresh synthesis genome for every hit from 2D so |
| `rackai-drum-sampler` | privado/no copiar | 7020 | `rackai-dsp`, `rackai-resample`, `rackai-synth-api`, `rackai-sample-edit`, `rackai-drum-synth`, `serde`, `hound`, `soundfont`, `rustysynth`, `fundsp`, `rackai-effects`, `rackai-808bass`, `rackai-ms20-synth` | Motor de sampler de percusión estilo MPC con capas, tuning, envolventes AHDSR y filtros |
| `rackai-drum-synth` | privado/no copiar | 5485 | `rackai-dsp`, `rackai-synth-api`, `rackai-module-sdk`, `serde`, `libm`, `serde_json`, `hound` | Sintetizador de batería analógico virtual con 8 partes y algoritmos de percusión reasignables por parte, inspi |
| `rackai-dsp` | esencial | 1614 | `libm`, `rackai-synth-api` | Shared zero-allocation DSP primitives: ZDF/TPT filters, ADAA waveshapers, complex oscillators, 4-point Hermite |
| `rackai-dubstep-synth` | privado/no copiar | 12910 | `rackai-synth-api`, `rackai-dsp`, `rtrb`, `rackai-mellotron`, `rackai-nam`, `rackai-resample`, `assert_no_alloc`, `hound`, `rackai-neural-synth` | Sintetizador de bass music (growl, screech, reese): unísono de dientes de sierra, FM con feedback, waveshaper, |
| `rackai-effects` | segunda capa | 24015 | `rackai-synth-api`, `rackai-module-sdk`, `libm`, `fundsp`, `fft-convolver`, `rackai-resample`, `rackai-nam`, `rtrb`, `assert_no_alloc` | Suite de efectos de estudio para rackai-rs (Reverb, Delay estéreo, Filtros, Compresor) potenciada por fundsp |
| `rackai-electric-piano` | privado/no copiar | 1277 | `rackai-dsp`, `rackai-synth-api` | Sintetizador de modelado físico de pianos eléctricos clásicos estilo Stage EP / Rhodes Mark I |
| `rackai-embedded-runtime` | candidato genérico (no copiar aún) | 1387 | `rackai-synth-api`, `rackai-module-sdk`, `assert_no_alloc`, `rackai-fomni-core` | Minimal no_std + no_alloc runtime prototype for AudioInstrument scheduling and block rendering |
| `rackai-fairlight` | privado/no copiar | 2858 | `rackai-dsp`, `rackai-synth-api`, `serde`, `serde_json` | Fairlight CMI Series IIx / III: sampler digital de doble registro con biblioteca CMI original (cmi-samples), s |
| `rackai-flamenco` | privado/no copiar | 2661 | `rackai-effects`, `rtrb`, `assert_no_alloc` | Flamenco Rhythm Machine: máquina de compás flamenco con 24 canales simultáneos sintetizados en Rust (palmas, c |
| `rackai-fm-synth` | privado/no copiar | 11307 | `rackai-synth-api`, `rackai-module-sdk`, `libm`, `rackai-effects`, `rackai-mixer`, `assert_no_alloc`, `hound` | Sintetizador FM polifónico de 4 operadores con retroalimentación y modulación cruzada inspirado en OPx4 |
| `rackai-fm1-android` | privado/no copiar | 927 | `rackai-synth-api`, `rackai-fomni-core`, `jni`, `assert_no_alloc` | Emulador del hardware M-VAVE FM-1 para Android: carcasa con teclas, botones y encoders que ejecuta el mismo nú |
| `rackai-fm1-emu-android` | privado/no copiar | 850 | `fm1-core`, `fm1-soc`, `rtrb`, `jni` | Ejecuta firmwares compilados del M-VAVE FM-1 (.fwsc) en Android con el emulador fm1-emu: audio, LCD, teclas, e |
| `rackai-foley` | privado/no copiar | 4989 | `rackai-synth-api`, `hound`, `rackai-effects`, `rackai-drum-synth`, `rackai-fm-synth`, `rackai-electric-piano`, `rackai-wavetable-synth`, `rackai-bassline`, `rackai-dfam`, `rackai-west-coast`, `rackai-supra`, `rackai-808bass`, `rackai-cs80`, `rackai-juno-synth`, `rackai-organ-synth`, `rackai-neural-synth`, `rackai-mellotron`, `rackai-fairlight`, `rackai-cz-synth`, `rackai-ms20-synth`, `rackai-sample-edit` | Kit Foley de 8 pads sintetizado: madera, metal, cristal, piel, plástico y piedra con un banco modal de resonad |
| `rackai-fomni-core` | privado/no copiar | 5691 | `rackai-synth-api`, `rackai-module-sdk`, `rtrb`, `assert_no_alloc` | Núcleo Omnichord compartido (no_std + no_alloc) estilo fm1-fomni: dominio musical determinista y motor de audi |
| `rackai-forge` | privado/no copiar | 8250 | `serde`, `serde_json`, `rackai-fomni-core`, `rackai-rebirth-core` | RackAI Forge: Instrument IR, library, control mapping, preset model, and FM-1 FWSC firmware builder |
| `rackai-groovebox` | privado/no copiar | 2189 | `rackai-synth-api`, `rackai-effects`, `rackai-bassline`, `rackai-fm-synth`, `rackai-electric-piano`, `rackai-minichord`, `rackai-drum-synth`, `rackai-android-params`, `rtrb`, `jni`, `serde_json` | Groovebox de 8 pistas para móvil (secuenciador con parameter locks, probabilidad y ratchet, envíos de reverb y |
| `rackai-juno-synth` | privado/no copiar | 2281 | `rackai-arpeggiator`, `rackai-dsp`, `rackai-synth-api` | Roland Juno-60 / Juno-106 DCO polyphonic synthesizer with IR3109 ZDF filter and BBD chorus for rackai-rs |
| `rackai-keybed-processor` | candidato genérico (no copiar aún) | 181 | `rackai-synth-api` | Procesador de teclado de 32 teclas, curvas de velocidad, transposición y ruedas de Pitch/Modulación estilo MPC |
| `rackai-linear-arranger` | candidato genérico (no copiar aún) | 279 | `rackai-synth-api`, `rackai-sequencer`, `serde` | Organizador lineal de canciones (Song Arranger Timeline) y pistas de audio para rackai-rs |
| `rackai-mcp` | privado/no copiar | 5775 | `rackai-transport`, `rackai-protocol`, `rackai-app`, `rackai-settings`, `rackai-synth-api`, `rackai-session`, `rackai-sequencer`, `rackai-core`, `rackai-dsp`, `rackai-effects`, `rtrb`, `rackai-minichord`, `rackai-juno-synth`, `rackai-ms20-synth`, `rackai-polisixy`, `rackai-cz-synth`, `rackai-motion`, `rmcp`, `axum`, `schemars`, `serde`, `serde_json`, `tokio`, `anyhow`, `mcp-embedded-ui`, `reqwest`, `tower-http` | Servidor MCP (Model Context Protocol) que expone el secuenciador de rackai — edición de patrones y encolado de |
| `rackai-mellotron` | privado/no copiar | 2011 | `rackai-synth-api`, `rackai-dsp`, `serde`, `serde_json` | Mellotron M400 / MkII / M4000D de 3 pistas de cinta (A/B/C) con los 18 bancos de muestras de mellotron_samples |
| `rackai-midi-bus` | segunda capa | 1872 | `rackai-synth-api`, `midir` | Bus de entrada MIDI real (USB/DIN): traduce mensajes MIDI a MpcEvent; la I/O de puertos físicos es opt-in vía  |
| `rackai-midi-fx` | candidato genérico (no copiar aún) | 4083 | `rackai-synth-api`, `rackai-arpeggiator`, `rackai-arpeggio-lab`, `rackai-chord-scales` | MIDI FX en tiempo real por pista (arpegiador, acordes, escala, eco de notas, velocidad, probabilidad) para rac |
| `rackai-midi-tools` | candidato genérico (no copiar aún) | 2579 | `rackai-arrange`, `rackai-chord-scales`, `rackai-sequencer`, `serde`, `serde_json` | Generadores MIDI sobre clips (Stacks con bancos JSON propios y Seed melódico), inspirados en las herramientas  |
| `rackai-minichord` | privado/no copiar | 3827 | `rackai-chord-scales`, `rackai-synth-api`, `rackai-effects`, `fundsp`, `serde`, `serde_json`, `hound` | Motor de control del MiniChord (BenjaminPoilve/MiniChord, firmware BSD-3-Clause; diseños de hardware bajo CC B |
| `rackai-mixer` | segunda capa | 1731 | `rackai-synth-api`, `libm` | Mesa de mezclas digital en tiempo real para rackai-rs: canales, 8 submixes estéreo, bus master, paneo de igual |
| `rackai-module-sdk` | esencial | 212 | `rackai-synth-api` | no_std + no_alloc module contracts (ModuleDescriptor, capability traits, ports, params, resources) for RackAI/ |
| `rackai-motion` | candidato genérico (no copiar aún) | 636 | `rackai-synth-api`, `serde` | Grabación continua y por pasos (Motion Recording) + Motion Designer estilo para rackai-rs |
| `rackai-ms20-synth` | privado/no copiar | 1617 | `rackai-dsp`, `rackai-synth-api` | Monosintetizador semimodular estilo Korg MS-20 (VCO doble con ring mod, filtros HPF+LPF Sallen-Key con peak, E |
| `rackai-nam` | privado/no copiar | 2798 | `serde`, `serde_json`, `assert_no_alloc` | Pure-Rust, allocation-free sample-by-sample runtime for Neural Amp Modeler (.nam) captures: WaveNet and LSTM a |
| `rackai-neural` | privado/no copiar | 1596 | `serde`, `serde_json`, `rtrb`, `assert_no_alloc` | Pure-Rust, allocation-free streaming inference (Dense, GRU, causal dilated Conv1d) for small PyTorch-trained n |
| `rackai-neural-synth` | privado/no copiar | 3081 | `rackai-neural`, `rackai-dsp`, `rackai-synth-api`, `serde`, `serde_json`, `assert_no_alloc`, `hound` | Neural instrument: renders per-frame network controls (partials with inharmonicity, band-filtered noise, modal |
| `rackai-note-repeat` | candidato genérico (no copiar aún) | 240 | `rackai-synth-api` | Motor de repetición de notas sincronizado al reloj (Note Repeat) estilo MPC con subdivisiones de tiempo y swin |
| `rackai-omnichord` | privado/no copiar | 1216 | `rackai-synth-api`, `rackai-bassline`, `rackai-minichord`, `rackai-drum-synth`, `rackai-android-params`, `rtrb`, `jni`, `serde_json` | Clon de Omnichord para móvil: placa de rasgueo, matriz de acordes 7x3, ritmos con bajo y acordes automáticos,  |
| `rackai-organ-synth` | privado/no copiar | 1916 | `rackai-synth-api`, `rackai-module-sdk`, `libm` | Emulación de órgano de rueda de tonos Tonewheel B3 con 9 barras armónicas (Drawbars) y simulación de altavoz g |
| `rackai-pad-matrix` | candidato genérico (no copiar aún) | 182 | `rackai-synth-api`, `serde` | Lógica de asignación de pads en 8 bancos independientes (A-H, 128 pads totales) estilo Akai MPC |
| `rackai-patchbay` | segunda capa | 1409 | `rackai-automation`, `rackai-cv-gate` | Patch bay virtual de modulación control-rate: cables entre fuentes (CV/Gate, LFO, Envolvente) y ParamTarget, e |
| `rackai-piano-synth` | privado/no copiar | 1082 | `rackai-dsp`, `rackai-synth-api` | Motor de síntesis de piano acústico y físico de alta fidelidad para rackai-rs |
| `rackai-plugin-host` | candidato genérico (no copiar aún) | 3798 | `rackai-synth-api`, `rackai-effects`, `clack-host`, `clack-extensions`, `vst3-host`, `objc2`, `objc2-app-kit`, `objc2-foundation`, `libc`, `audio_thread_priority`, `clack-plugin` | Alojamiento de plugins CLAP (clack, MIT/Apache-2.0) y VST3 (vst3-host, MIT) como instrumentos SynthEngine e in |
| `rackai-pocket` | privado/no copiar | 1415 | `rackai-synth-api`, `rackai-effects`, `rackai-drum-synth`, `rackai-android-params`, `rtrb`, `jni`, `serde_json` | Pocket sampler/groovebox para móvil: 16 pads (batería sintética y samples grabables), secuenciador de 16 pasos |
| `rackai-polisixy` | privado/no copiar | 2724 | `rackai-dsp`, `rackai-synth-api`, `rackai-module-sdk`, `libm`, `hound` | Sintetizador polifónico programable de 6 voces estilo Korg Polysix: VCO con sub-oscilador y PWM, VCF de 4 polo |
| `rackai-project` | segunda capa | 1519 | `rackai-sequencer`, `rackai-drum-sampler`, `rackai-pad-matrix`, `rackai-linear-arranger`, `rackai-sample-edit`, `rackai-motion`, `serde`, `serde_json`, `directories` | Persistencia de sesión completa (Guardar/Cargar Proyecto) para rackai-rs: patrones, mezcla, pads y banco de mu |
| `rackai-protocol` | esencial | 224 | `serde` | Protocolo agnóstico de frontend para el runtime musical de rackai |
| `rackai-qlink-allocator` | candidato genérico (no copiar aún) | 115 | `rackai-synth-api` | Gestor dinámico de asignación y mapeo para los 4 codificadores rotativos Q-Link estilo MPC |
| `rackai-rebirth-core` | privado/no copiar | 268 | — | ReBirth settings block (no_std): the part of the FM-1 firmware image that RackAI Forge rewrites to configure a |
| `rackai-resample` | segunda capa | 190 | `rubato`, `audioadapter-buffers` | Remuestreo de alta calidad (sinc) para el hilo de control, respaldado por rubato |
| `rackai-rustysynth` | privado/no copiar | 747 | `rackai-synth-api`, `rustysynth`, `serde` | Sintetizador SoundFont 2 (.sf2) polifónico multi-instrumento (pianos, cuerdas, bajos, etc.) basado en rustysyn |
| `rackai-sample-edit` | segunda capa | 953 | `hound`, `timestretch` | Utilidades de carga (WAV real vía hound) y edición de muestra estilo MPC: Trim, Loop, Normalize, Reverse, Fade |
| `rackai-sequencer` | segunda capa | 2467 | `rackai-synth-api`, `serde` | Motor de secuenciación PPQN, cuantización y swing estilo MPC para rackai-rs |
| `rackai-session` | segunda capa | 712 | `rackai-sequencer`, `rackai-linear-arranger`, `rackai-motion` | Estado de sesión headless (pistas, banco de patrones, arreglo) compartido por los frontends rackai-gui y racka |
| `rackai-settings` | candidato genérico (no copiar aún) | 185 | `serde`, `toml`, `directories` | Gestor de configuración y preferencias del DAW rackai-rs: latencia, audio I/O, MIDI y persistencia TOML |
| `rackai-studio` | privado/no copiar | 22174 | `rackai-app`, `rackai-arrange`, `rackai-midi-tools`, `rackai-core`, `rackai-dsp`, `rackai-fm-synth`, `rackai-vintage-sampler`, `rackai-wavetable-synth`, `rackai-foley`, `rackai-ms20-synth`, `rackai-polisixy`, `rackai-cz-synth`, `rackai-neural-synth`, `rackai-drum-atlas`, `rackai-drum-synth`, `rackai-wdf-drums`, `rackai-mellotron`, `rackai-fairlight`, `rackai-dubstep-synth`, `rackai-forge`, `base64`, `rackai-vocoder`, `rackai-rustysynth`, `rackai-synth-api`, `rackai-transport`, `rackai-sequencer`, `rackai-session`, `rackai-mixer`, `rackai-effects`, `rackai-nam`, `rackai-project`, `rackai-midi-bus`, `rackai-mcp`, `rackai-settings`, `rackai-sample-edit`, `rackai-resample`, `rackai-clip-player`, `rackai-drum-sampler`, `rackai-keybed-processor`, `rackai-qlink-allocator`, `rackai-minichord`, `rackai-fomni-core`, `rackai-synthi`, `rackai-dfam`, `rackai-chord-scales`, `rackai-midi-fx`, `rackai-plugin-host`, `rackai-patchbay`, `rackai-automation`, `serde`, `serde_json`, `tokio`, `rtrb`, `ts-rs`, `libc` | Backend de la estación de trabajo: motor alojado, catálogo, proyectos, render offline, MIDI, interpretación en |
| `rackai-supra` | privado/no copiar | 2858 | `rackai-dsp`, `rackai-synth-api`, `wide` | Super Sintetizador Híbrido Techno/VA con Supersaw 7x, Poly-Mod, filtros conmutables (SSM2044, CEM3320, 303, Co |
| `rackai-synth-api` | esencial | 7061 | `libm` | Contratos DSP, traits de síntesis, eventos MPC y gestión polifónica de voces para rackai-rs |
| `rackai-synthi` | privado/no copiar | 1078 | `rackai-synth-api`, `rackai-dsp` | Sintetizador semimodular estilo EMS VCS3 / Synthi A (1969): 3 osciladores con rango subsónico, ruido coloreado |
| `rackai-tr909` | privado/no copiar | 321 | `rackai-synth-api`, `rackai-module-sdk`, `rackai-drum-synth` | TR-909 minimalista para FM-1 (bombo, caja, rim, charles cerrado/abierto): un oscilador por voz y un ruido filt |
| `rackai-transport` | segunda capa | 4956 | `rackai-protocol`, `rackai-synth-api`, `rackai-session`, `rackai-sequencer`, `rackai-arpeggiator`, `rackai-note-repeat`, `rackai-minichord`, `rackai-chord-scales`, `rackai-linear-arranger`, `rackai-motion`, `rtrb` | Orquestador headless de transporte, secuenciador y disparo de notas (performance): posee Session/SequencerCloc |
| `rackai-tube-synth` | privado/no copiar | 4078 | `rackai-dsp`, `rackai-synth-api` | Sintetizador polifónico analógico sustractivo con osciladores anti-aliasing, filtro ladder 24dB y calidez a vá |
| `rackai-tui` | privado/no copiar | 5258 | `rackai-app`, `rackai-synth-api`, `rackai-core`, `rackai-mixer`, `rackai-drum-sampler`, `rackai-piano-synth`, `rackai-tube-synth`, `rackai-settings`, `rackai-session`, `rackai-linear-arranger`, `rackai-transport`, `rackai-sequencer`, `rackai-arpeggiator`, `rackai-chord-scales`, `rackai-bassline`, `rackai-808bass`, `rackai-electric-piano`, `rackai-fm-synth`, `rackai-wavetable-synth`, `rackai-organ-synth`, `rackai-rustysynth`, `rackai-minichord`, `rackai-sample-edit`, `rackai-supra`, `rackai-midi-bus`, `ratatui`, `crossterm`, `rtrb` | Interfaz de terminal (TUI) y renderizado de pantallas de hardware embebidas para el DAW rackai-rs |
| `rackai-vintage-sampler` | privado/no copiar | 1160 | `rackai-synth-api`, `rackai-dsp`, `rtrb` | Sampler retro estilo E-mu SP-1200 / Fairlight CMI IIx: PCM de 12 u 8 bits, reloj de reproducción variable por  |
| `rackai-vocoder` | privado/no copiar | 2956 | `rackai-synth-api`, `rustfft` | Vocoder de banco de filtros (channel vocoder): usa la entrada de audio capturada (mic/línea) como moduladora s |
| `rackai-vocoder-android` | privado/no copiar | 1795 | `rackai-synth-api`, `rackai-vocoder`, `rackai-minichord`, `rackai-android-params`, `rtrb`, `jni`, `serde_json`, `rustfft` | App de vocoder para móvil: graba la voz, secuencia acordes o notas como portadora y vocodea en tiempo real, so |
| `rackai-wavetable-synth` | privado/no copiar | 3104 | `rackai-dsp`, `rackai-synth-api`, `rtrb` | Sintetizador de tablas de ondas (Wavetable) con morphing dimensional inspirado en el motor Hype |
| `rackai-wdf-drums` | privado/no copiar | 1388 | `rackai-synth-api` | Bombo estilo TR-808 (puente en T) y caja estilo TR-909 (resonador + recorte por diodos) modelados con filtros  |
| `rackai-web` | privado/no copiar | 867 | `rackai-chord-scales`, `rackai-arrange`, `rackai-android-params`, `rackai-android`, `rackai-omnichord`, `rackai-pocket`, `rackai-groovebox`, `rackai-flamenco`, `rackai-vocoder-android`, `rtrb`, `rackai-midi-tools`, `serde`, `serde_json`, `wasm-bindgen` | API de teoría musical y arreglo para interfaces web: el mismo código Rust que el motor, compilado a WebAssembl |
| `rackai-west-coast` | privado/no copiar | 650 | `rackai-synth-api`, `rackai-dsp` | Sintetizador West Coast (Buchla 259 / Easel): generador complejo con FM y AM cruzadas, plegador de ondas sinus |