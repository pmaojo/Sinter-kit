# Sinter Kit — Design

Estado: fase 2 de spec completa (requirements → **design** → tasks). Requirements aprobados en dirección por Pelayo el 2026-12-18, incluida la decisión confirmada: núcleo único en Rust, renderers sustituibles (wgpu nativo y WASM+canvas en React/Tauri), GPUI no como renderer de componentes, temas como datos, VU doble en Sinter DAW como primer consumidor. Sin código hasta aprobar este design. Fecha de evidencia: 2026-12-18.

## 0. Problema y criterio de éxito

Problema en una frase: cada aplicación de audio reimplementa knobs, faders y medidores con interacción mediocre y aspecto plano, y ninguna librería Rust da hoy componentes de hardware con skins intercambiables que funcionen igual en standalone, plugin y web/Tauri.

Éxito observable: el mismo panel de demo (≥32 knobs, ≥16 faders, ≥8 VU) se ve y se toca igual en standalone wgpu y en Tauri/React, cambia de tema en runtime, cuesta ≤16,6 ms/frame medidos, no repinta en reposo, y Pelayo lo juzga con vida por ojo y mano. Primer consumidor real: VU doble clásico en Sinter DAW.

Restricciones duras (de requirements): nada en el hilo de audio; estado/interacción testeables headless sin GPU; theming en runtime con tokens, cero literales en widgets; licencia permisiva y assets limpios; modelos dibujados desde cero como vector (las fotos de referencia nunca entran al repo).

## 1. Arquitectura: capas y crates

### 1.1 La decisión cara de revertir

Dónde vive el modelo. Respuesta: **el núcleo Rust es dueño de todo lo que se ve y se toca** — parámetro, gesto, geometría, material, luz, balística — y emite una **lista de dibujo (display list)** de primitivas vectoriales con materiales parametrizados. Los renderers solo interpretan esa lista; las carcasas solo dan ventana, eventos y presentación. Es el patrón de puertos de la MPC (`SurfaceInput`/`SurfaceOutput`) aplicado a componentes: si wgpu, canvas o un host mueren o cambian de API, se sustituye el adaptador, no los widgets.

```
aplicación (Sinter, plugin, standalone, React)
        │  valores, telemetría, eventos begin/end
┌───────▼────────────────────────────────────────────┐
│ sinter-kit (núcleo, sin dependencias por defecto)  │
│  ParamModel · Gesture · Widget state · Ballistics  │
│  Theme/tokens · Skin · DisplayList (primitivas)    │
└───────┬──────────────────────────────┬─────────────┘
        │ DisplayList                  │ DisplayList
┌───────▼─────────────┐      ┌─────────▼──────────────┐
│ sinter-kit-wgpu     │      │ sinter-kit-web (WASM)  │
│ paths teselados +   │      │ Canvas2D vía web-sys   │
│ SDF shader WGSL     │      │ + wrapper React fino   │
└───────┬─────────────┘      └────────────────────────┘
        │ superficie raw-window-handle
┌───────▼────────────────────────────────────────────┐
│ carcasas: winit (standalone) · baseview (plugin)   │
│ GPUI como host opcional futuro (no MVP)            │
└────────────────────────────────────────────────────┘
```

### 1.2 Crates propuestos (mínimo suficiente)

| Crate | Contenido | Justificación | Dependencias |
|---|---|---|---|
| `sinter-kit` | Núcleo: parámetro, gesto, estado de widget, balística, temas/tokens, skins, geometría y display list | Es el producto; compila y se testea headless, también a WASM | Ninguna por defecto; `serde` opcional tras feature `theme-file` |
| `sinter-kit-wgpu` | Renderer nativo: tesela paths, gradientes, sombras, shader SDF de materiales, caché de capas en textura | wgpu es solo GPU; alguien tiene que pintar la display list en nativo | `wgpu` (v31 verificada en requirements), nada más |
| `sinter-kit-web` | Renderer Canvas2D en WASM + bindings JS | Ruta Tauri/React y navegador sin depender de WebGPU en el webview | `wasm-bindgen`, `web-sys` (features mínimas: canvas, eventos) |
| `sinter-kit-winit` | Carcasa standalone: ventana, input, DPI, bucle con repintado bajo demanda | Ejemplo ejecutable y host de escritorio; winit da ventana/input y wgpu crea la superficie desde su handle `raw-window-handle` (verificado: `Instance::create_surface` acepta tipos con `HasWindowHandle + HasDisplayHandle`) | `winit`, `sinter-kit-wgpu` |
| `sinter-kit-baseview` | Carcasa plugin: ventana hija del DAW + superficie wgpu | Fase 2; baseview expone handles `raw-window-handle` para renderers externos como wgpu (verificado en su documentación de interoperabilidad; versión exacta y compatibilidad de `raw-window-handle` con wgpu 31 **sin verificar**, se comprueba en la tarea correspondiente) | `baseview`, `sinter-kit-wgpu` |
| paquete npm `@sinter-kit/react` | Componentes React finos sobre `sinter-kit-web` | Montar canvas, pasar eventos y valor; cero lógica de widget en TypeScript | React como peer |
| `sinter-kit-starter` (fase 3, opcional) | Piezas de aplicación de audio extraídas de rackai | Solo cuando los componentes estén probados; ver §7.3 | A decidir con auditoría |

Lo que **no** se crea: crate de layout (el MVP posiciona por rectángulos que da la aplicación; un layout propio es ceremonia hasta que un consumidor lo pida), crate de texto propio (ver §2.3), crate de accesibilidad propio (se expone el modelo semántico y cada carcasa lo mapea; §4.4).

GPUI como host futuro: un adaptador que pinte la display list con el painter de GPUI dentro de apps GPUI (MPC, Connect). No es MVP y no condiciona el núcleo; su coste de dependencias medido en rackai (~670 paquetes) es justo lo que el núcleo evita.

### 1.3 Flujo de datos y propiedad

- La aplicación es dueña de los valores reales (DSP, proyecto). El widget guarda valor normalizado 0..1 y estado de gesto; notifica cambios con origen (§4.3).
- Telemetría (VU): el hilo de audio publica picos/RMS en atómicos; la UI muestrea por frame. La librería nunca se ejecuta en el callback.
- Tema: la aplicación posee el `Theme` activo; cambiarlo marca todas las capas estáticas sucias y repinta una vez. Los widgets no guardan colores.
- Display list: se regenera solo para lo que cambió (valor, hover, foco, tema, tamaño). En reposo no se genera nada y la carcasa no presenta frame.

## 2. Contrato de renderer: la display list

### 2.1 Primitivas

El núcleo emite primitivas en espacio normalizado del componente (0..1) escalado al rectángulo destino, con transformaciones afines:

- `Path { segmentos (línea, cuadrática, cúbica, arco), relleno | trazo, regla de relleno }`
- `Fill`: color de token resuelto, gradiente lineal/radial/cónico (paradas), o **material procedural** (§3.1)
- `Shadow { path, desplazamiento, desenfoque, color }` y sombra de contacto (elipse/path con alpha)
- `Clip { path }` con pila de recorte
- `Text { cadena, posición, alineación, token tipográfico }` (§2.3)
- `Layer { id, estática|dinámica }`: agrupación para caché (§3.3)

Nada de píxeles, nada de bitmaps: todo vector o material procedural, nítido de 24 a 512 px y en HiDPI porque cada renderer rasteriza a la resolución física real (tamaño lógico × escala DPI de la carcasa).

### 2.2 Qué debe saber hacer cada renderer

| Capacidad | wgpu nativo | Canvas2D WASM |
|---|---|---|
| Paths rellenos/trazados con AA | Teselación en CPU (propia, ver §3.2) + triángulos | `Path2D`/path del contexto, AA del navegador |
| Gradientes lineal/radial/cónico | En shader por primitiva | `createLinearGradient`/`createRadialGradient`/`createConicGradient` (cónico: soporte en webviews **sin verificar**; fallback a abanico de sectores) |
| Material procedural (moleteado, cepillado, baquelita, papel) | Fragment shader SDF/ruido WGSL | Aproximación con gradientes + patrón de ruido generado una vez en canvas offscreen y reutilizado como `CanvasPattern` |
| Sombras con desenfoque | Shader de desenfoque sobre capa o SDF de sombra | `shadowBlur` del contexto (coste a medir; si duele, capa cacheada) |
| Caché de capa estática | Textura offscreen reutilizada | `OffscreenCanvas`/canvas oculto + `drawImage` |
| Texto | Atlas de glifos propio (§2.3) | `fillText` con la fuente del tema |

Regla de paridad: mismo aspecto a ojo entre renderers, no píxel idéntico. Las diferencias de AA y de gradiente cónico se aceptan si Pelayo no las distingue en la demo A/B de renderers.

### 2.3 Texto

El texto es la pieza cara (shaping, fuentes, atlas). Decisión MVP: **texto solo para etiquetas y escalas** (números 0–10, −20…+3, nombres), sin edición ni shaping complejo. En web lo pinta el navegador. En wgpu, atlas de glifos rasterizado en CPU al cargar el tema desde una fuente embebida con licencia limpia (candidata: una sans/condensada OFL; elección y licencia **sin verificar**, tarea de fase 1). Si el atlas propio se complica, alternativa declarada: dependencia de texto pequeña tras el mismo contrato, justificando qué código elimina. Nada de literales de fuente en widgets: familia/peso/tamaño salen de tokens.

## 3. Cómo se dibujan los modelos pedidos

### 3.1 Luz y materiales: una sola luz por tema

El tema declara la luz: dirección (defecto arriba-izquierda), intensidad, color, dureza de sombra y ambiente. Todos los componentes calculan brillo, sombra de contacto y reflejo desde esa única declaración; por eso el panel se ve coherente.

Materiales procedurales parametrizados (mismo parámetro, dos realizaciones: shader WGSL en wgpu, gradientes+patrón en canvas):

- `BrushedMetal`: reflejo cónico (anisotropía circular) + ruido fino concéntrico.
- `Knurled`: patrón de rombos/pirámides repetido con sombreado por faceta según la luz; densidad constante en espacio del componente, se desvanece a textura lisa por debajo de ~32 px para no vibrar (mip procedural por tamaño).
- `Bakelite`: base oscura con variación de baja frecuencia, especular amplio y suave.
- `MattePlastic` / `ColorCap`: mate con especular puntual; el cap de color es token intercambiable.
- `PaperFace`: crema con grano fino y viñeta de envejecimiento suave.
- `Glass`: reflejo diagonal fijo en espacio de pantalla (no gira con la aguja), alpha bajo.

Principio físico clave: **la luz está fija en el panel, no pegada al control**. Al girar un knob, el indicador y el moleteado rotan, pero el brillo especular permanece donde la luz lo pone. Eso es lo que da vida y evita el aspecto de pegatina girando. En shader es natural (el ángulo del control es un uniform; la luz, otro). En canvas se logra redibujando la capa dinámica con gradientes calculados desde el ángulo actual, nunca rotando un bitmap del knob entero.

### 3.2 Técnica elegida: híbrida, y por qué

| Técnica | Gana | Paga | Veredicto |
|---|---|---|---|
| Solo paths teselados + gradientes | Simple, igual en ambos renderers | Moleteado/cepillado pobres; especular que sigue al ángulo exige recalcular gradientes por frame (viable: son pocos) | Base del sistema |
| Solo SDF en fragment shader | Materiales y luz perfectos, coste por píxel predecible | Solo wgpu; canvas no tiene shaders (WebGL2 sí, pero es otro renderer); formas complejas (chicken-head, estrella) en SDF son frágiles | Para superficies de revolución: cuerpos de knob |
| **Híbrida (elegida)** | Siluetas y escalas como paths; cuerpos circulares como SDF/material en wgpu y gradientes calculados en canvas; misma display list | Dos realizaciones de material que mantener en paridad visual | **Sí**: cada renderer usa su mejor herramienta tras el mismo contrato |

Teselación de paths en wgpu: propia y mínima (aplanado de Bézier con tolerancia según tamaño, triangulación por ear-clipping para polígonos simples; las siluetas de los modelos son simples por diseño). Sin dependencia de teselación en MVP; si una forma futura la exige, se evalúa entonces con medición.

### 3.3 Capas: qué se cachea y qué se repinta

Cada componente declara capas. La estática se rasteriza una vez (textura/canvas offscreen) y se reutiliza hasta que cambian tema, tamaño o skin. La dinámica es lo único que se repinta al mover el control:

| Componente | Capa estática (cacheada) | Capa dinámica (por cambio de valor) |
|---|---|---|
| Knobs | Panel, sombra de contacto, escala impresa, falda numerada, base circular | Cuerpo con su material según ángulo + indicador |
| Faders | Ranura, escala serigrafiada, tornillos, etiquetas F1–F4 | Cap en su posición (el cap en sí se cachea como sprite vectorial rasterizado al tamaño actual; moverlo es un blit) |
| VU | Bisel, cara de papel, escala, números, tornillo, cristal | Aguja con sombra suave sobre la cara |

Consecuencia de coste: girar un knob repinta un círculo de su tamaño; mover un fader es un blit; un VU repinta aguja y su sombra. El panel completo en reposo: cero frames. Con 8 VU sonando, solo 8 agujas.

### 3.4 Los cinco knobs

1. **Chicken-head negro**: silueta cónica con aleta puntero como path (la aleta define el ángulo); cuerpo `Bakelite` con especular fuerte en el borde inferior calculado desde la luz fija; línea blanca grabada como path fino sobre la aleta, con leve sombra interior. Al girar, la silueta rota y el especular se recalcula: en wgpu, SDF de la silueta con normal aproximada; en canvas, path rotado + gradiente especular fijo en espacio de panel recortado por la silueta.
2. **Moleteado con tapa de aluminio**: anillo `Knurled` oscuro (facetas que rotan con el valor, sombreado por luz fija), tapa `BrushedMetal` con reflejo cónico cuyo centro de brillo no rota, marca fina radial. Es el modelo donde el shader más luce y donde canvas más se aproxima: gradiente cónico + patrón de ruido concéntrico cacheado.
3. **Falda graduada (skirted)**: falda de aluminio con números 0–10 y ticks en capa estática (texto de escala, no rota); cuerpo moleteado y tapa metálica como el anterior, rotando sobre la falda. El índice de la falda es la referencia fija.
4. **Estrella/fluted de baquelita**: silueta de lóbulos como path paramétrico (nº de lóbulos y profundidad en la skin); cada lóbulo sombrea según su orientación frente a la luz — al girar, el brillo recorre los lóbulos, que es el efecto buscado; línea blanca central y base circular con punto de índice en capa estática.
5. **Mini knob con cap de color**: cuerpo negro pequeño `MattePlastic`, cap de color por token (rojo, verde, azul, amarillo, naranja, blanco) para codificar función; indicador en el cap. A 24 px el detalle se simplifica por diseño (sin moleteado, indicador grueso): la skin declara niveles de detalle por tamaño, no se encoge el dibujo grande.

### 3.5 Faders

1. **Cap cóncavo estriado de mesa**: cap como path con perfil cóncavo, estrías horizontales procedurales (líneas con luz/sombra alternas, desvanecidas a tamaño pequeño), surco central con línea negra. Cacheado como sprite al tamaño actual; el movimiento es blit sobre la ranura estática.
2. **Cap chunky con línea de color**: cuerpo robusto `MattePlastic`, franja de color por token, ranura larga con escala impresa en capa estática.
3. **Bank de panel**: no es un widget nuevo; es composición — filas de faders chunky o de mesa sobre panel con tornillos y serigrafía F1–F4, todo en capa estática compartida del panel. Demuestra que el sistema compone sin código especial.

Orientación vertical/horizontal y longitud de recorrido son parámetros del widget; la escala (lineal, dB con 0 marcado) sale del `ParamModel`.

### 3.6 VU doble clásico

Dos medidores en un bisel compartido o dos unidades; cada uno: bisel negro grueso con chaflán y luz en el borde superior, cara `PaperFace` crema, escala −20…+3 con zona roja desde 0, números y ticks como paths/texto en capa estática, aguja fina negra con contrapeso y pivote, tornillo inferior, marca «VU» genérica (sin marca comercial), cristal `Glass` con reflejo diagonal fijo. La aguja y su sombra suave son la única capa dinámica; la sombra se desplaza según el ángulo, como en el instrumento real.

### 3.7 Presupuesto de dibujo medible

- Panel demo (32 knobs, 16 faders, 8 VU) a 60 Hz: ≤4 ms CPU de UI por frame en el hardware de referencia que se declare en la tarea de benchmark, dentro del presupuesto total de 16,6 ms; GPU sin criterio hasta medir (se registra tiempo de frame completo y draw calls).
- Reposo: 0 frames presentados en 5 s sin cambios (test automático en carcasa winit y en web).
- Un knob girando: solo su rectángulo se repinta (verificable contando primitivas emitidas por frame en test headless).
- Tamaños: binario standalone y WASM (gzip) declarados en cada fase; sin número no hay «ligero».

## 4. Interacción

### 4.1 Gestos (núcleo, agnóstico de carcasa)

Las carcasas traducen eventos del sistema a un vocabulario único: `PointerDown/Move/Up { id, pos, tipo (ratón/táctil/lápiz), modifiers }`, `Wheel { delta }`, `Key { tecla }`, `FocusIn/Out`, `Cancel`. El núcleo responde con cambios de valor y eventos (§4.3). Mismo guion de gestos en test headless y en cualquier host: es el contrato fake/host de la MPC.

- **Knob, arrastre vertical** (defecto): 170 px lógicos = recorrido completo (valor probado en Guitar Studio), configurable por widget. Horizontal opcional.
- **Knob, rotativo** (opción por widget): sigue el ángulo alrededor del centro, sin salto al cruzar el tope inferior (el recorrido es 270° típico, configurable; fuera de rango se satura, no envuelve).
- **Fader**: sigue al puntero con captura; el valor no se pierde si el puntero sale del control; salto-al-clic configurable (defecto: agarre relativo sin salto, como hardware).
- **Shift fino**: factor ≤0,1 configurable, aplicable a mitad de gesto sin salto (se integra por deltas, no por posición absoluta).
- **Rueda**: pasos proporcionales al delta, con factor fino si Shift; delta de trackpad y de rueda dentada normalizados por la carcasa.
- **Doble clic/toque**: reset al default del parámetro (ventana 320 ms, la probada en Guitar Studio).
- **Táctil**: mismo gesto que ratón; área de toque mínima 44 px lógicos aunque el dibujo sea menor; multi-touch: cada puntero captura su control.
- **Teclado**: flechas paso, PageUp/PageDown paso grueso, Home/End extremos, foco visible por tokens.
- **Cancel** (Esc o pérdida de captura): restaura el valor previo al gesto y emite `End { cancelled: true }`. Decisión cerrada aquí: se restaura, no se declara lo contrario.

### 4.2 Reflejo de host/automatización

Valor externo (automatización, MIDI, preset) se aplica con snap sin rampa salvo transición pedida por la aplicación. Si llega durante un gesto del usuario sobre ese control, el gesto manda hasta `End`; después se aplica el último valor externo. Sin peleas ni saltos.

### 4.3 Eventos y orígenes

`Begin`, `Change { valor_normalizado, origen }`, `End { cancelled }`, con origen distinguible: `Gesture | Wheel | Keyboard | Host | Midi | Preset`. Es lo que un host de plugin necesita para grabar automatización y lo que la aplicación necesita para decidir qué persistir. MIDI learn y lanes de automatización quedan fuera del núcleo (pregunta abierta §9): la librería emite los ganchos, la aplicación decide.

### 4.4 Accesibilidad

El núcleo expone por control: nombre, rol (`slider`/`meter`), valor formateado, rango y paso. Cada carcasa lo mapea a su plataforma: en web/React, atributos ARIA sobre el canvas contenedor (`role="slider"`, `aria-valuenow`…); en nativo, AccessKit como candidato (**sin verificar** coste/estado; tarea de evaluación en fase 2). Si una carcasa no puede, lo declara en su documentación; no se finge. Teclado completo (§4.1) es requisito, no extra.

## 5. Integración en Sinter DAW (primer consumidor)

Verificado en el snapshot `rackai-rs-full` (parcial, anterior a main; re-verificar contra main antes de implementar): `frontend/src/engine/meters.ts` ya calcula balística una vez por frame de telemetría para todos los medidores — pico con caída 24 dB/s, RMS con integración ~300 ms (`RMS_TAU_S = 0.3`), peak-hold 1,5 s, clip y limit — y el motor reporta pico y RMS desde el último poll por canal (`MeterReading { peak_l, peak_r, rms_l, rms_r, overs }`, master incluido). Los widgets actuales solo dibujan. Es decir: **la telemetría que el VU necesita ya existe**; no hay que tocar el hilo de audio ni el protocolo.

Integración propuesta:

- Componente React fino `<VuMeter>` del paquete `@sinter-kit/react`: monta un canvas, instancia el widget VU de `sinter-kit-web` y le pasa nivel por frame desde la suscripción existente (`subscribeFrames`/`MeterView`). React no re-renderiza por frame: el canvas se actualiza fuera del ciclo de React; solo cambios de tema/tamaño pasan por props.
- Balística propia del VU en el núcleo Rust (no la de barras): la aguja integra el RMS con modelo de muelle amortiguado — ataque/caída con constantes separadas, sobreimpulso leve y tope mecánico con rebote suave — calibrado contra la referencia clásica (0 VU = −18 dBFS por defecto, configurable; integración ~300 ms en línea con el RMS ya calculado, a juzgar por ojo de Pelayo con tono, ráfagas y programa musical). La telemetría de Sinter ya entrega RMS integrado; el núcleo aplica encima la dinámica de aguja, sin doble integración descontrolada: constantes ajustables y test de monotonía/tiempos.
- Coste por frame: dos agujas = dos repintados de rectángulo pequeño sobre cara cacheada; se mide en la demo de Sinter con el panel real y se declara antes/después. Sin señal y aguja en reposo: sin repintado.
- Dónde vive en la UI de Sinter (master, por pista, ventana flotante) es decisión de producto de Pelayo, no de este design.

## 6. API pública propuesta

### 6.1 Rust (núcleo)

```rust
use sinter_kit::{Param, Taper, Knob, KnobSkin, Theme, GestureEvent, Origin};

let cutoff = Param::new("Cutoff", 20.0..=20_000.0)
    .default(8_000.0)
    .taper(Taper::Log)
    .unit("Hz");

let mut knob = Knob::new(cutoff, KnobSkin::KnurledAlu);
knob.set_value_normalized(0.75, Origin::Preset);        // snap, sin rampa
let events = knob.handle(GestureEvent::pointer_move(x, y, modifiers));
for e in events { /* Begin / Change{..} / End{..} → aplicación/host */ }

let theme = Theme::classic_hardware();                  // o Theme::from_data(bytes)?
let list = knob.display_list(rect, &theme);             // primitivas; el renderer pinta
```

```rust
use sinter_kit::{VuMeter, VuScale};

let mut vu = VuMeter::new(VuScale::classic().reference_dbfs(-18.0));
vu.push_level(rms_l, peak_l, dt);                       // telemetría muestreada por la UI
let angle = vu.needle_angle();                          // balística de muelle en el núcleo
```

Principios de API: tipos validados (valor normalizado es newtype 0..1, estados ilegales irrepresentables), sin genéricos públicos «por si acaso», sin `dyn` en rutas calientes salvo el renderer elegido por la aplicación, errores como `Result` con tipos propios en carga de tema. El renderer se usa así:

```rust
let mut renderer = sinter_kit_wgpu::Renderer::new(device, queue, format);
renderer.draw(&display_lists, &mut encoder, target_view); // caché de capas interna
```

### 6.2 React (carcasa fina)

```tsx
import { VuMeter, Knob } from "@sinter-kit/react";

<VuMeter level={masterRms} peak={masterPeak} theme="classic" />
<Knob param={cutoffParam} skin="knurled-alu" value={v}
      onBegin={...} onChange={(v, origin) => ...} onEnd={...} />
```

El wrapper monta canvas, reenvía eventos de puntero/teclado al núcleo WASM y expone ARIA. Ninguna lógica de gesto, balística o dibujo en TypeScript.

### 6.3 Versionado y licencia

- Semver estricto; pre-1.0 los breaking changes suben minor y se declaran en changelog. La display list y los tokens de tema son API pública a efectos de compatibilidad; el formato de tema como datos lleva campo de versión.
- Licencia propuesta: **dual MIT OR Apache-2.0**, el estándar del ecosistema Rust (wgpu, baseview y femtovg la usan): máxima adopción, compatible con uso comercial y con rackai, sin copyleft que espante a fabricantes. Alternativas: solo MIT (más simple, sin cláusula de patentes de Apache) o solo Apache-2.0 (patentes sí, pero menos idiomática en Rust). Decisión de Pelayo (§9); la recomendación es la dual.
- NOTICE de terceros y assets limpios: fuentes OFL o equivalentes, texturas procedurales propias, cero skins/marcas de hardware real.

## 7. Qué entra de rackai y qué no

### 7.1 Entra como semántica (reimplementado, no copiado)

Valores de interacción probados (170 px recorrido, 320 ms doble toque), patrón de puertos y tests de contrato de la MPC, telemetría por atómicos, descriptores de parámetro como referente de campos. El dibujo actual vive en GPUI o HTML/JS: se reimplementa sobre el núcleo; prometer copiar-pegar sería mentir.

### 7.2 No entra

Instrumentos, samples, presets, la aplicación Sinter, skins con marca, y cualquier crate de rackai tal cual en el MVP de componentes.

### 7.3 Starter de aplicación de audio (fase 3, decisión separada)

La visión «hacer cualquier cosa» se sirve por capas: primero componentes probados en Sinter; después, si Pelayo lo aprueba, extraer piezas fundamentales (`synth-api`, `dsp`, `protocol`, `module-sdk`, `core`, transporte/secuenciador…) como crates públicas con auditoría de dependencias y licencias por crate. Meter el starter en el MVP ahogaría los componentes, que son el producto. Cada extracción es su propia spec.

## 8. Plan por fases y criterios de aceptación

Cada fase termina con evidencia juzgable; sin aprobación de una fase no se empieza la siguiente (carril completo Kiro). Las tasks detalladas se escriben tras aprobar este design.

| Fase | Contenido | Criterio de hecho |
|---|---|---|
| 0. Sonda medida | Display list mínima + un knob moleteado en wgpu/winit y en canvas/React; benchmark de frame y tamaños | Números reales de coste y tamaño; paridad visual inicial juzgada por Pelayo |
| 1. Núcleo + 3 widgets | Parámetro, gesto completo, temas/tokens, skins de los 5 knobs, faders y VU; dos temas de ejemplo; panel demo standalone | Tests headless de gesto/balística/tema en verde; demo con ambos temas juzgada por ojo; presupuestos §3.7 medidos |
| 2. Sinter + web | Paquete React, VU doble en Sinter sobre telemetría existente, accesibilidad web; evaluación AccessKit y baseview | VU en Sinter juzgado por ojo con programa musical; coste por frame declarado; sin repintado en reposo verificado |
| 3. Plugin y starter (si se aprueba) | Carcasa baseview + superficie wgpu en un host real; extracción de piezas de rackai por spec separada | Editor de plugin funcionando en un DAW; auditoría por crate publicada |

Medición permanente: benchmark del panel demo con receta reproducible (comando, máquina, entrada) en cada fase; regresión de frame >10 % bloquea hasta explicarse. Cero asignaciones en audio por construcción (la librería no corre ahí) y test de que la telemetría no bloquea. vord como puerta pre-merge en el repo, con baseline, cuando haya código.

## 9. Riesgos y decisiones abiertas

Riesgos nombrados:

- **Paridad visual wgpu vs canvas**: gradiente cónico y materiales procedurales se aproximan en canvas; si Pelayo distingue los renderers en la demo, la salida es WebGL2 como tercer renderer o aceptar diferencia declarada. Se decide con la sonda de fase 0, no por fe.
- **Texto en wgpu**: atlas propio puede crecer (shaping, idiomas); acotado a etiquetas/escalas en MVP, con alternativa de dependencia declarada.
- **baseview + wgpu 31**: compatibilidad de `raw-window-handle` sin verificar; puede exigir puente de versiones o esperar. No bloquea MVP (plugin es fase 3).
- **WebGPU en webviews**: irregular según sistema; por eso Tauri va por canvas, no por wgpu/WASM.
- **Coste de wgpu como dependencia**: grafo y tamaño a medir en fase 0 contra el presupuesto; el núcleo sin renderer debe seguir pequeño.
- **Balística VU**: constantes «correctas» en papel pueden no convencer al ojo; el criterio final es el juicio de Pelayo con demo, y las constantes quedan ajustables por skin/tema.

Decisiones que quedan para Pelayo:

1. Licencia: dual MIT OR Apache-2.0 (recomendada), solo MIT o solo Apache-2.0.
2. Alcance de hosts v1: ¿standalone + Tauri/web basta para la primera release pública, con plugin después? (recomendado) ¿Android en v1?
3. ¿Rust solo o también C ABI? (recomendado: Rust solo en v1; C ABI cuando un consumidor real lo pida).
4. MIDI learn y automatización: ¿solo ganchos (recomendado) o dentro de la librería?
5. Tema clásico: ¿época concreta (consola 70s) o genérico sin marca? ¿Moderno plano oscuro o claro por defecto?
6. VU en Sinter: ¿dónde vive (master, pistas, ventana) y sustituye o convive con las barras actuales?
7. ¿Starter de rackai como fase 3 separada (recomendado) o entra antes?

## 10. Fuentes y verificación

- Requirements y decisión confirmada: `spec/requirements.md` (2026-12-18), con tabla de opciones y fuentes primarias de wgpu/egui/iced/GPUI/nih-plug/baseview/femtovg/vello/JUCE.
- winit + wgpu: la superficie se crea desde el handle `raw-window-handle` de la ventana (`HasWindowHandle + HasDisplayHandle`); verificado en documentación y ejemplos públicos el 2026-12-18.
- baseview: ventana hija para plugin con handles `raw-window-handle` utilizables por wgpu; verificado en su documentación de interoperabilidad el 2026-12-18. Versión exacta y compatibilidad con wgpu 31: **sin verificar**.
- wasm-bindgen/web-sys: `HtmlCanvasElement` + `CanvasRenderingContext2d` y bucle `requestAnimationFrame` son la ruta estándar verificada; features mínimas de `web-sys` a fijar en fase 0.
- Sinter: `frontend/src/engine/meters.ts` y tipos de telemetría en snapshot `rackai-rs-full` (parcial, anterior a main): RMS ~300 ms, pico/RMS por canal y master ya publicados. Re-verificar contra main antes de implementar.
- Sin verificar y marcado como tal: gradiente cónico en webviews, AccessKit (coste/estado), fuente embebida y su licencia, constantes IEC exactas de balística VU (se fijan en fase 1 contra fuente primaria y juicio de Pelayo).

## Normas añadidas por Pelayo (2026-12-18)

- Máximo 300 líneas por fichero de código, también al copiar desde rackai (se parte al copiar).
- El repo parte del starter de vord: `vord.toml` + puerta ratchet desde el primer commit de código; la norma de 300 líneas se vigila con vord o chequeo equivalente.

## DSL (idea de Pelayo, 2026-12-18: «Un DSL sería la bomba»)

Declarar paneles e instrumentos en vez de cablearlos a mano. Dos capas sobre el mismo modelo:

1. **DSL en Rust** (macro/builder tipado): el compilador caza errores, sin parser que mantener. Es la v1.
2. **DSL textual** (formato tipo RON/TOML propio): paneles y temas como datos, editables sin recompilar y cargables en caliente en Tauri/web. Compila al mismo modelo; nunca una segunda semántica.

Ejemplo de intención:

```rust
panel! {
    theme: classic_hardware,
    row {
        knob!(cutoff, model: chicken_head, param: filter.cutoff, label: "CUTOFF"),
        knob!(resonance, model: skirted, param: filter.resonance),
        vu!(master, model: twin_cream),
    }
    row {
        fader!(level, model: mixer_concave, param: amp.level),
    }
}
```

Reglas: el DSL declara estructura, modelo visual, binding a parámetro y tema; la interacción, balística y dibujo siguen en el núcleo. Nada de lógica de audio dentro del DSL. Pendiente de diseño detallado y aprobación.

## Visión DSL completa (Pelayo, 2026-12-18)

«Panel y también diseñar el proceso de audio con DSL. Todos los componentes de Sinter Studio incluyendo áreas de edición, piano roll, etc. Todos deben acabar migrándose y con un DSL multi-JSON o de múltiples YAML debería poder crearse hasta un DAW como Sinter.»

Capas del DSL, de abajo arriba, todas compilando al mismo modelo Rust:
1. **Componentes**: knob, fader, VU, botón, LCD, pad, step.
2. **Panel/layout**: filas, columnas, clusters, temas, bindings a parámetros.
3. **Proceso de audio**: grafo de nodos (instrumentos, efectos, mixer, sends), conexiones, parámetros, automatización; el grafo se valida (ciclos, latencia, RT) antes de sonar.
4. **Editores**: piano roll, timeline, forma de onda, editor de samples; componentes con estado de documento, no solo controles.
5. **App**: documentos multi-fichero JSON/YAML (panel.yaml, graph.yaml, theme.yaml, app.yaml) con esquema versionado, validación con errores legibles y recarga en caliente.

Reglas: el DSL declara, no programa (sin lógica arbitraria; escape hatch = componente/nodo Rust registrado); todo lo declarado existe también como API Rust tipada; migración de Sinter Studio por componentes, nunca big-bang.

Orden realista: componentes → panel → grafo de audio → editores → app DAW declarativa. La estrella polar es un DAW tipo Sinter descrito en YAML; el camino es por capas con consumidores reales en cada una.

## Reencuadre: SDK, no DSL (Pelayo, 2026-12-19)

«Lo que necesitamos es un SDK, no un DSL.» Sinter Kit es el SDK para crear instrumentos y apps de audio: librerías (audio, componentes, renderers), API pública estable y versionada, ejemplos que compilan, plantilla de app nueva y guías. El DSL (Rust tipado y YAML multi-fichero) es una pieza del SDK, el formato declarativo de paneles y grafos, no el centro: quien quiera programa en Rust contra la API e ignora el YAML.

Prioridades que reordena: documentación y ejemplos de primera clase, estabilidad/versionado de API, plantilla `create-sinter-app` o equivalente, guías de migración de componentes de Sinter Studio. La visión DAW declarativo sigue como estrella polar dentro del SDK.
