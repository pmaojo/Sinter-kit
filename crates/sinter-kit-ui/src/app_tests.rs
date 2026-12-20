//! Tests de la capa aplicación: modelos, gesto, teclado, DSL y YAML.

use crate::app_automation::AutomationLaneDoc;
use crate::app_browser::{BrowserDoc, PresetListDoc};
use crate::app_controls::{ContextMenuDoc, DialogDoc, DropdownDoc};
use crate::app_number::NumberFieldDoc;
use crate::app_session::{ClipState, SessionGridDoc};
use crate::dsl::PanelBuilder;
use crate::editors::EditorDoc;
use crate::interactive::PanelController;
use crate::theme::Theme;

fn controller() -> PanelController {
    let panel = PanelBuilder::new("APP")
        .theme("classic_synth")
        .row(|r| {
            r.session_grid("session", SessionGridDoc::default());
            r.browser("browser", BrowserDoc::default());
        })
        .row(|r| {
            r.automation_lane("auto", AutomationLaneDoc::default());
            r.preset_list("presets", PresetListDoc::default());
        })
        .row(|r| {
            r.dropdown("wave", DropdownDoc::default());
            r.number_field("tempo", NumberFieldDoc::default());
            r.context_menu("menu", ContextMenuDoc::default());
        })
        .row(|r| {
            r.modal_dialog("dialog", DialogDoc::default());
        })
        .build()
        .unwrap();
    PanelController::new(panel, Theme::classic_synth())
}

fn rect_of(c: &PanelController, id: &str) -> crate::display::Rect {
    let rects = c.panel.layout();
    c.panel
        .rows
        .iter()
        .flatten()
        .zip(rects.iter())
        .find(|(comp, _)| comp.id == id)
        .map(|(_, r)| *r)
        .unwrap()
}

#[test]
fn session_launch_queue_scene_and_solo() {
    let mut doc = SessionGridDoc::default();
    doc.tracks[0].clips[0] = Some(crate::app_session::SessionClip::new("A", 2.0));
    doc.tracks[0].clips[1] = Some(crate::app_session::SessionClip::new("B", 2.0));
    assert!(doc.launch_clip(0, 0));
    assert_eq!(
        doc.tracks[0].clips[0].as_ref().unwrap().state,
        ClipState::Queued
    );
    doc.apply_queued();
    assert_eq!(
        doc.tracks[0].clips[0].as_ref().unwrap().state,
        ClipState::Playing
    );
    // Lanzar otro de la pista apaga el anterior al aplicar la cola.
    doc.launch_clip(0, 1);
    doc.apply_queued();
    assert_eq!(
        doc.tracks[0].clips[0].as_ref().unwrap().state,
        ClipState::Stopped
    );
    assert_eq!(
        doc.tracks[0].clips[1].as_ref().unwrap().state,
        ClipState::Playing
    );
    // Escena encola su fila; solo manda sobre mute.
    doc.launch_scene(0);
    assert_eq!(
        doc.tracks[0].clips[0].as_ref().unwrap().state,
        ClipState::Queued
    );
    doc.tracks[1].solo = true;
    doc.tracks[1].muted = true;
    assert!(!doc.audible(0) && !doc.audible(1));
    doc.tracks[1].muted = false;
    assert!(doc.audible(1) && !doc.audible(0));
    // Tick cruza el compás y aplica colas; el progreso avanza.
    doc.tick(2.0, 120.0);
    assert_eq!(
        doc.tracks[0].clips[0].as_ref().unwrap().state,
        ClipState::Playing
    );
    assert!(doc.tracks[0].clips[0].as_ref().unwrap().progress > 0.0);
}

#[test]
fn automation_curve_points_and_value() {
    let mut doc = AutomationLaneDoc::default();
    assert!((doc.value_at(0.0) - 0.25).abs() < 0.001);
    let linear = doc.value_at(2.0);
    doc.set_curve(0, 1.0);
    assert!(doc.value_at(2.0) < linear, "curva convexa baja el medio");
    let idx = doc.add_point(6.0, 0.5);
    doc.move_point(idx, 6.5, 0.7);
    assert_eq!(doc.points[idx].beat, 6.5);
    assert!(doc.remove_point(idx));
    assert!(!doc.remove_point(99));
}

#[test]
fn browser_tree_search_and_presets() {
    let mut doc = BrowserDoc::default();
    let all = doc.visible_indices().len();
    doc.toggle(0);
    assert!(doc.visible_indices().len() < all, "colapsar oculta hijos");
    doc.toggle(0);
    doc.set_query("kick");
    let vis = doc.visible_indices();
    assert!(vis.iter().any(|&i| doc.nodes[i].name.contains("Kick")));
    assert!(
        vis.iter().any(|&i| doc.nodes[i].name == "Sounds"),
        "ancestro visible"
    );
    doc.set_query("");
    doc.move_selection(1);
    assert!(doc.selected.is_some());

    let mut presets = PresetListDoc::default();
    assert_eq!(presets.categories().len(), 5);
    presets.set_category(Some("Bass".into()));
    assert_eq!(presets.visible_indices().len(), 2);
    presets.step(1);
    let sel = presets.selected.unwrap();
    assert_eq!(presets.presets[sel].category, "Bass");
    let fav = presets.presets[sel].favorite;
    presets.toggle_favorite(sel);
    assert_ne!(presets.presets[sel].favorite, fav);
}

#[test]
fn controls_menu_dialog_dropdown_number() {
    let mut menu = ContextMenuDoc::default();
    menu.move_highlight(1);
    assert!(menu.choose(menu.highlighted.unwrap()));
    assert!(menu.last_action.is_some() && !menu.open);
    assert!(!menu.choose(3), "separador no se elige");

    let mut dialog = DialogDoc::default();
    assert!(dialog.press_button(1));
    assert_eq!(dialog.result, Some(1));
    dialog.reopen();
    assert!(dialog.open && dialog.result.is_none());

    let mut drop = DropdownDoc::default();
    drop.toggle_open();
    drop.move_highlight(2);
    assert!(drop.choose(drop.highlighted));
    assert_eq!(drop.selected, 2);
    assert!(drop.type_ahead('n'));
    assert_eq!(drop.selected, 3);

    let mut num = NumberFieldDoc::default();
    num.nudge(4.0, false);
    assert_eq!(num.value, 124.0);
    num.begin_edit();
    num.editing = Some("98.5".into());
    assert!(num.edit_key("Enter"));
    assert_eq!(num.value, 98.5);
    num.set_value(9999.0);
    assert_eq!(num.value, 400.0);
}

#[test]
fn controller_gesture_and_keyboard() {
    let mut c = controller();
    // Sesión: clic en la primera celda de clip (con clip de demo no hay;
    // la matriz por defecto está vacía: el clic selecciona sin romper).
    let session = rect_of(&c, "session");
    c.pointer_down(session.x + 160.0, session.y + 130.0, 0);
    c.key("ArrowRight", false);
    c.key("m", false);
    match &c.panel.get_mut("session").unwrap().editor {
        Some(EditorDoc::SessionGrid(doc)) => {
            assert_eq!(doc.selected, Some((1, 0)));
            assert!(doc.tracks[1].muted);
        }
        _ => panic!("session doc"),
    }
    // Browser: teclear filtra.
    let browser = rect_of(&c, "browser");
    c.pointer_down(browser.x + 60.0, browser.y + 50.0, 10);
    for ch in ["k", "i", "c", "k"] {
        c.key(ch, false);
    }
    match &c.panel.get_mut("browser").unwrap().editor {
        Some(EditorDoc::Browser(doc)) => assert_eq!(doc.query, "kick"),
        _ => panic!("browser doc"),
    }
    // Número: flechas y tecleo.
    let tempo = rect_of(&c, "tempo");
    c.pointer_down(tempo.x + 60.0, tempo.y + 50.0, 20);
    c.pointer_up();
    c.key("ArrowUp", false);
    c.key("Enter", false);
    c.key("Backspace", false);
    c.key("5", false);
    c.key("Enter", false);
    match &c.panel.get_mut("tempo").unwrap().editor {
        Some(EditorDoc::NumberField(doc)) => assert_eq!(doc.value, 125.0),
        _ => panic!("number doc"),
    }
    // Dropdown: abrir con Enter y elegir con flecha+Enter.
    let wave = rect_of(&c, "wave");
    c.pointer_down(wave.x + 60.0, wave.y + 50.0, 30);
    c.key("ArrowDown", false);
    c.key("Enter", false);
    match &c.panel.get_mut("wave").unwrap().editor {
        Some(EditorDoc::Dropdown(doc)) => assert_eq!(doc.selected, 1),
        _ => panic!("dropdown doc"),
    }
    // Diálogo: Tab + Enter pulsa Delete.
    let dialog = rect_of(&c, "dialog");
    c.pointer_down(dialog.x + 60.0, dialog.y + 60.0, 40);
    c.key("Tab", false);
    c.key("Enter", false);
    match &c.panel.get_mut("dialog").unwrap().editor {
        Some(EditorDoc::ModalDialog(doc)) => assert_eq!(doc.result, Some(1)),
        _ => panic!("dialog doc"),
    }
}

#[test]
fn yaml_and_macro_declare_app_layer() {
    let yaml = std::fs::read_to_string("../../demo/panel-app.yaml").unwrap();
    let (panel, theme) = crate::yaml::load_panel(&yaml, None).unwrap();
    assert_eq!(panel.rows.iter().flatten().count(), 10);
    let dl = crate::draw_panel(&panel, &theme);
    assert!(dl.shapes.len() > 10);
    let panel = crate::panel! {
        title: "APP",
        theme: "classic_synth",
        row {
            session_grid session;
            automation_lane auto;
            browser browser;
            preset_list presets;
            context_menu menu;
            modal_dialog dialog;
            dropdown wave;
            number_field tempo;
            device_chain chain;
        }
    }
    .unwrap();
    assert_eq!(panel.rows[0].len(), 9);
}
