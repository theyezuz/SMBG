#![feature(proc_macro_hygiene)]

use smash::app::{lua_bind::*, ItemKind};
use smash::lib::lua_const::*;
use smash::lua2cpp::L2CFighterCommon;
use smashline::{Agent, Main};

// Cuánto crece con cada burla hacia abajo. Cámbialo a tu gusto.
const CRECIMIENTO: f32 = 1.5;

unsafe extern "C" fn champinon_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;
        // PRUEBA: agrandar a todos desde el inicio.
    PostureModule::set_scale(boma, 2.0, false);

    // Burla arriba: invoca un Super Champiñón.
    // Burla abajo: crece más, sin tope.
    if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_HI) {
    ItemModule::have_item(boma, ItemKind(*ITEM_KIND_MUSHROOM), 0, 0, false, false);
    }

    if ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_LW) {
        let actual = PostureModule::scale(boma);
        PostureModule::set_scale(boma, actual * CRECIMIENTO, false);
    }
}

#[skyline::main(name = "champinon_infinito")]
pub fn main() {
    Agent::new("fighter").on_line(Main, champinon_frame).install();
}
