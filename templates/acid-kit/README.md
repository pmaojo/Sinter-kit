# Acid Kit

Bassline acid completa construida solo con el SDK Sinter Kit
(nombre descriptivo propio, sin marca de terceros).

- Secuenciador de 16 pasos: nota, gate, accent y slide por paso.
- 32 patrones (8 base × 4 bancos con transposición y rotación),
  8 presets de sonido, tempo 60–240 BPM y swing.
- Voz mono: sierra/cuadrada PolyBLEP → ladder ZDF resonante con
  envolvente de filtro; accent con decay corto y empujón de cutoff;
  slide con glide exponencial sin redisparar envolventes.
- Drive ADAA con oversampling, delay sincronizado a tempo (3/8)
  y reverb del SDK.
- Panel plateado con knobs chicken-head del kit, 16 botones de paso,
  piano de 2 octavas para escribir notas en el paso editado,
  acento/slide/octava por paso y aleatorizador en escala menor.
- MIDI: notas manuales (velocidad alta = accent), CC74 cutoff,
  CC71 resonancia. Estado (patrón editado) guardable por el host.

## Uso

```sh
cargo run -p acid-kit            # acid-demo.wav + panel.svg
sinter-kit build --target android    --project templates/acid-kit
sinter-kit build --target standalone --project templates/acid-kit
sinter-kit build --target clap       --project templates/acid-kit
```

Limitaciones declaradas: los LED de paso y selectores del panel no
se resincronizan visualmente al cambiar de patrón/preset (el host
aplica parámetros en un solo sentido); la primera pulsación de un
paso tras cambiar de patrón lo deja como marca el LED. Presets
relativos a los knobs por la misma razón.
