# Librería open source de componentes visuales de UI para audio — Requirements

Estado: fase 1 de spec completa (requirements → design → tasks). Sin código todavía; el repositorio público Sinter-kit se creó el 2026-12-18 y estos requisitos se publican para revisión. Design y tasks esperan aprobación de esta fase por Pelayo. Fecha de evidencia: 2026-12-18.

## 1. Historia y alcance confirmado

Como desarrollador de aplicaciones de audio, quiero una librería open source de **componentes visuales de UI para audio** para construir interfaces con controles que se sientan como hardware real, sin reimplementar en cada proyecto la interacción fina, el dibujo ni el theming.

Confirmado por Pelayo:

- Componentes **visuales de UI**, no DSP. El DSP queda fuera; solo entra el modelo de parámetros/telemetría que la UI necesita para leer y escribir valores.
- Núcleo del MVP: **potenciómetros (knobs), faders e indicadores de aguja (VU meters analógicos)**.
- **Temas intercambiables** como requisito central: cambio en runtime sin recompilar, tokens de color/material/tipografía, skins por componente y al menos dos temas de ejemplo en el MVP (hardware clásico y moderno plano).
- Visión de Pelayo: es la forma más eficiente y CPU/GPU friendly de dar a una aplicación de instrumentos musicales una capa visual absolutamente profesional, y quiere poder utilizarla en **rackai** como primer consumidor real (dogfooding), no una librería huérfana sin uso propio.
- Alcance ampliado por Pelayo el 2026-12-18: que se pueda hacer **cualquier cosa** con ello — una especie de starter/framework para crear aplicaciones de audio, no solo widgets sueltos ni un host concreto (standalone, plugin y web son adaptadores, no el producto).
- El framework se construye sobre las **piezas fundamentales de rackai** sin compartir rackai entero: compartir el punto de partida de rackai (contratos y primitivas limpias), no sus instrumentos, samples, presets ni la aplicación. Piezas candidatas verificadas en el snapshot: `rackai-synth-api` (contratos DSP/traits/voces), `rackai-dsp` (primitivas zero-allocation), `rackai-protocol` (protocolo agnóstico de frontend), `rackai-module-sdk` (contratos no_std/no_alloc de módulos), `rackai-core` (motor RT/mezclador/cpal), `rackai-transport` + `rackai-sequencer` (transporte/PPQN/swing headless), `rackai-mixer`, `rackai-effects`, `rackai-automation`, `rackai-midi-bus`, `rackai-project`, `rackai-session`, `rackai-sample-edit`, `rackai-resample`, `rackai-patchbay`. Qué entra en el núcleo público y qué queda privado es decisión de design con auditoría de dependencias y licencias por crate.

## 2. Qué es wgpu y qué no es (evidencia)

**wgpu es una API GPU, no una librería de componentes ni de audio.** Es la implementación Rust segura del estándar WebGPU: una sola API que corre sobre Vulkan (Windows/Linux/Android), Metal (macOS/iOS), DX12 (Windows), OpenGL/GLES como secundaria y WebGPU/WebGL2 en WASM. Línea actual v31, licencia MIT OR Apache-2.0, MSRV 1.87. Fuente: repo oficial gfx-rs/wgpu.

wgpu da: device/queue, buffers, texturas, pipelines, shaders WGSL, render/compute passes y presentación a una superficie. **No da** ninguna de las capas que una librería de componentes necesita encima:

1. Ventana e input (ratón, rueda, teclado, táctil, captura de puntero, DPI/escala, foco).
2. Layout (medir/posicionar, constraints, responsive, scroll).
3. Texto (shaping, fuentes, atlas de glifos, edición).
4. Accesibilidad (árbol semántico, lector de pantalla, navegación por teclado).
5. Theming/skins y sistema de diseño.
6. Widgets: knobs, faders, pads, waveform, piano roll, mixer, meters, XY, envolventes, cables.
7. Modelo de parámetros: rangos, taper/curvas, unidades, formato, automatización, gestos begin/end para el host, MIDI learn.
8. Puente RT con el hilo de audio: la UI nunca bloquea ni asigna en el callback; telemetría por atómicos/anillos SPSC.
9. Hosts: ventana standalone, editor embebido en plugin (CLAP/VST3/AU, ventana hija del DAW), web WASM, Android.

Conclusión: wgpu puede ser el **renderer** de la librería, pero la librería es todo lo que va encima. Elegir wgpu no resuelve el producto; elegir la capa de UI sí.

## 3. Opciones reales comparadas (fuentes primarias, 2026-12-18)

| Opción | Qué aporta | Ganancia | Coste / riesgo | Licencia | Plataformas / plugin / web / Android | Reversibilidad |
|---|---|---|---|---|---|---|
| wgpu directo + capa propia | Solo GPU | Control total del dibujo y del coste; sin framework ajeno | Hay que construir ventana/input/layout/texto/a11y/widgets: es el proyecto entero, no un atajo | MIT OR Apache-2.0 (v31) | Desktop/Android/web vía backends; plugin: superficie sobre ventana hija, a construir | Alta si el núcleo de widgets es agnóstico de renderer |
| wgpu + egui/egui_wgpu | GUI immediate-mode completa: input, layout, texto, widgets básicos; eframe para apps | Arranque rápido; web+nativo+Android con eframe; ya conocido en rackai | Pre-1.0 (0.37), breaking changes frecuentes; estética immediate-mode, skins de hardware exigen dibujo custom sobre su painter; a11y parcial (AccessKit mejor en Win/Mac) | MIT OR Apache-2.0 | Win/Mac/Linux/Android/web; plugin vía baseview/egui-baseview | Media: widgets acoplados a su API si no se aísla el modelo |
| iced | GUI Elm/retained, renderer wgpu o tiny-skia, canvas widget | Modelo de estado limpio, tipado fuerte, theming propio | Se declara experimental (0.14, dic 2025; desarrollo activo); sin Android en su lista oficial; plugin no es su terreno | MIT | Win/Mac/Linux/web; plugin/Android sin ruta oficial | Media |
| GPUI | Framework GPU completo de Zed, ya usado en MPC/Connect de rackai | Conocido en casa; rendimiento probado en editor real; web WASM desde 0.3.0 (dic 2026) | Pre-1.0, sin garantía MSRV, sigue la cadencia de Zed; coste medido en rackai ~670 paquetes y ~8,2 GB de target en la sonda; sin Android; plugin no contemplado | Apache-2.0 | Mac/Win/Linux/FreeBSD/web; iOS experimental; Android no; plugin no | Baja-media: API grande y cambiante |
| nih-plug + vizia/egui | Framework de plugin CLAP/VST3 con adaptadores GUI y widgets de parámetro | La ruta plugin ya resuelta: parámetros, gestos, editor embebido | nih-plug en mantenimiento (fork comunitario nice-plug); bindings VST3 GPLv3; vizia (MIT, 0.4/0.5) renderiza con Skia, no wgpu; no sirve standalone/web/Android como producto | ISC (framework); VST3 GPLv3 | Plugin desktop; no web/Android | Media dentro de plugin; nula fuera |
| baseview | Ventana hija embebible para editores de plugin (winapi/cocoa/xcb) | Pieza exacta que falta para plugin sin framework entero | Solo ventana/input: renderer y widgets siguen siendo tuyos; 0.4.2, ecosistema pequeño | MIT OR Apache-2.0 | Plugin Win/Mac/Linux | Alta: es una frontera fina |
| femtovg sobre wgpu | Renderer 2D vectorial antialiased (estilo NanoVG), texto incluido | Dibujo de skins de hardware muy directo: paths, gradientes, sombras | 0.22; su feature wgpu arrastra wgpu 28 (desfase con v31); sin layout/input/widgets/a11y | MIT OR Apache-2.0 | Donde llegue wgpu/GL; plugin/web/Android según host | Alta si se dibuja tras una interfaz propia |
| vello sobre wgpu | Renderer 2D GPU compute (Linebender); variantes CPU/GPU sparse-strips | Rendimiento 2D alto para escenas grandes (waveforms, piano roll) | Alpha/experimental en la variante compute; API inestable; sin widgets/layout/a11y; web depende de WebGPU | MIT OR Apache-2.0 | Desktop/web según wgpu; plugin/Android sin ruta propia | Media |
| JUCE / VSTGUI (referencia, no Rust) | Vara de medir: Slider rotary/lineal, LookAndFeel, attachments parámetro↔control, tooltips, HiDPI, accesibilidad | Define el listón de componentes e interacción que un usuario de audio espera | C++; JUCE dual AGPLv3/comercial: incompatible con una librería permisiva si se copia código; solo referencia de comportamiento, nunca fuente | AGPLv3 o comercial (JUCE) | Plugin/standalone/móvil en C++ | No aplica: no se adopta |

Lectura: ninguna opción da «componentes de audio con skins» hechos. La decisión cara de revertir no es wgpu sí/no, es **dónde vive el modelo de widget**: si el estado/interacción de knob/fader/VU es propio y agnóstico, el renderer (wgpu, femtovg, egui painter, GPUI) y el host (standalone, baseview/plugin, web, Android) son adaptadores sustituibles, como los puertos SurfaceInput/SurfaceOutput de la MPC. Esa decisión es de design, no de requirements; aquí solo se exige que sea posible (R2).

## 4. Qué ya existe en rackai y podría extraerse (auditoría)

Método: grep sobre el stage MPC GPUI, el stage Connect GPUI, la reconstrucción de texto `rackai-rs-full` (snapshot parcial, sin binarios, anterior a main actual) y `rg-guitar-work`. Los conteos de texto no prueban reutilizabilidad; lo siguiente es lo verificado en ficheros concretos. La ausencia en estos snapshots **no** prueba ausencia en el repo real actual.

Reutilizable como comportamiento/modelo, no como código tal cual:

- **Knobs con interacción real**: Guitar Studio (`android/guitar-studio/assets/index.html`, `makeKnob`): arrastre vertical 170 px = recorrido completo, doble toque <320 ms = reset al default, valor normalizado con taper por parámetro. Es HTML/JS de WebView: se extrae la semántica, no el código.
- **Knobs y faders táctiles**: 707 Android (`android/m707/assets/index.html`): arrastre vertical 0..1 para knobs y faders, panel LCD. Misma advertencia: semántica sí, código no.
- **Pads, steps, LCD, crossfader, macros, XY**: MPC GPUI (`rackai-mpc-gpui/src/screen.rs`, `lib.rs`): pads 4×4 con color por banco/pad, step buttons, crossfader en pantalla, páginas KnobBig/SliderBig/EnvBig, macros con learn, puertos SurfaceInput/SurfaceOutput con toque normalizado 0..1 y equivalencia fake/GPUI/hardware testeada. Es el activo más valioso: el patrón de puertos y los tests de contrato, no los widgets acoplados a GPUI.
- **Cables, minimapa, piano roll, mixer 8, macros 16**: Connect GPUI (`rackai-connect-gpui/src/lib.rs`): cables tipados por color, clusters, piano roll editable, mixer con gain/pan/mute/solo. Acoplado a GPUI igual que la MPC.
- **Meters**: telemetría por atómicos en Guitar Studio/RG (`Meters`, `in_level`/`out_level` como AtomicU32 bits de f32) y barras IN/OUT con clip en la UI; aguja de afinador (`#tneedle`) con transición de 80 ms. **No se encontró un VU de aguja analógico con balística** en lo auditado: es trabajo nuevo, no extracción.
- **Flamenco y studio**: palancas/familias y reloj de compás (flamenco web), catálogo y knobs genéricos (studio). Útiles como casos de uso y banco de pruebas, no como fuente de widgets.
- **Modelo de parámetros**: descriptores con rango/default/unidad/log en `rackai-synth-api` y macros/automatización de MPC/Connect. La librería nueva necesita su propio modelo mínimo; este es el referente de qué campos hacen falta.

Coste de extracción honesto: casi todo el dibujo actual vive en GPUI o en HTML/JS, así que «extraer» significa reimplementar el widget sobre el modelo nuevo reutilizando semántica, valores de interacción ya probados por el oído/ojo de Pelayo y tests de contrato. Quien prometa copiar-pegar miente.

## 5. Requisitos (EARS)

### R1. Núcleo MVP: potenciómetro, fader, VU de aguja

- Historia: como desarrollador de audio, quiero knob, fader y VU analógico de calidad hardware para que una interfaz mínima ya parezca un instrumento.
- CUANDO el usuario arrastra verticalmente un potenciómetro, EL SISTEMA DEBERÁ variar su valor normalizado de forma continua y monótona, con recorrido completo en un desplazamiento configurable (defecto 170 px, el probado en Guitar Studio).
- DONDE el modo rotativo esté activo, CUANDO el usuario arrastra alrededor del centro, EL SISTEMA DEBERÁ seguir el ángulo sin saltos al cruzar el tope inferior.
- CUANDO el usuario arrastra un fader, EL SISTEMA DEBERÁ seguir el puntero con captura (el valor no se pierde si el puntero sale del control) y respetar la orientación vertical/horizontal.
- CUANDO el usuario hace doble clic/doble toque en knob o fader, EL SISTEMA DEBERÁ restaurar el valor por defecto del parámetro.
- MIENTRAS el usuario mantiene el modifier de precisión (Shift por defecto), EL SISTEMA DEBERÁ escalar el arrastre por un factor fino configurable (defecto ≤0,1) sin salto al activarlo o soltarlo a mitad de gesto.
- CUANDO el usuario usa la rueda sobre un control, EL SISTEMA DEBERÁ aplicar pasos proporcionales al delta, con el mismo factor fino si el modifier está activo.
- CUANDO el usuario toca un control en pantalla táctil, EL SISTEMA DEBERÁ responder con el mismo gesto que el ratón, con área de toque mínima de 44 px lógicos aunque el dibujo sea menor.
- CUANDO un gesto empieza y termina, EL SISTEMA DEBERÁ emitir eventos begin/end además del cambio de valor, para que un host de plugin pueda grabar automatización.
- SI el valor llega por automatización/MIDI/host mientras el usuario no toca el control, ENTONCES EL SISTEMA DEBERÁ reflejarlo sin pelear con el gesto en curso.

### R2. Modelo agnóstico de renderer y de host

- Historia: como mantenedor, quiero que el estado e interacción de cada widget no dependan del renderer ni del host para no quedar rehén de un framework pre-1.0.
- EL SISTEMA DEBERÁ poder probarse headless: guiones de gestos (puntero, rueda, teclado, táctil normalizado) producen el mismo estado final sin ventana ni GPU, como el contrato fake/GPUI/hardware de la MPC.
- EL SISTEMA DEBERÁ separar valor normalizado 0..1, taper/curva (lineal, log, dB, frecuencia), rango real, unidad y formato de texto; el widget no conoce el DSP.
- SI un renderer u host no está disponible en una plataforma, ENTONCES el núcleo y sus tests DEBERÁN seguir compilando y pasando sin él.

### R3. VU de aguja con balística realista

- Historia: como músico, quiero una aguja que se mueva como un VU analógico para leer nivel medio y picos de un vistazo, no una barra disfrazada.
- CUANDO la telemetría entrega nivel, EL SISTEMA DEBERÁ integrar la aguja con balística configurable: ataque y caída con constantes de tiempo separadas, inercia/sobreimpulso amortiguado y tope mecánico con rebote suave, no interpolación lineal al valor.
- EL SISTEMA DEBERÁ ofrecer escala VU clásica (−20…+3 VU, 0 VU = nivel de referencia configurable, defecto −18 dBFS) y modo PPM/pico como opción, declarando cuál está activo.
- CUANDO la señal cesa, EL SISTEMA DEBERÁ devolver la aguja al reposo con la caída configurada sin oscilación perpetua ni coste de CPU en reposo (sin repintado si nada cambia).
- EL SISTEMA DEBERÁ aceptar telemetría por atómicos sin bloquear nunca el hilo de audio; la UI muestrea, el audio publica.
- La balística se juzga por ojo de Pelayo con una demo (tono, ráfagas, programa musical) contra la referencia de un VU real; los tests fijan constantes y monotonía, no sustituyen ese juicio.

### R4. Theming central: temas en runtime, tokens y skins

- Historia: como diseñador de instrumentos, quiero cambiar el aspecto completo en runtime para que el mismo instrumento pueda ser hardware clásico o moderno plano sin recompilar ni tocar código de widgets.
- CUANDO la aplicación cambia de tema en runtime, EL SISTEMA DEBERÁ repintar todos los componentes con el nuevo tema sin recrear estado, perder valores ni interrumpir gestos en curso.
- EL SISTEMA DEBERÁ definir tokens semánticos de color (fondo, panel, acento, escala, aguja, zona roja, texto, foco), material (acabado mate/metal/cristal, sombra, brillo, textura) y tipografía (familia, tamaños, peso, tracking) que los widgets consumen; ningún widget llevará colores ni fuentes literales.
- DONDE un componente necesite aspecto propio, EL SISTEMA DEBERÁ permitir skin por componente (p. ej. knob de baquelita frente a knob plano) sin forkar el widget ni su interacción.
- EL SISTEMA DEBERÁ cargar temas como datos (fichero/estructura serializable) para que terceros publiquen temas sin compilar la librería; un tema inválido DEBERÁ rechazarse con error claro y conservar el tema anterior.
- El MVP DEBERÁ incluir dos temas de ejemplo que prueben el sistema: **hardware clásico** (panel, tornillos/escala impresa, aguja y cristal de VU, tipografía de época) y **moderno plano** (superficies planas, acento único, tipografía sans). El mismo panel de demo con ambos temas es el criterio visual de aceptación, juzgado por Pelayo.
- SI el sistema operativo o el host pide modo claro/oscuro o escala de fuente, ENTONCES EL SISTEMA DEBERÁ poder mapearlo a tokens sin que la aplicación reescriba widgets (pregunta abierta: ¿obligatorio en MVP o fase 2?).

### R5. Interacción fina y accesibilidad

- CUANDO un control tiene foco de teclado, EL SISTEMA DEBERÁ responder a flechas (paso), PageUp/PageDown (paso grueso), Home/End (extremos) y mostrar foco visible según tokens del tema.
- EL SISTEMA DEBERÁ exponer nombre, rol, valor y rango de cada control a la capa de accesibilidad del host cuando exista; si el host no la ofrece, DEBERÁ declararlo, no fingirla.
- CUANDO el puntero pasa sobre un control, EL SISTEMA DEBERÁ poder mostrar tooltip con nombre y valor formateado, desactivable por la aplicación.
- SI el usuario cancela un gesto (Esc o pérdida de captura), ENTONCES EL SISTEMA DEBERÁ restaurar el valor previo al gesto o declarar que no lo hace; nunca dejar un valor a medias sin evento end.

### R6. Parámetros, automatización y MIDI learn (alcance a decidir)

- EL SISTEMA DEBERÁ notificar cambios con origen distinguible (gesto, rueda, teclado, host/automatización, MIDI, preset) para que la aplicación decida qué grabar.
- CUANDO se carga un preset, EL SISTEMA DEBERÁ aplicar valores con snap sin rampa visual salvo que la aplicación pida transición.
- Pregunta abierta: ¿MIDI learn dentro de la librería (clic derecho → mover CC) o solo el gancho para que la aplicación lo implemente? ¿Automatización como modelo de lanes o solo eventos begin/end/valor?

### R7. Rendimiento y presupuestos

- Presupuesto de frame: 16,6 ms a 60 Hz para el panel de demo completo (≥32 knobs, ≥16 faders, ≥8 VU) en hardware modesto declarado; el coste de UI se mide con benchmark reproducible, no se supone.
- Cero asignaciones en el callback de audio por construcción: la librería no se ejecuta en ese hilo; la telemetría es atómica y los comandos UI→audio van por anillo SPSC o atómicos.
- Sin repintado en reposo: MIENTRAS nada cambia (sin gesto, sin telemetría nueva, sin animación de aguja), EL SISTEMA DEBERÁ no consumir GPU/CPU de dibujo.
- Presupuesto de dependencias: el núcleo sin renderer DEBERÁ compilar con un grafo pequeño declarado en design (referencia negativa medida: GPUI ~670 paquetes); cada dependencia nueva justifica qué código propio elimina.
- Tamaño: el ejemplo mínimo standalone y el WASM, si web entra en alcance, DEBERÁN declarar tamaño antes/después; sin presupuesto no hay «ligero».

### R8. Open source de verdad

- EL SISTEMA DEBERÁ publicarse con licencia permisiva decidida por Pelayo (pregunta abierta: MIT, Apache-2.0 o dual MIT OR Apache-2.0 como el ecosistema Rust), NOTICE de terceros y sin assets con licencia dudosa (fuentes, texturas, skins de hardware real con marca).
- EL SISTEMA DEBERÁ incluir ejemplos ejecutables (panel de demo con los dos temas), tests headless de interacción y documentación de API; un componente sin ejemplo y test no entra en el MVP.
- La API pública DEBERÁ versionarse con semver y changelog; los breaking changes pre-1.0 se declaran, no se cuelan.

## 6. MVP mínimo defendible

1. Núcleo agnóstico: modelo de parámetro (rango, taper, default, unidad, formato), gesto (arrastre vertical/rotativo, fino, rueda, doble clic reset, táctil, teclado, begin/end/cancel) y telemetría atómica.
2. Tres widgets: potenciómetro, fader (vertical/horizontal) y VU de aguja con balística y escala VU/PPM.
3. Theming: tokens color/material/tipografía, skins por componente, cambio en runtime, temas como datos y los dos temas de ejemplo (hardware clásico, moderno plano) sobre el mismo panel de demo.
4. Un host de ejemplo standalone para juzgarlo por ojo y mano; renderer y host concretos se deciden en design con la tabla de la sección 3.
5. Tests headless de gesto/estado/balística/tema y benchmark de frame del panel de demo.

Fuera del MVP, aunque el modelo no debe impedirlos: pads, step sequencer, piano roll, waveform, mixer completo, XY, envolventes, cables, LCD, editor de temas visual, galería de skins de terceros.

## 7. Fuera de alcance

- DSP, motores de síntesis, efectos, secuenciadores y cualquier procesamiento de audio.
- Framework de plugin completo (CLAP/VST3/AU) y framework de aplicación (ventanas, menús, diálogos): la librería ofrece componentes y, como mucho, adaptadores finos.
- Copiar código, assets, marcas o skins de JUCE/VSTGUI/hardware comercial; solo referencia de comportamiento.
- Publicar código o paquetes (crates.io) o anunciar una release en esta fase; el repositorio y estos requisitos sí son públicos para revisión.

## 8. Restricciones duras vs preferencias

Duras:

- Nada de la librería se ejecuta ni asigna en el hilo de audio; telemetría atómica, comandos por SPSC/atómicos.
- Interacción y estado testeables headless sin GPU ni ventana.
- Theming en runtime sin recompilar, con tokens; cero literales visuales en widgets.
- Licencia permisiva y assets limpios para poder publicar open source.
- Sin código hasta aprobar requirements; sin design hasta aprobar requirements; sin tasks hasta aprobar design (carril completo Kiro).

Preferencias (negociables en design):

- Rust como lenguaje principal (pregunta abierta si se quiere C ABI para otros lenguajes).
- wgpu como renderer si el coste de la capa propia compensa frente a egui/GPUI/femtovg.
- Reutilizar semántica y valores de interacción de rackai antes que inventar gestos nuevos.

## 9. Preguntas abiertas

Solo Pelayo puede responder (dirección/gusto/coste):

1. ¿Hosts del MVP y de la v1: solo standalone, o también plugin (CLAP/VST3/AU vía baseview), web WASM y Android? Cada host multiplica adaptadores y pruebas.
2. ¿Rust solo, o Rust con C ABI para que lo usen otros lenguajes?
3. ¿Licencia MIT, Apache-2.0 o dual MIT OR Apache-2.0?
4. ¿MIDI learn y automatización dentro de la librería o solo ganchos/eventos para la aplicación?
5. ¿El tema hardware clásico debe evocar una época concreta (consola 70s, rack 80s, pedal) o genérico sin marca? ¿Y el moderno plano, oscuro o claro por defecto?

Braulio verifica solo, sin preguntar: versiones/licencias de dependencias en design, coste real de cada renderer con una sonda medida, qué semántica exacta de rackai se reutiliza, balística VU de referencia (constantes IEC) y presupuestos de tamaño/dependencias.

## 10. Fuentes

- wgpu: https://github.com/gfx-rs/wgpu (v31, MIT OR Apache-2.0, backends y MSRV 1.87).
- egui: https://github.com/emilk/egui (0.37, MIT OR Apache-2.0, eframe web/nativo/Android, egui-wgpu).
- iced: https://github.com/iced-rs/iced (0.14, MIT, experimental, renderer wgpu/tiny-skia).
- GPUI: https://github.com/zed-industries/gpui (0.3.0 dic 2026, Apache-2.0, pre-1.0, web WASM, sin Android).
- nih-plug: https://github.com/robbert-vdh/nih-plug (ISC, mantenimiento, adaptadores egui/iced/vizia, VST3 GPLv3).
- vizia: https://github.com/vizia/vizia (MIT, Skia, backend baseview para plugin).
- baseview: https://github.com/RustAudio/baseview/ (0.4.2, MIT OR Apache-2.0, ventana para plugin).
- femtovg: https://github.com/femtovg/femtovg/blob/master/Cargo.toml (0.22, MIT OR Apache-2.0, feature wgpu 28).
- vello: https://github.com/linebender/vello (MIT OR Apache-2.0, variantes CPU/GPU/compute alpha).
- JUCE: https://raw.githubusercontent.com/juce-framework/JUCE/master/LICENSE.md (AGPLv3 o comercial; solo referencia).
- okf-mcp consultado el 2026-12-18: memoria de rackai (frontends egui/GPUI, widgets de panel) sin decisión previa sobre una librería pública de componentes; ninguna contradicción con este alcance.
- Auditoría local: stage MPC GPUI, stage Connect GPUI, `rackai-rs-full` (snapshot parcial) y `rg-guitar-work`, con los límites declarados en la sección 4.

## Modelos de referencia pedidos por Pelayo (2026-12-18)

Referencias visuales aportadas por Pelayo (fotos de producto de terceros: solo referencia interna de diseño, nunca assets del repo; los modelos se dibujan desde cero como vector):

### Potenciómetros

1. **Chicken-head / puntero clásico negro**: cuerpo cónico con aleta puntero y línea blanca grabada, brillo especular fuerte en el borde inferior.
2. **Cilíndrico moleteado con tapa de aluminio cepillado**: anillo knurled oscuro, tapa metálica con reflejo cónico (concentric brushing) y marca fina.
3. **Con falda graduada (skirted)**: dial numerado 0–10 en la falda de aluminio, cuerpo negro moleteado y tapa metálica.
4. **Estrella/fluted grande tipo baquelita**: lóbulos pronunciados, línea blanca central, base circular con punto de índice.
5. **Mini knob con cap de color**: cuerpo negro pequeño con tapa de color intercambiable (rojo, verde, azul, amarillo, naranja, blanco) para codificar por función.

### Faders

1. **Cap de mesa de mezclas cóncavo estriado**: gris, surco central con línea negra, textura de estrías horizontales.
2. **Cap chunky con línea de color**: cuerpo negro robusto con franja naranja/de color y ranura larga con escala impresa.
3. **Fader bank de panel**: filas de faders con tornillos de panel y serigrafía de escala (F1–F4), estética de controlador hardware.

### Medidores de aguja

- **VU doble clásico**: cara crema envejecida, bisel negro grueso, escala −20…+3 con zona roja desde 0, aguja fina negra con contrapeso, tornillo inferior y logo VU. Pelayo quiere este medidor también en Sinter DAW.

### Requisitos de render de los modelos

- Detallados y con vida: volumen, sombra de contacto, oclusión y brillo especular que responde al ángulo del control sin saltar.
- Reflejo consistente: una única dirección de luz declarada por tema; todos los componentes comparten luz, sombras y reflejos coherentes entre sí.
- Textura procedural (moleteado, aluminio cepillado, baquelita, papel de la cara VU) generada por shader/vector, sin bitmaps con licencia dudosa.
- Vector para escalado: geometría y textura definidos en espacio normalizado, nítidos de 24 px a 512 px y en HiDPI, sin assets raster por tamaño.
- El coste por componente se mide contra el presupuesto de frame de R7; el detalle no puede romper el presupuesto CPU/GPU.

## Decisión de arquitectura confirmada por Pelayo (2026-12-18)

- Núcleo único en Rust: geometría vectorial, materiales, luz, textura procedural, interacción, balística y modelo de parámetro de cada componente.
- Renderers sustituibles: wgpu nativo (standalone/plugin) y WASM + canvas dentro de componente React para Tauri/web. React/TypeScript es carcasa fina (montar canvas, eventos, valor), sin reimplementar componentes.
- GPUI no es el renderer de componentes: compite como carcasa; no se incrusta en el DOM de React. Superficie nativa flotante sobre el webview descartada por frágil.
- Temas como datos (tokens de color/material) leídos por ambos renderers.
- Primer consumidor previsto: medidor VU doble clásico en Sinter DAW (frontend Tauri/React), sobre la telemetría existente, con balística RMS propia.
