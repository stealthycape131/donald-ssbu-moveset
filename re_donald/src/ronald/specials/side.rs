use super::*;


// side b upper strength
pub const SIDE_B_STRENGTH_UNDECIDED: i32 = 0;
pub const SIDE_B_STRENGTH_LIGHT: i32 = 1;
pub const SIDE_B_STRENGTH_HEAVY: i32 = 2;
pub static mut SIDE_B_STRENGTH: [i32; MAX_PLAYERS] = [SIDE_B_STRENGTH_UNDECIDED; MAX_PLAYERS];
pub static mut SIDE_B_TRAVEL_STOPPED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];

// side b upper tuning
pub const SIDE_B_DECIDE_FRAMES: i32 = 10;
pub const SIDE_B_LIGHT_STOP_FRAME: f32 = 4.0;
pub const SIDE_B_EX_RATE: f32 = 1.3;
pub const SIDE_B_EX_DAMAGE_SCALE: f32 = 1.3;
pub const SIDE_B_MOTION_PAIRS: &[(&str, &str)] = &[("special_s_end", "special_air_s_end")];

// ===========================================================================================================

// status scripts
pub unsafe extern "C" fn side_b_status_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    special_status_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S)
}

pub unsafe extern "C" fn side_b_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    if !start_special(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_S) {
        return refuse_special(fighter);
    }
    set_special_kinetics(module_accessor, true);

    if !is_grounded(module_accessor) {
        KineticModule::clear_speed_all(module_accessor);
    }
    start_side_b_mode(module_accessor);
    fighter.sub_shift_status_main(L2CValue::Ptr(side_b_status_loop as *const () as _))
}

pub unsafe extern "C" fn side_b_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    if StatusModule::is_situation_changed(module_accessor) {
        set_special_kinetics(module_accessor, !SIDE_B_TRAVEL_STOPPED[entry_id]);
        swap_ground_air_motion(module_accessor, SIDE_B_MOTION_PAIRS);
        if SIDE_B_TRAVEL_STOPPED[entry_id] {
            KineticModule::clear_speed_all(module_accessor);
        }
    }
    SPECIAL_ELAPSED_FRAMES[entry_id] += 1;

    if check_late_ex_chord(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_S) {
        start_side_b_mode(module_accessor);
        return 0.into();
    }

    // light or heavy
    if SPECIAL_MODE[entry_id] == SPECIAL_MODE_NORMAL && SIDE_B_STRENGTH[entry_id] == SIDE_B_STRENGTH_UNDECIDED {
        let is_held = ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL);
        if !is_held || SPECIAL_ELAPSED_FRAMES[entry_id] >= SIDE_B_DECIDE_FRAMES {
            SIDE_B_STRENGTH[entry_id] = if is_held { SIDE_B_STRENGTH_HEAVY } else { SIDE_B_STRENGTH_LIGHT };
            MotionModule::set_rate(module_accessor, 1.0);
            trace!("p{} side B {}", entry_id, if is_held { "heavy" } else { "light" });
        } else {
            if !is_grounded(module_accessor) {
                KineticModule::clear_speed_all(module_accessor);
            }
            return 0.into();
        }
    }

    // light behavior
    if SIDE_B_STRENGTH[entry_id] == SIDE_B_STRENGTH_LIGHT
        && !SIDE_B_TRAVEL_STOPPED[entry_id]
        && MotionModule::frame(module_accessor) >= SIDE_B_LIGHT_STOP_FRAME
    {
        SIDE_B_TRAVEL_STOPPED[entry_id] = true;
        set_special_kinetics(module_accessor, false);
        KineticModule::clear_speed_all(module_accessor);
    }

    if can_cancel_special(fighter) {
        return 1.into();
    }
    if MotionModule::is_end(module_accessor) {
        return finish_special(fighter);
    }
    0.into()
}


// helpers
pub unsafe fn start_side_b_mode(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    let mode = SPECIAL_MODE[entry_id];

    SIDE_B_STRENGTH[entry_id] = if mode == SPECIAL_MODE_NORMAL { SIDE_B_STRENGTH_UNDECIDED } else { SIDE_B_STRENGTH_HEAVY };
    SIDE_B_TRAVEL_STOPPED[entry_id] = false;
    play_special_motion(module_accessor, "special_s_end", "special_air_s_end");
    if mode == SPECIAL_MODE_EX {
        MotionModule::set_rate(module_accessor, SIDE_B_EX_RATE);
    } else if mode == SPECIAL_MODE_NORMAL {
        MotionModule::set_rate(module_accessor, 0.0);
    }
}

pub unsafe fn is_side_b_light(entry_id: usize) -> bool {
    SIDE_B_STRENGTH[entry_id] == SIDE_B_STRENGTH_LIGHT
}


// game scripts
pub unsafe extern "C" fn game_specials(agent: &mut L2CAgentBase) {
    let entry_id = entry(agent.module_accessor);

    let is_ex = SPECIAL_MODE[entry_id] == SPECIAL_MODE_EX;
    let damage_scale = if is_ex { SIDE_B_EX_DAMAGE_SCALE } else { 1.0 };

    let make_link_hit = |damage: f32| Hit::punch(damage * damage_scale, 361, 100, 0).carry().lag(1.0).sound_large();
    let rush_hit = |agent: &mut L2CAgentBase, carry_x: f32, carry_y: f32| {
        clear_hitboxes(agent);
        set_capsule_hitbox(agent, 0, make_link_hit(1.5), -1.0, 4.0, 8.5, 15.0, 5.0);
        carry(agent, 0, carry_x, carry_y, 2);
    };
    let punch_hit = |agent: &mut L2CAgentBase, carry_x: f32, carry_y: f32| {
        clear_hitboxes(agent);
        set_capsule_hitbox(agent, 0, make_link_hit(2.5), 7.8, 3.6, 8.5, 15.0, 3.8);
        carry(agent, 0, carry_x, carry_y, 2);
    };

    if is_side_b_light(entry_id) {
        // light (on tap)
        for hit_frame in [2.0f32, 4.0] {
            if wait_frame(agent, hit_frame) {
                rush_hit(agent, 9.0, 8.0);
            }
        }
        for hit_frame in [8.0f32, 12.0] {
            if wait_frame(agent, hit_frame) {
                punch_hit(agent, 9.0, 8.0);
            }
            if wait_frame(agent, hit_frame + 1.0) {
                clear_hitboxes(agent);
            }
        }
        if wait_frame(agent, 18.0) {
            clear_hitboxes(agent);
            let finisher = Hit::punch(5.2, 79, 80, 70).lag(1.6).sound_extra_large();
            set_capsule_hitbox(agent, 0, finisher, 7.3, 8.0, 7.3, 19.6, 3.0);
        }
        if wait_frame(agent, 22.0) {
            clear_hitboxes(agent);
        }
        return;
    }

    // heavy rush
    for hit_frame in [2.0f32, 4.0, 6.0] {
        if wait_frame(agent, hit_frame) {
            rush_hit(agent, 11.0, 8.0);
        }
    }

    // punches
    for (punch_index, hit_frame) in [8.0f32, 10.0, 12.0, 14.0, 16.0].iter().enumerate() {
        if wait_frame(agent, *hit_frame) {
            punch_hit(agent, 11.0, 8.0);
        }
        if wait_frame(agent, hit_frame + 1.0) && punch_index < 4 {
            clear_hitboxes(agent);
        }
    }

    // finisher
    if is_ex {
        if wait_frame(agent, 17.0) {
            punch_hit(agent, 9.0, 10.0);
        }
        if wait_frame(agent, 19.0) {
            clear_hitboxes(agent);
            let finisher = Hit::punch(9.0, 88, 70, 95).lag(1.6).sound_extra_large();
            set_capsule_hitbox(agent, 0, finisher, 7.3, 8.0, 7.3, 19.6, 3.4);
        }
    } else if wait_frame(agent, 18.0) {
        clear_hitboxes(agent);
        let finisher = Hit::punch(7.0, 70, 80, 75).lag(1.6).sound_extra_large();
        set_capsule_hitbox(agent, 0, finisher, 7.3, 8.0, 7.3, 19.6, 3.2);
    }
    if wait_frame(agent, 22.0) {
        clear_hitboxes(agent);
    }
}


// sound scripts
pub unsafe extern "C" fn sound_specials(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, "se_common_dash_start");
        if SPECIAL_MODE[entry(agent.module_accessor)] == SPECIAL_MODE_EX {
            SoundModule::stop_se(agent.module_accessor, get_sound_hash("se_captain_special_S01"), 0);
            play_sound(agent, crate::hooks::SOUND_GO_EX);
        } else {
            play_sound(agent, "se_captain_special_S01");
        }
    }
    if wait_frame(agent, 8.0) {
        play_sound(agent, "se_captain_special_S03");
    }
    if wait_frame(agent, 18.0) {
        play_sound(agent, "se_captain_special_S03");
    }
}