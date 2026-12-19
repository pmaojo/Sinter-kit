import type { Messages } from './en';

export const es: Messages = {
  metaTitle: 'Sinter Kit — SDK para instrumentos de audio en Rust',
  metaDescription:
    'Sinter Kit — un SDK de código abierto para crear aplicaciones e instrumentos de audio profesionales en Rust: UI, audio y lógica.',
  nav: { sdk: 'SDK', components: 'Componentes', declare: 'Declarar', github: 'GitHub' },
  eyebrow: 'SDK DE CÓDIGO ABIERTO · RUST · v0.1.0',
  headline: 'Construye el instrumento entero.',
  lede: 'Sinter Kit es un SDK para aplicaciones e instrumentos de audio profesionales: controles con tacto de hardware, contratos de audio y DSP seguros en tiempo real, y la lógica musical entre ambos, sin reimplementar interacción, dibujo, temas, transporte y documentos en cada proyecto.',
  ctaGithub: 'Consíguelo en GitHub',
  ctaStart: 'Primeros pasos',
  demoLabel: 'Panel demo interactivo',
  knobLabel: 'CORTE',
  knobHint: 'arrastra · shift = fino · doble clic reinicia',
  areasTitle: 'TRES ÁREAS, UN SDK',
  areas: [
    {
      name: 'UI',
      text: 'Componentes, temas, gesto y una display list que SVG, wgpu y WASM/Canvas2D renderizan igual. Controles con tacto de hardware real, dibujados en vector con una luz consistente por tema.',
    },
    {
      name: 'Audio',
      text: 'Contratos de instrumento, primitivas DSP, un motor fino con registro abierto, un grafo de audio declarado que se valida antes de sonar e inferencia NAM (WaveNet A2, SlimmableContainer, LSTM) como efecto en tiempo real. Nada asigna memoria en el hilo de audio.',
    },
    {
      name: 'Lógica',
      text: 'Lo que ni dibuja ni suena: tiempo musical, transporte, documento de proyecto serializable, enrutado MIDI con learn, deshacer/rehacer y persistencia versionada.',
    },
  ],
  areasNote:
    'Alrededor, carcasas y herramientas: wgpu nativo con winit, WASM + Canvas2D con un wrapper React fino para Tauri y la web, plantilla de app y ejemplos que compilan. La misma display list se renderiza en SVG, wgpu y canvas; el mismo modelo manda en los tres.',
  galleryTitle: 'COMPONENTES Y TEMAS',
  gallery: [
    { title: 'Tema classic_synth', text: 'Panel negro, serigrafía blanca, faldas de aluminio, rockers de colores, laterales de madera.' },
    { title: 'Tema west_coast', text: 'Aluminio cepillado, knobs azules, jacks banana, tornillos de esquina.' },
    { title: '18 modelos de knob', text: 'Chicken-head, moleteado, falda graduada, facetado, winged, aluminio macizo, hueso…' },
    { title: 'Catálogo de elementos', text: 'LED, toggles, selectores rotativos, jacks, LCD, pads, filas de pasos, XY pad, piano, ruedas de pitch y mod.' },
    { title: 'Botones clásicos', text: 'Pulsador LED, rocker, toggle de palanca, tecla de paso, membrana y selector con enclavamiento, con estados fieles.' },
    { title: 'Editores', text: 'Piano roll, timeline y forma de onda como componentes con documento y gestos de edición reales.' },
    { title: 'Mixer, envolvente, EQ', text: 'Canales de mezcla, editor AHDSR y EQ paramétrico cuya curva sale de coeficientes biquad reales.' },
  ],
  declareTitle: 'DECLARA PANELES Y GRAFOS',
  declareNote1:
    'Los paneles y grafos de audio se pueden declarar en YAML multi-fichero, construir con el DSL tipado de Rust o programar directamente contra la API. El formato declarativo es una pieza del SDK, no el centro: declara, no programa. Cuando algo no cabe, registras un componente o nodo Rust como escape hatch.',
  declareNote2:
    'Empieza por la plantilla de instrumento (cargo run -p instrument-app): un monosinte real cuyo panel YAML alimenta sus parámetros, con render de audio y panel sin ventana. Los ejemplos cubren DSL, YAML, catálogo de knobs, botones, editores, mixer, temas, componentes personalizados, grafo offline y round-trip de proyecto.',
  footer:
    'Código temprano, versión 0.1.0: las API aún no son estables. 233 tests en verde en trece crates. Licencia dual MIT OR Apache-2.0.',
};
