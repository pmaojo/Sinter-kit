//! Macro `panel!` del DSL declarativo.

/// DSL declarativo de panel. Ejemplo:
///
/// ```ignore
/// let panel = panel! {
///     title: "SINTER KIT",
///     theme: "classic",
///     row {
///         knob cutoff ChickenHead label "CUTOFF" bind "filter.cutoff" value 0.72;
///         vu master label "MASTER" value 0.8 value_r 0.74;
///     }
/// };
/// ```
#[macro_export]
macro_rules! panel {
    (title: $title:expr, theme: $theme:expr, $(row { $($body:tt)* })+) => {{
        let mut builder = $crate::dsl::PanelBuilder::new($title).theme($theme);
        $(builder = builder.row(|r| { $crate::panel_row!(r, $($body)*); });)+
        builder.build()
    }};
}

/// Interno de `panel!`: una fila de declaraciones terminadas en `;`.
#[macro_export]
macro_rules! panel_row {
    ($r:expr,) => {};
    ($r:expr, knob $id:ident $model:ident $($rest:tt)*) => {
        $r.knob(stringify!($id), $crate::component::KnobModel::$model);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, knob_color $id:ident ($color:expr) $($rest:tt)*) => {
        $r.knob(stringify!($id), $crate::component::KnobModel::MiniColor($color));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, fader $id:ident $model:ident $($rest:tt)*) => {
        $r.fader(stringify!($id), $crate::component::FaderModel::$model);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, fader_color $id:ident ($color:expr) $($rest:tt)*) => {
        $r.fader(stringify!($id), $crate::component::FaderModel::ChunkyColor($color));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, vu $id:ident $($rest:tt)*) => {
        $r.vu_twin(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, rocker $id:ident $model:ident $($rest:tt)*) => {
        $r.rocker(stringify!($id), $crate::component::RockerModel::$model);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, button $id:ident ($color:expr) $($rest:tt)*) => {
        $r.button(stringify!($id), $color);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, led $id:ident ($color:expr) $($rest:tt)*) => {
        $r.led(stringify!($id), $color);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, led_button $id:ident ($color:expr) $($rest:tt)*) => {
        $r.led_button(stringify!($id), $color);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, pad $id:ident ($color:expr) $($rest:tt)*) => {
        $r.pad(stringify!($id), $color);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, bat_toggle $id:ident $($rest:tt)*) => {
        $r.bat_toggle(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, rotary $id:ident ($n:expr) $($rest:tt)*) => {
        $r.rotary_switch(stringify!($id), $n);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, jack $id:ident $($rest:tt)*) => {
        $r.jack(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, banana_jack $id:ident ($color:expr) $($rest:tt)*) => {
        $r.banana_jack(stringify!($id), $color);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, lcd $id:ident ($text:expr) $($rest:tt)*) => {
        $r.lcd(stringify!($id), $text);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, step_row $id:ident ($pattern:expr) $($rest:tt)*) => {
        $r.step_row(stringify!($id), $pattern);
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, xy_pad $id:ident $($rest:tt)*) => {
        $r.xy_pad(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, hslider $id:ident $($rest:tt)*) => {
        $r.hslider(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, led_meter $id:ident $($rest:tt)*) => {
        $r.led_meter(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, piano $id:ident $($rest:tt)*) => {
        $r.piano(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, pitch_bend $id:ident $($rest:tt)*) => {
        $r.pitch_bend(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, mod_wheel $id:ident $($rest:tt)*) => {
        $r.mod_wheel(stringify!($id));
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, transport_bar $id:ident $($rest:tt)*) => {
        $r.transport_bar(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, patchbay $id:ident $($rest:tt)*) => {
        $r.patchbay(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, session_grid $id:ident $($rest:tt)*) => {
        $r.session_grid(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, automation_lane $id:ident $($rest:tt)*) => {
        $r.automation_lane(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, browser $id:ident $($rest:tt)*) => {
        $r.browser(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, preset_list $id:ident $($rest:tt)*) => {
        $r.preset_list(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, context_menu $id:ident $($rest:tt)*) => {
        $r.context_menu(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, modal_dialog $id:ident $($rest:tt)*) => {
        $r.modal_dialog(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, dropdown $id:ident $($rest:tt)*) => {
        $r.dropdown(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, number_field $id:ident $($rest:tt)*) => {
        $r.number_field(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
    ($r:expr, device_chain $id:ident $($rest:tt)*) => {
        $r.device_chain(stringify!($id), Default::default());
        $crate::panel_attrs!($r, $($rest)*);
    };
}

/// Interno: atributos `label/bind/value/value_r` hasta el `;`.
#[macro_export]
macro_rules! panel_attrs {
    ($r:expr, label $v:literal $($rest:tt)*) => { $r.label($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, bind $v:literal $($rest:tt)*) => { $r.bind($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, value $v:literal $($rest:tt)*) => { $r.value($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, value_r $v:literal $($rest:tt)*) => { $r.value_r($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, aux $v:literal $($rest:tt)*) => { $r.aux($v); $crate::panel_attrs!($r, $($rest)*); };
    ($r:expr, ; $($rest:tt)*) => { $crate::panel_row!($r, $($rest)*); };
    ($r:expr,) => {};
}
