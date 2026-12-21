# Sinter Kit — Arquitectura del SDK + Framework (estilo Laravel)

Estado: borrador de arquitectura y hoja de ruta (2026-12-20).
Objetivo: definir cómo `Sinter-kit` evoluciona desde su SDK actual (14 crates) hasta un **SDK completo + Framework opinionado de audio en Rust** con el que se pueda construir **todo tipo de producto que existe hoy en `rackai-rs`** (DAW multipista, groovebox/MPC, sintetizadores, pedalboards/amplis NAM, racks de efectos, hardware embebido/LCD, plugins CLAP/VST3, apps web/WASM, Android, TUI y estudios controlables por MCP), sin copiar identidad, presets ni assets propietarios.

---

## 1. Tesis: dos capas que conviven sin estorbarse

Un desarrollador de audio tiene dos problemas distintos:
1. **Primitivas difíciles de hacer bien** (DSP sin aliasing, motor RT sin asignaciones ni locks, PDC, gestión de voces, UI hardware con luz coherente, exportación multiplataforma). Eso es el **SDK**.
2. **El pegamento repetitivo de toda app real** (cablear rings SPSC entre UI y audio, enlazar `panel.yaml` con parámetros/undo/automatización/MIDI learn/presets, montar transporte + mixer + persistencia + host de plugins + MCP, generar proyectos y artefactos). Eso es el **Framework**.

La analogía con **Laravel** es exacta y acotada:
- **El SDK** equivale a los componentes de bajo nivel (usables por separado, cero ceremonia, `no_std` donde aplica). Quien solo quiera `sinter-kit-dsp` o `sinter-kit-ui` no paga nada del framework.
- **El Framework (`sinter-kit-app` + `sinter-kit-cli`)** aporta encima:
  - **Convención sobre configuración** (estructura estándar de proyecto y manifiesto `sinter.toml`).
  - **App Kernel y *Service Providers***: enchufas capacidades (motor, mixer, transporte, automatización, MIDI, presets, plugin-host, MCP, persistencia) y el kernel cablea el flujo RT-safe y la fachada *headless* por ti.
  - **CLI tipo Artisan**: `new`, `make:*`, `dev`, `test:rt`, `test:golden`, `catalog`, `build`, `package`, `doctor`.
  - **Arquetipos oficiales**: empezar un instrumento, un efecto, una groovebox, un DAW o un firmware LCD en un comando.

### Reglas invariantes del repo (heredadas de `AGENTS.md`)
- **Máximo 300 líneas por fichero de código**, sin excepciones silenciosas (también al portar primitivas de `rackai-rs`: se parten por responsabilidad al traerlas).
- **SOLID donde reduzca acoplamiento real, nunca ceremonia.**
- **Núcleo Rust único; renderers y hosts sustituibles** (wgpu, WASM+Canvas2D, LCD, TUI; React/TS es carcasa fina sin lógica).
- **Real-time safety por construcción**: nada asigna, bloquea ni hace I/O en `process_block`; los buffers reemplazados se liberan en hilos *reclaimer*.
- **Licencia dual MIT OR Apache-2.0**, cero dependencias copyleft (GPL/LGPL/AGPL) y cero assets/presets/identidad de `rackai-rs`.

---

## 2. Mapa de capacidades `rackai-rs` → `Sinter-kit`

Auditoría de los ~105 crates de `rackai-rs` agrupados por capacidad. Se distingue qué **ya está en `Sinter-kit`**, qué **falta portar como primitiva genérica** y qué **queda fuera a propósito**.

### 2.1 DSP, síntesis, efectos y neural

| Capacidad en `rackai-rs` | Estado en `Sinter-kit` | Crate destino | Hueco concreto |
|---|---|---|---|
| Filtros ZDF, ADAA, drift, análisis, `oversample.rs` (2×/4×/8×) | **Existe** | `sinter-kit-dsp` | Aplicarlo sistemáticamente a todos los bloques (drift + oversampling + BLAMP triángulo). |
| Bloques de síntesis (sub, FM, wavetable, aditivo, granular, PD, físico, drums) | **Existe (base)** | `sinter-kit-dsp` (`blocks/`, `instruments/`) | Técnicas genéricas pendientes: resíntesis aditiva DFT, emisores granulares estéreo, escalado FM por operador, bancos wavetable band-limited procedurales. |
| Catálogo de efectos (`rackai-effects`, ~40 efectos) | **Parcial (35 defs)** | `sinter-kit-dsp` (`devices/`) | Completar bloques genéricos de mayor profundidad: FDN reverb, convolución IR (particionada RT-safe), limiter lookahead, EQ paramétrico multibanda, wah/auto-filter, tape delay. |
| Inferencia neural de amplis (`rackai-nam`) | **Existe** | `sinter-kit-nam` | Validado contra referencia; mantener paridad y añadir nodo estándar en `sinter-kit-graph`. |
| Inferencia neural genérica (`rackai-neural`, safetensors RT) | **Falta** | `sinter-kit-neural` (nuevo, opcional) | Runtime RT sin asignar para capas pequeñas (MLP/Conv1D/GRU) cargables desde safetensors. |
| Contratos de motor (`rackai-synth-api`: `SynthEngine`, voces, LFO, mod-matrix, `golden`, `presetgen`) | **Existe (casi completo)** | `sinter-kit-synth-api` | Falta `multimode` (componer N motores tras un selector con mapa de parámetros estable). |
| Módulos `no_std` y runtime embebido (`rackai-module-sdk`, `rackai-embedded-runtime`) | **Parcial** | `sinter-kit-module-sdk` | Falta arena estática, grafo modular `no_std` y secuenciador de escenas para hardware/MCU. |
| Resampling de calidad (`rackai-resample`) | **Falta** | `sinter-kit-dsp` (módulo `resample`) | Resampler síncrono/polifásico para clips, pitch-shift y cambio de sample rate. |

### 2.2 Motor RT, mezcla y grafo

| Capacidad en `rackai-rs` | Estado en `Sinter-kit` | Crate destino | Hueco concreto |
|---|---|---|---|
| Grafo de audio declarado + runtime RT | **Existe (mono/base)** | `sinter-kit-graph` | Falta enrutado CV/modulación por muestra, nodos polifónicos y registro abierto de nodos externos. |
| Host mínimo de instrumentos (`EngineHost`) | **Existe (161 líneas)** | `sinter-kit-engine` | Solo suma `Box<dyn SynthEngine>` en serie. |
| Motor multipista (`rackai-core`: pistas, buses, `insert_chain`, `master_bus`, `level_meter`, `analysis_tap`) | **Falta** | `sinter-kit-engine` (partido en módulos ≤300 líneas) | Pistas de audio/instrumento, cadena de insertos pre/post, envíos/retornos, master bus y medidores atómicos. |
| Compensación de latencia (`pdc.rs`, `device_latency.rs`) | **Falta** | `sinter-kit-engine` (`pdc.rs`) | Cálculo topológico de latencia por camino y líneas de retardo compensadas sin asignar en RT. |
| Seguridad RT avanzada (`denormal.rs`, `callback_load.rs`, `prepared_update_reclaimer.rs`, `sample_state_reclaimer.rs`, `render_pool.rs`) | **Falta** | `sinter-kit-engine` | Promoción RT de hilo, flush-to-zero denormals, telemetría de carga/overruns, reclaimers y pool multihilo de render. |
| Mezclador y enrutado (`rackai-mixer`, `rackai-patchbay`) | **Falta (solo modelo UI)** | `sinter-kit-engine` + `sinter-kit-logic` | Separar estado lógico de mezcla/routing del motor RT que aplica ganancias, pan, mute/solo y envíos. |
| Bounce / render offline (`rackai-core/render.rs`) | **Parcial (`render_check`)** | `sinter-kit-engine` (`render.rs`) | Render offline determinista de proyecto completo (stems, master, normalización, exportación WAV). |
| Reproductor de clips y edición de muestras (`rackai-clip-player`, `rackai-sample-edit`) | **Falta** | `sinter-kit-audio-io` o módulo en `sinter-kit-engine` + `sinter-kit-logic` | Streaming/disparo de clips con warp/loop, corte/fade/normalización y carga WAV/FLAC fuera del hilo RT. |

### 2.3 Composición, lógica musical y estado de proyecto

| Capacidad en `rackai-rs` | Estado en `Sinter-kit` | Crate destino | Hueco concreto |
|---|---|---|---|
| Tiempo musical, transporte, documento, undo, persistencia, `Note` | **Existe** | `sinter-kit-logic` | Falta máquina de estados completa de transporte (cambios de compás/bar-change, count-in, punch-in/out, snapshot lock-free al hilo RT). |
| Secuenciador (`rackai-sequencer`) | **Existe (básico)** | `sinter-kit-logic` (`sequencer/`) | Añadir polimetría por pista, condiciones de paso (probabilidad/ciclo/fill), importación/exportación MIDI y generadores (euclídeo ya existe; añadir generativo/Life opcional). |
| Automatización (`rackai-automation`: `lane`, `point`, `target`, `player`, gestos) | **Solo datos en `document.rs`** | `sinter-kit-logic` (`automation/`) | Falta `AutomationPlayer` (evaluación por bloque/muestra), modos Read/Touch/Latch/Write y coalescencia de gestos. |
| Arreglo lineal y sesión de clips (`rackai-arrange`, `rackai-linear-arranger`, `rackai-session`) | **Falta** | `sinter-kit-logic` (`arrange/`, `session/`) | Compilación de timeline a eventos reproducibles, clips con warp, matriz de escenas/lanzamiento cuantizado. |
| Armonía y escalas (`rackai-chord-scales`) | **Solo `ScaleKind`** | `sinter-kit-logic` (`harmony/`) | Teoría musical genérica, construcción de acordes, armonizador en tiempo real y motor de progresiones (sin bancos propietarios con nombre). |
| MIDI bus, MIDI FX y herramientas (`rackai-midi-bus`, `rackai-midi-fx`, `rackai-midi-tools`, `rackai-note-repeat`, `rackai-pad-matrix`, `rackai-keybed-processor`, `rackai-cv-gate`, `rackai-qlink-allocator`) | **Solo modelo MIDI/learn** | `sinter-kit-logic` (`midi/`) + `sinter-kit-midi` (si crece) | Cadena de MIDI FX (arp, chord, scale, echo, dynamics), note-repeat, procesador de teclado/pads, mapeo dinámico de encoders (estilo Q-Link) y CV/Gate. |
| Sincronización externa (`rackai-ableton-link`, MIDI clock) | **Falta** | `sinter-kit-logic` / `sinter-kit-host` | MIDI clock in/out + feature opcional de Link. |
| Configuración y ajustes (`rackai-settings`) | **Falta** | `sinter-kit-app` (`settings.rs`) | Dispositivo de audio, sample rate, tamaño de buffer, puertos MIDI y almacenamiento versionado por plataforma. |

### 2.4 Ecosistema de estudio, hosts y herramientas

| Capacidad en `rackai-rs` | Estado en `Sinter-kit` | Crate destino | Hueco concreto |
|---|---|---|---|
| Fachada única *headless* (`rackai-studio`: `Backend`, `StudioControl`, `UiEvents`, catálogo) | **Falta** | `sinter-kit-app` (nuevo) | **Corazón del framework**: reúne motor + lógica + presets + settings + undo + eventos UI tras una API estable. |
| Hosting de plugins externos (`rackai-plugin-host`: CLAP, VST3, `preflight`, `quarantine`, `sandbox`) | **Falta** | `sinter-kit-plugin-host` (nuevo) | Cargar plugins de terceros como `SynthEngine`/efecto con preflight en proceso hijo, cuarentena y sandbox opcional por memoria compartida. |
| Exportación de producto (`sinter-kit-host`: standalone, CLAP, VST3, web, Android) | **Existe** | `sinter-kit-host` | Ampliar de un solo `ExportableInstrument` a apps completas (`ExportableApp` / `SinterApp`) y añadir soporte iOS/AUv3 cuando se aborde. |
| Interfaz de agentes MCP (`rackai-mcp`) | **Falta** | `sinter-kit-mcp` (nuevo, opcional) | Servidor MCP genérico que inspecciona y controla cualquier `SinterApp` (parámetros, pistas, transporte, análisis de audio, catálogo) sin código por app. |
| UI hardware y editores (`sinter-kit-ui`) | **Existe (muy avanzado)** | `sinter-kit-ui` | Completar el adaptador bidireccional `editor ↔ sinter-kit-logic::Project` y el registro público de componentes/nodos. |
| Renderers y carcasas (`wgpu`, `web`/`React`, `lcd`, TUI) | **Existe (salvo TUI)** | `sinter-kit-wgpu`, `sinter-kit-web`, `sinter-kit-lcd`, `sinter-kit-tui` (futuro) | Mantener el contrato único de `DisplayList` y añadir carcasa TUI ligera opcional sobre `SinterApp`. |

### 2.5 Qué NO entra nunca en `Sinter-kit`
- Instrumentos con identidad comercial/histórica de `rackai-rs` (`juno`, `cs80`, `tr909`, `cz-synth`, `ms20`, `fairlight`, `mellotron`, `dfam`, `minichord`, `omnichord`, `flamenco`, `guitar-studio`, etc.).
- Presets de fábrica con identidad, bancos de acordes con nombre, samples/kits de batería, archivos `.nam` o artwork de terceros.
- Lógica específica de producto de Sinter DAW, MPC o Connect. Esos productos pasan a ser **consumidores** del framework.

---

## 3. Arquitectura del Framework ("Laravel for Audio")

El framework vive en dos piezas coordinadas: el crate **`sinter-kit-app`** (runtime y convenciones en Rust) y la CLI **`sinter-kit-cli`** (experiencia de desarrollo tipo Artisan).

```
┌──────────────────────────────────────────────────────────────────────┐
│  Tu aplicación (DAW, Groovebox, Synth, Pedalboard, Hardware LCD...)  │
│  sinter.toml · src/dsp/ · panels/ · themes/ · graphs/ · presets/     │
└──────────────────────────────────┬───────────────────────────────────┘
                                   │ declara capacidades y registra DSP
┌──────────────────────────────────▼───────────────────────────────────┐
│  sinter-kit-app (App Kernel — "Laravel")                             │
│  · SinterApp / AppBuilder · Service Providers (Capability)           │
│  · Cableado RT automático (rtrb rings + AtomicF32 + reclaimers)      │
│  · Binding declarativo: panel.yaml ↔ ParamId ↔ Engine ↔ Project      │
│  · StudioFacade (Backend / Command / UiEvents) + Undo + Presets      │
└───────┬──────────────────────────┬───────────────────────────┬───────┘
        │ Audio / RT               │ Lógica                    │ UI / Host
┌───────▼────────────┐  ┌──────────▼──────────┐  ┌─────────────▼───────┐
│ sinter-kit-engine  │  │ sinter-kit-logic    │  │ sinter-kit-ui       │
│ sinter-kit-graph   │  │ (document, arrange, │  │ sinter-kit-wgpu     │
│ sinter-kit-dsp     │  │  transport, midi,   │  │ sinter-kit-web      │
│ sinter-kit-nam     │  │  automation, undo)  │  │ sinter-kit-lcd      │
│ sinter-kit-plugin- │  └─────────────────────┘  │ sinter-kit-host     │
│   host             │                           │ sinter-kit-mcp      │
└────────────────────┘                           └─────────────────────┘
```

### 3.1 Convención de proyecto (`sinter.toml`)

Toda aplicación creada con `sinter-kit new` comparte la misma anatomía predecible (solo incluye las carpetas que su arquetipo necesita):

```text
mi-app/
├── Cargo.toml
├── sinter.toml            # Manifiesto del framework: arquetipo, targets, capabilities
├── src/
│   ├── lib.rs             # Ensamblaje de SinterApp (providers + registro de motores/nodos)
│   ├── main.rs            # Entrypoint standalone (generado o fino de 5 líneas)
│   ├── dsp/               # Motores SynthEngine, efectos o nodos propios
│   └── commands/          # Comandos de dominio propios (si es DAW/groovebox)
├── panels/
│   └── main.yaml          # Paneles declarativos (binding directo a ParamId / acciones)
├── themes/
│   └── default.yaml       # Tokens y luz (intercambiable en runtime)
├── graphs/
│   └── main.yaml          # Grafo de audio declarado (opcional)
├── presets/
│   └── factory.rs         # Bancos deterministas vía presetgen (o JSON/YAML)
└── tests/
    ├── rt_safety.rs       # Generado: assert_no_alloc + SynthEngine contract
    └── golden.rs          # Generado: huellas deterministas de render
```

### 3.2 App Kernel (`sinter-kit-app`) y *Service Providers*

En lugar de instanciar manualmente motores, colas `rtrb`, hilos *reclaimer*, mapas de parámetros, historial de undo y telemetría en cada proyecto, la app declara su composición con un `AppBuilder`:

```rust
use sinter_kit_app::{AppBuilder, SinterApp};
use sinter_kit_app::providers::{
    AudioEngineProvider, AutomationProvider, MidiProvider, MixerProvider,
    PersistenceProvider, PluginHostProvider, TransportProvider, UiBindingProvider,
};

pub fn build_app() -> SinterApp {
    AppBuilder::new("mi-estudio")
        .with(AudioEngineProvider::new().threads(4).pdc(true))
        .with(MixerProvider::new().buses(4))
        .with(TransportProvider::default())
        .with(AutomationProvider::default())
        .with(MidiProvider::default().with_learn())
        .with(PersistenceProvider::versioned(1))
        .with(UiBindingProvider::from_yaml(
            include_str!("../panels/main.yaml"),
            include_str!("../themes/default.yaml"),
        ))
        // Opcional según producto:
        // .with(PluginHostProvider::new().sandbox(false))
        // .with(McpProvider::default())
        .register_instrument("acid", || Box::new(dsp::AcidSynth::default()))
        .register_effect("tape", || Box::new(dsp::TapeDelay::default()))
        .build()
}
```

Qué garantiza el `AppKernel` automáticamente:
1. **Aislamiento de hilos**: cada *provider* registra sus canales SPSC (`control → audio`) y sus atómicos de telemetría (`audio → control`) durante `build()`. Ningún código de UI o lógica toca el estado RT directamente.
2. **Ciclo de vida único**: `prepare(sample_rate, max_block)` → `process_block(...)` → `poll_telemetry()` → `shutdown()` (con drenaje de *reclaimers* fuera del hilo de audio).
3. **Binding declarativo extremo a extremo**: un control en `panels/main.yaml` con `bind: "track.0.cutoff"` se resuelve una vez al arrancar y conecta automáticamente:
   - Gesto de UI (`Begin / Change / End`) → comando `Undo` coalescido → actualización de `Project` → grabación en `AutomationLane` (si está armada) → envío lock-free al parámetro del motor RT.
   - Cambio externo (MIDI learn, automatización, preset, MCP) → reflejo inmediato en la UI respetando prioridad de gesto activo.
4. **Carcasas intercambiables**: cualquier host (`wgpu` standalone, plugin CLAP/VST3, web/WASM, Tauri/React, Android, LCD, TUI) solo conecta su bucle de eventos/dibujo a `SinterApp::handle_input` / `SinterApp::display_list` / `SinterApp::audio_callback`.

### 3.3 Arquetipos oficiales (templates)

| Arquetipo (`--template`) | Providers activos por defecto | Qué produce |
|---|---|---|
| `instrument` | `AudioEngine`, `Midi`, `UiBinding`, `Persistence` | Sinte o sampler exportable a standalone, CLAP, VST3, web y Android. |
| `effect` | `AudioEngine(audio_in=true)`, `UiBinding`, `Persistence` | Efecto o ampli NAM con entrada estéreo, bypass y latencia declarada. |
| `groovebox` | `AudioEngine`, `Mixer`, `Transport`, `Sequencer`, `Midi`, `UiBinding`, `Persistence` | Caja de ritmos / groovebox multipista con patrones, escenas y pads (evolución de `templates/acid-kit`). |
| `daw` | Todos + `Arrange`, `Session`, `Automation`, `PluginHost` (opcional), `Mcp` (opcional) | Estudio multipista completo con timeline, piano roll, mixer, insertos y bounce offline. |
| `hardware-lcd` | `AudioEngine` (o `module-sdk`), `Sequencer`, `LcdUi` | Firmware / app Linux/Raspberry Pi sobre `sinter-kit-lcd` + encoders + MIDI USB. |

### 3.4 CLI tipo Artisan (`sinter-kit-cli`)

Evolución directa de [`crates/sinter-kit-cli/src/main.rs`](../crates/sinter-kit-cli/src/main.rs) sin romper los comandos actuales (`new`, `build`, `package`):

| Comando | Qué hace |
|---|---|
| `sinter-kit new <nombre> [--template instrument\|effect\|groovebox\|daw\|hardware-lcd]` | Crea proyecto completo con `sinter.toml`, estructura estándar, tests RT y golden. |
| `sinter-kit make:instrument <nombre>` | Genera módulo `SynthEngine` (≤300 líneas), registro en `lib.rs`, panel inicial y test de conformidad. |
| `sinter-kit make:effect <nombre>` | Genera procesador estéreo con `AUDIO_INPUT = true`, bypass y test RT. |
| `sinter-kit make:panel <nombre>` | Genera `panels/<nombre>.yaml` validado contra el esquema y conectado a bindings existentes. |
| `sinter-kit make:theme <nombre>` | Genera `themes/<nombre>.yaml` con todos los tokens semánticos requeridos. |
| `sinter-kit make:preset-bank <nombre>` | Genera banco determinista usando `sinter_kit_synth_api::presetgen`. |
| `sinter-kit dev [--target standalone\|web]` | Lanza preview en vivo con recarga en caliente de `panels/*.yaml`, `themes/*.yaml` y `graphs/*.yaml`. |
| `sinter-kit test:rt` | Ejecuta la batería de seguridad en tiempo real (`assert_no_alloc`, contrato `SynthEngine`, sin NaN/Inf). |
| `sinter-kit test:golden [--update]` | Comprueba (o regenera explícitamente) las huellas de render de `golden.rs`. |
| `sinter-kit catalog [--out <path>]` | Exporta catálogo JSON de instrumentos, efectos y parámetros de la app (útil para frontends web/Tauri y MCP). |
| `sinter-kit build --target <formato>` | Compila el artefacto (`standalone`, `clap`, `vst3`, `web`, `android`, `lcd`). |
| `sinter-kit package --target <formato>` | Empaqueta el entregable listo para distribución en `dist/`. |
| `sinter-kit doctor` | Comprueba toolchain, targets, regla de ≤300 líneas, `vord` y licencias (sin copyleft). |

---

## 4. Prueba de completitud: reconstruir todo `rackai-rs` con `Sinter-kit`

El criterio para considerar el framework **completo** es que cada familia de producto de `rackai-rs` pueda construirse sobre `Sinter-kit` escribiendo **solo su identidad, su DSP específico y su diseño de panel**, nunca infraestructura:

| Producto de `rackai-rs` | Arquetipo base | Qué pone `Sinter-kit` | Qué pone el producto |
|---|---|---|---|
| **Sinter DAW** (`rackai-studio` + `frontend/`) | `daw` | Motor multipista + PDC + mixer + arrange/session + automatización + plugin-host + MCP + UI WASM/React + VU/editores. | Marca, catálogo de instrumentos propios, flujo de pantallas y tema propio. |
| **MPC / Groovebox** (`rackai-mpc`, `rackai-groovebox`, `rackai-pocket`) | `groovebox` | Pad matrix, note-repeat, clip/sample player, sample editor, Q-Link allocator, secuenciador polimétrico, transporte, render wgpu/LCD. | Flujo de trabajo de pads/pantallas y motores de percusión/kits propios. |
| **Guitar Studio / Amp** (`rackai-guitar-studio`, `rackai-amp-android`) | `effect` / `daw` | `sinter-kit-nam`, grafo RT con cadena de pedales, tuner/análisis, IR loader, exportación standalone/CLAP/VST3/Android. | Modelos `.nam` propios, selección de pedales y estética de amplificador. |
| **Sintes standalone / plugins** (`rackai-juno-synth`, `rackai-fm-synth`, `rackai-wavetable-synth`, etc.) | `instrument` | `SynthEngine`, voces/unison/drift/oversampling, `multimode`, `presetgen`, `golden`, panel YAML + tema + exportación 5 targets. | Arquitectura de voz concreta, calibración de oído y presets de fábrica. |
| **Hardware embebido / FM1** (`firmware/`, `rackai-embedded-runtime`) | `hardware-lcd` | `sinter-kit-module-sdk` (`no_std`), arena/secuenciador embebido, `sinter-kit-lcd` (ST7789/SSD1306/DRM/fbdev/Pi), encoders. | Mapeo de pines/placa, firmware de botones y motores ligeros. |
| **TUI / Control por agentes** (`rackai-tui`, `rackai-mcp`) | `daw` / `groovebox` | `SinterApp` headless + `sinter-kit-mcp` + adaptador TUI. | Comandos o vistas específicas del estudio. |

---

## 5. Invariantes y puertas de calidad (de serie en el framework)

Todo proyecto generado por `sinter-kit new` hereda automáticamente las mismas garantías que `Sinter-kit` y `rackai-rs`:
1. **Test RT obligatorio**: `assert_no_alloc` sobre `process_block` en modo debug + `assert_engine_contract`.
2. **Regresión sonora cero**: `golden.rs` detecta cambios involuntarios de muestra al refactorizar DSP.
3. **Tamaño de fichero**: `sinter-kit doctor` y CI verifican el límite de **≤300 líneas por fichero `.rs`** (respaldado por `vord.toml`).
4. **Sin dependencias de UI en lógica/motor**: tests de arquitectura automáticos (patrón `rackai-studio/tests/architecture.rs`) prohíben que `sinter-kit-engine` o `sinter-kit-logic` dependan de `wgpu`, `winit`, `wasm-bindgen` o `sinter-kit-ui`.
5. **Licencias limpias**: política tipo `deny.toml` en CI bloqueando GPL/LGPL/AGPL.

---

## 6. Roadmap por fases

Ordenado por dependencias reales para que cada fase entregue valor usable y verificable, sin "big bang".

### Fase 1 — Cimientos del App Kernel y CLI Artisan (MVP del Framework)
- Crear crate **`sinter-kit-app`** (módulos ≤300 líneas): `SinterApp`, `AppBuilder`, trait `Capability`/`Provider`, `AppCommand`, `UiEvent`, binding `panel.yaml ↔ ParamId ↔ Engine ↔ Undo` y soporte `sinter.toml`.
- Añadir `multimode` a `sinter-kit-synth-api`.
- Ampliar **`sinter-kit-cli`** con `new --template instrument|effect|groovebox`, `make:instrument`, `make:effect`, `make:panel`, `make:theme`, `test:rt`, `test:golden` y `doctor`.
- Migrar `templates/instrument-app` y `templates/acid-kit` para usar `SinterApp` (reduciendo su boilerplate a la mitad).
- **Criterio de salida**: `sinter-kit new demo --template instrument && sinter-kit test:rt && sinter-kit build --target standalone` funciona de punta a punta.

### Fase 2 — Motor multipista de estudio (`sinter-kit-engine` v2)
- Evolucionar `sinter-kit-engine` en módulos pequeños (≤300 líneas): pistas de instrumento/audio, `Mixer` RT (ganancia, pan, mute/solo, buses/sends), `InsertChain`, `MasterBus` + medidores atómicos.
- Portar primitivas RT de `rackai-core`: `denormal.rs`, `callback_load.rs`, `pdc.rs`, `reclaimer` (liberación fuera del hilo RT), `render.rs` (bounce offline) y `render_pool.rs` opcional.
- Añadir `resample` y mejorar bloques DSP (drift + oversampling + BLAMP, FDN reverb, convolución IR, limiter).
- **Criterio de salida**: test de integración multipista con insertos + PDC + bounce WAV determinista y 0 asignaciones en `process_block`.

### Fase 3 — Composición completa y puente UI ↔ Proyecto (`sinter-kit-logic` v2)
- Completar en `sinter-kit-logic`:
  - `AutomationPlayer` + gestos Read/Touch/Latch/Write.
  - `arrange` (timeline compilado, clips con warp) y `session` (matriz de escenas/lanzamiento cuantizado).
  - `sequencer` avanzado (polimetría, condiciones de paso, import/export MIDI).
  - `harmony` (acordes, armonizador y progresiones genéricas de `rackai-chord-scales`).
  - `midi` avanzado (cadena MIDI FX, note-repeat, pad-matrix, keybed, Q-Link allocator).
  - `sample_edit` + `clip_player`.
- Completar el adaptador bidireccional `sinter-kit-ui` (editores piano roll / timeline / waveform / mixer) ↔ `sinter-kit-logic::Project`.
- Añadir arquetipo `daw` y `sinter-kit dev` con hot-reload de YAML/temas.
- **Criterio de salida**: un mini-DAW funcional de referencia construido solo con el arquetipo `daw` (sin código de motor a medida).

### Fase 4 — Hosting de plugins, MCP y ecosistema
- Crear **`sinter-kit-plugin-host`** (CLAP/VST3 + `preflight`, `quarantine` y `sandbox` opcional) integrable mediante `PluginHostProvider`.
- Crear **`sinter-kit-mcp`** (servidor MCP genérico sobre `SinterApp` + `sinter-kit catalog`).
- Añadir registro público de componentes UI y nodos de grafo para extensiones de terceros (ecosistema de paquetes).
- **Criterio de salida**: un DAW generado con `Sinter-kit` carga un plugin CLAP de terceros en sandbox y acepta comandos vía MCP.

### Fase 5 — Hardware embebido, neural genérico y dogfooding en `rackai-rs`
- Portar arena/secuenciador `no_std` de `rackai-embedded-runtime` a `sinter-kit-module-sdk` y publicar arquetipo `hardware-lcd`.
- Evaluar y extraer `sinter-kit-neural` (safetensors RT) y `sinter-kit-tui` si hay consumidor activo.
- **Dogfooding real**: migrar al menos un instrumento, una groovebox y componentes clave de Sinter DAW en `rackai-rs` para consumir `Sinter-kit`, validando ergonomía y rendimiento antes de congelar `1.0.0`.

---

## 7. Decisiones abiertas antes de congelar API 1.0

1. **Publicación y empaquetado de crates**: ¿un meta-crate fachada `sinter-kit` que re-exporta por *feature flags* (`dsp`, `engine`, `logic`, `ui`, `app`, `wgpu`, `web`, `host`, `mcp`) al estilo de un *framework bundle*, o dependencias por crate individual? *(Recomendación: meta-crate `sinter-kit` con features limpias para ergonomía tipo Laravel, manteniendo los crates internos independientes para quienes solo quieran el SDK).*
2. **Hot-reload en `sinter-kit dev`**: solo YAML/temas/grafos en Fase 1–3, o incluir recarga dinámica de DSP vía `cdylib` más adelante.
3. **Prioridad de `sinter-kit-plugin-host`**: si entra antes o después de `sinter-kit-mcp` según la necesidad inmediata de Sinter DAW.
