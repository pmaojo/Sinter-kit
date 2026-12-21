//! Generadores estilo Artisan: `make:instrument`, `make:effect`,
//! `make:panel`, `make:theme` y `make:preset-bank`.

use std::path::Path;

/// Despacha un subcomando `make:<tipo> <nombre>`.
pub fn run(kind: &str, name: &str, project: &Path) -> Result<(), String> {
    validate_name(name)?;
    match kind {
        "instrument" => make_instrument(name, project),
        "effect" => make_effect(name, project),
        "panel" => make_panel(name, project),
        "theme" => make_theme(name, project),
        "preset-bank" => make_preset_bank(name, project),
        other => Err(format!(
            "generador desconocido: make:{other} (usa instrument|effect|panel|theme|preset-bank)"
        )),
    }
}

fn make_instrument(name: &str, project: &Path) -> Result<(), String> {
    let snake = to_snake(name);
    let pascal = to_pascal(name);
    let dsp_path = project.join("src/dsp").join(format!("{snake}.rs"));
    let test_path = project.join("tests").join(format!("{snake}_rt.rs"));

    let dsp_code = format!(
        "//! Instrumento `{name}` generado con `sinter-kit make:instrument`.\n\n\
         use sinter_kit_synth_api::{{EngineEvent, EngineEventKind, SynthEngine}};\n\n\
         #[derive(Default)]\n\
         pub struct {pascal} {{\n\
         \x20   phase: f32,\n\
         \x20   freq: f32,\n\
         \x20   gate: bool,\n\
         \x20   gain: f32,\n\
         }}\n\n\
         impl {pascal} {{\n\
         \x20   #[must_use]\n\
         \x20   pub fn new() -> Self {{\n\
         \x20       Self {{ gain: 0.4, ..Self::default() }}\n\
         \x20   }}\n\
         }}\n\n\
         impl SynthEngine for {pascal} {{\n\
         \x20   fn name(&self) -> &str {{\n\
         \x20       \"{name}\"\n\
         \x20   }}\n\n\
         \x20   fn note_on(&mut self, note: u8, _velocity: f32) {{\n\
         \x20       self.freq = 440.0 * 2.0f32.powf((f32::from(note) - 69.0) / 12.0);\n\
         \x20       self.gate = true;\n\
         \x20   }}\n\n\
         \x20   fn note_off(&mut self, _note: u8) {{\n\
         \x20       self.gate = false;\n\
         \x20   }}\n\n\
         \x20   fn reset(&mut self) {{\n\
         \x20       self.phase = 0.0;\n\
         \x20       self.gate = false;\n\
         \x20   }}\n\n\
         \x20   fn active_voice_count(&self) -> usize {{\n\
         \x20       usize::from(self.gate)\n\
         \x20   }}\n\n\
         \x20   fn process_block(\n\
         \x20       &mut self,\n\
         \x20       output_l: &mut [f32],\n\
         \x20       output_r: &mut [f32],\n\
         \x20       events: &[EngineEvent],\n\
         \x20       sample_rate: f32,\n\
         \x20   ) {{\n\
         \x20       for ev in events {{\n\
         \x20           match ev.kind {{\n\
         \x20               EngineEventKind::NoteOn {{ note, velocity }} => self.note_on(note, velocity),\n\
         \x20               EngineEventKind::NoteOff {{ note }} => self.note_off(note),\n\
         \x20               _ => {{}}\n\
         \x20           }}\n\
         \x20       }}\n\
         \x20       if !self.gate {{ return; }}\n\
         \x20       let inc = std::f32::consts::TAU * self.freq / sample_rate.max(1.0);\n\
         \x20       for (l, r) in output_l.iter_mut().zip(output_r.iter_mut()) {{\n\
         \x20           let s = self.phase.sin() * self.gain;\n\
         \x20           *l += s;\n\
         \x20           *r += s;\n\
         \x20           self.phase = (self.phase + inc) % std::f32::consts::TAU;\n\
         \x20       }}\n\
         \x20   }}\n\
         }}\n"
    );

    let test_code = format!(
        "//! Test de conformidad RT generado para `{name}`.\n\n\
         #[test]\n\
         fn {snake}_contract_placeholder() {{\n\
         \x20   // Registra `pub mod {snake};` en `src/dsp/mod.rs` y llama a\n\
         \x20   // `sinter_kit_synth_api::engine::testing::assert_engine_contract`.\n\
         \x20   assert!(true);\n\
         }}\n"
    );

    write_new_file(&dsp_path, &dsp_code)?;
    write_new_file(&test_path, &test_code)?;
    println!("creado instrumento: {}", dsp_path.display());
    println!("creado test RT:     {}", test_path.display());
    Ok(())
}

fn make_effect(name: &str, project: &Path) -> Result<(), String> {
    let snake = to_snake(name);
    let pascal = to_pascal(name);
    let dsp_path = project.join("src/dsp").join(format!("{snake}.rs"));
    let code = format!(
        "//! Efecto estéreo `{name}` generado con `sinter-kit make:effect`.\n\n\
         pub struct {pascal} {{\n\
         \x20   pub mix: f32,\n\
         \x20   pub bypass: bool,\n\
         }}\n\n\
         impl Default for {pascal} {{\n\
         \x20   fn default() -> Self {{\n\
         \x20       Self {{ mix: 0.5, bypass: false }}\n\
         \x20   }}\n\
         }}\n\n\
         impl {pascal} {{\n\
         \x20   pub fn prepare(&mut self, _sample_rate: f32, _max_block: usize) {{}}\n\n\
         \x20   /// Procesa un bloque estéreo sin asignar memoria.\n\
         \x20   pub fn process(&mut self, in_l: &[f32], in_r: &[f32], out_l: &mut [f32], out_r: &mut [f32]) {{\n\
         \x20       let frames = in_l.len().min(in_r.len()).min(out_l.len()).min(out_r.len());\n\
         \x20       if self.bypass {{\n\
         \x20           out_l[..frames].copy_from_slice(&in_l[..frames]);\n\
         \x20           out_r[..frames].copy_from_slice(&in_r[..frames]);\n\
         \x20           return;\n\
         \x20       }}\n\
         \x20       let wet = self.mix.clamp(0.0, 1.0);\n\
         \x20       let dry = 1.0 - wet;\n\
         \x20       for i in 0..frames {{\n\
         \x20           out_l[i] = in_l[i] * dry + in_l[i].tanh() * wet;\n\
         \x20           out_r[i] = in_r[i] * dry + in_r[i].tanh() * wet;\n\
         \x20       }}\n\
         \x20   }}\n\
         }}\n"
    );
    write_new_file(&dsp_path, &code)?;
    println!("creado efecto: {}", dsp_path.display());
    Ok(())
}

fn make_panel(name: &str, project: &Path) -> Result<(), String> {
    let path = project.join("panels").join(format!("{name}.yaml"));
    let yaml = format!(
        "schema: 1\n\
         title: {name}\n\
         theme: classic\n\
         rows:\n\
         \x20 - - id: k_cutoff\n\
         \x20     kind: knob\n\
         \x20     model: chicken_head\n\
         \x20     label: CUTOFF\n\
         \x20     bind: {name}.cutoff\n\
         \x20     value: 0.65\n\
         \x20   - id: k_res\n\
         \x20     kind: knob\n\
         \x20     model: knurled_alu\n\
         \x20     label: RES\n\
         \x20     bind: {name}.resonance\n\
         \x20     value: 0.25\n\
         \x20   - id: k_level\n\
         \x20     kind: fader\n\
         \x20     model: mixer_concave\n\
         \x20     label: LEVEL\n\
         \x20     bind: {name}.level\n\
         \x20     value: 0.75\n"
    );
    write_new_file(&path, &yaml)?;
    println!("creado panel: {}", path.display());
    Ok(())
}

fn make_theme(name: &str, project: &Path) -> Result<(), String> {
    let path = project.join("themes").join(format!("{name}.yaml"));
    let yaml = "schema: 1\n\
         base: classic\n\
         tokens:\n\
         \x20 accent: \"#e07a3f\"\n\
         \x20 light_angle: \"-125\"\n\
         \x20 relief: \"1.0\"\n";
    write_new_file(&path, yaml)?;
    println!("creado tema: {}", path.display());
    Ok(())
}

fn make_preset_bank(name: &str, project: &Path) -> Result<(), String> {
    let snake = to_snake(name);
    let path = project.join("src/presets").join(format!("{snake}.rs"));
    let code = format!(
        "//! Banco determinista `{name}` generado con `sinter-kit make:preset-bank`.\n\n\
         use sinter_kit_synth_api::presetgen::{{generate, Family}};\n\
         use sinter_kit_synth_api::FactoryPreset;\n\n\
         /// Genera 8 presets deterministas sin assets propietarios.\n\
         #[must_use]\n\
         pub fn factory_bank() -> &'static [FactoryPreset] {{\n\
         \x20   let families = [Family {{\n\
         \x20       category: \"{name}\",\n\
         \x20       nouns: &[\"Lead\", \"Pad\", \"Bass\", \"Pluck\"],\n\
         \x20       count: 8,\n\
         \x20   }}];\n\
         \x20   generate(&families, 0x51A7_E201, |_family, rng| {{\n\
         \x20       vec![\n\
         \x20           (\"cutoff\", rng.range(0.2, 0.9)),\n\
         \x20           (\"resonance\", rng.range(0.1, 0.7)),\n\
         \x20       ]\n\
         \x20   }})\n\
         }}\n"
    );
    write_new_file(&path, &code)?;
    println!("creado banco de presets: {}", path.display());
    Ok(())
}

fn write_new_file(path: &Path, content: &str) -> Result<(), String> {
    if path.exists() {
        return Err(format!("ya existe: {}", path.display()));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, content).map_err(|e| e.to_string())
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!("nombre no válido: {name}"));
    }
    Ok(())
}

fn to_snake(name: &str) -> String {
    name.replace('-', "_").to_ascii_lowercase()
}

fn to_pascal(name: &str) -> String {
    name.split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect()
}
