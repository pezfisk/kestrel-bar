slint::include_modules!();

use chrono::Local;
use display_info::DisplayInfo;
use slint::{Model, ModelRc, VecModel};
use spell_framework::{
    cast_spell, enchant_spells,
    layer_properties::{LayerAnchor, LayerType, WindowConf},
    slint_adapter::SpellMultiWinHandler,
    wayland_adapter::SpellWin,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let displays = DisplayInfo::all().map_err(|e| format!("Display Error: {}", e))?;

    let mut spell_configs = Vec::new();
    for display in &displays {
        let window_conf = WindowConf::builder()
            .width(display.width)
            .height(45u32)
            .exclusive_zone(45)
            .anchor_1(LayerAnchor::TOP)
            .monitor(display.name.clone())
            .build()?;

        let bar_id = format!("kestrel-bar-{}", display.name);
        spell_configs.push((bar_id, window_conf));
    }

    // 2. Initialize the SpellWin backend using the references.
    // This sets up the Wayland surfaces BEFORE Slint starts.
    let configs_ref: Vec<(&str, WindowConf)> = spell_configs
        .iter()
        .map(|(name, conf)| (name.as_str(), conf.clone()))
        .collect();

    let windows = SpellMultiWinHandler::conjure_spells(configs_ref);

    // 3. NOW it is safe to initialize Slint windows.
    let mut ui_instances = Vec::new();
    let mut ui_weak_handles = Vec::new();

    for _ in 0..displays.len() {
        let ui = BarWindow::new()?;
        ui_weak_handles.push(ui.as_weak());
        ui_instances.push(Some(ui));
    }

    // 3. Setup the Global Timer
    let global_timer = slint::Timer::default();
    global_timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(1000),
        move || {
            let time_str =
                slint::SharedString::from(Local::now().format("%a %d %b  %H:%M:%S").to_string());
            for weak_handle in &ui_weak_handles {
                if let Some(ui) = weak_handle.upgrade() {
                    ui.set_time_text(time_str.clone());
                }
            }
        },
    );

    enchant_spells(windows, vec![None], vec![None])
}
