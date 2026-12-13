use super::*;


// neutral b tuning
pub const NEUTRAL_B_STANCE_FRAMES: f32 = 28.0;
pub const NEUTRAL_B_THROW_START_FRAME: f32 = 8.0;
pub const NEUTRAL_B_SECOND_PAIR_TRIGGER_FRAME: f32 = 25.0;
pub const NEUTRAL_B_SECOND_PAIR_START_FRAME: f32 = 5.0;
pub const NEUTRAL_B_PAUSE_FRAME: f32 = 6.0;
pub const NEUTRAL_B_AIR_PAUSE_FRAME: f32 = 4.0;
pub const NEUTRAL_B_AIR_RATE: f32 = 1.4;
pub const NEUTRAL_B_AIR_LAND_FRAMES: i32 = 3;
pub const NEUTRAL_B_EX_RATE: f32 = 1.5;
pub const NEUTRAL_B_EX_PAIR_FRAME: f32 = 15.0;
pub const NEUTRAL_B_EX_PAIR_COUNT: i32 = 3;
pub const NEUTRAL_B_MOTION_PAIRS: &[(&str, &str)] =
    &[("special_n", "special_air_n"), ("special_n_turn", "special_air_n_turn")];

// state
pub const NEUTRAL_B_PHASE_TAP: i32 = 0;
pub const NEUTRAL_B_PHASE_STANCE: i32 = 1;
pub const NEUTRAL_B_PHASE_FIRST_PAIR: i32 = 2;
pub const NEUTRAL_B_PHASE_SECOND_PAIR: i32 = 3;
pub const NEUTRAL_B_PHASE_AIR_HOLD: i32 = 4;
pub const NEUTRAL_B_PHASE_EX_PAIRS: i32 = 5;
pub const NEUTRAL_B_PHASE_RAY: i32 = 6;
pub static mut NEUTRAL_B_PHASE: [i32; MAX_PLAYERS] = [NEUTRAL_B_PHASE_TAP; MAX_PLAYERS];
pub static mut NEUTRAL_B_PAIR_COUNT: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];

// air fan
pub const NEUTRAL_B_EX_AIR_START_FRAME: f32 = 8.0;
pub const NEUTRAL_B_EX_AIR_RATE: f32 = 1.3;
pub const NEUTRAL_B_EX_FAN_FRAME: f32 = 33.0;
pub const NEUTRAL_B_AIR_FAN_FRAME: f32 = 11.0;
pub const NEUTRAL_B_HOP_HEIGHT: f32 = 9.0;
pub const NEUTRAL_B_HOP_DRIFT: f32 = 0.15;
pub const NEUTRAL_B_AIR_DRIFT: f32 = 0.3;
pub const NEUTRAL_B_RECOIL_FRAMES: f32 = 12.0;
pub const NEUTRAL_B_RECOIL_UP: f32 = 5.0;
pub const NEUTRAL_B_RECOIL_BACK: f32 = 4.0;

// ray super
pub const RAY_SUPER_MOTION: &str = "final_ride_r";
pub const RAY_SUPER_TURN_FRAME: f32 = 14.0;
pub const RAY_SUPER_POINT_FRAME: f32 = 28.0;
pub const RAY_SUPER_RATES: [f32; 3] = [1.2, 1.6, 0.6];
pub const RAY_SUPER_HOLD_FRAMES: i32 = 32;
pub static mut RAY_SUPER_ELAPSED_FRAMES: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub const RAY_SUPER_SOUND: &str = crate::hooks::SOUND_RAY;

// ===========================================================================================================

// status scripts
pub unsafe extern "C" fn neutral_b_status_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    special_status_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_N, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_N)
}

pub unsafe extern "C" fn neutral_b_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_TAP;
    NEUTRAL_B_PAIR_COUNT[entry_id] = 0;
    if !start_special(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_N) {
        return refuse_special(fighter);
    }
    set_special_kinetics(module_accessor, false);
    start_neutral_b_mode(module_accessor);
    fighter.sub_shift_status_main(L2CValue::Ptr(neutral_b_status_loop as *const () as _))
}

pub unsafe extern "C" fn neutral_b_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    if NEUTRAL_B_PHASE[entry_id] == NEUTRAL_B_PHASE_AIR_HOLD
        && is_grounded(module_accessor)
        && SPECIAL_ELAPSED_FRAMES[entry_id] > NEUTRAL_B_AIR_LAND_FRAMES
    {
        return finish_special(fighter);
    }

    if StatusModule::is_situation_changed(module_accessor) && NEUTRAL_B_PHASE[entry_id] != NEUTRAL_B_PHASE_RAY {
        set_special_kinetics(module_accessor, false);
        swap_ground_air_motion(module_accessor, NEUTRAL_B_MOTION_PAIRS);
    }
    SPECIAL_ELAPSED_FRAMES[entry_id] += 1;

    if check_late_ex_chord(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_N) {
        start_neutral_b_mode(module_accessor);
        return 0.into();
    }
    let motion_kind = get_motion_kind(module_accessor);
    match NEUTRAL_B_PHASE[entry_id] {
        // tap or hold
        NEUTRAL_B_PHASE_TAP => {
            let is_air = !is_grounded(module_accessor);
            let pause_frame = if is_air { NEUTRAL_B_AIR_PAUSE_FRAME } else { NEUTRAL_B_PAUSE_FRAME };
            let is_held = is_special_still_held(module_accessor);

            if is_held
                && SPECIAL_ELAPSED_FRAMES[entry_id] < SPECIAL_HOLD_FRAMES
                && (SPECIAL_IS_DECIDING[entry_id] || MotionModule::frame(module_accessor) >= pause_frame)
            {
                if !SPECIAL_IS_DECIDING[entry_id] {
                    SPECIAL_IS_DECIDING[entry_id] = true;
                    play_special_motion_at(
                        module_accessor,
                        "special_n_turn",
                        "special_air_n_turn",
                        0.0,
                        0.0,
                        SPECIAL_DECIDE_BLEND_FRAMES,
                    );
                }
                MotionModule::set_rate(module_accessor, 0.0);

                if is_air {
                    KineticModule::clear_speed_all(module_accessor);
                }
                return 0.into();
            }
            if SPECIAL_IS_DECIDING[entry_id] && !is_held {
                SPECIAL_IS_DECIDING[entry_id] = false;
                play_special_motion_at(
                    module_accessor,
                    "special_n",
                    "special_air_n",
                    pause_frame,
                    if is_air { NEUTRAL_B_AIR_RATE } else { 1.0 },
                    SPECIAL_DECIDE_BLEND_FRAMES - 1.0,
                );
                return 0.into();
            }

            // held version
            if is_held
                && SPECIAL_ELAPSED_FRAMES[entry_id] >= SPECIAL_HOLD_FRAMES
                && (SPECIAL_IS_DECIDING[entry_id] || is_either_motion(motion_kind, "special_n", "special_air_n"))
            {
                SPECIAL_IS_DECIDING[entry_id] = false;
                if !is_air {
                    NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_STANCE;
                    MotionModule::change_motion(
                        module_accessor,
                        Hash40::new("special_n_turn"),
                        0.0,
                        1.0,
                        false,
                        4.0,
                        false,
                        false,
                    );
                    MotionModule::set_rate(
                        module_accessor,
                        MotionModule::end_frame(module_accessor) / NEUTRAL_B_STANCE_FRAMES,
                    );
                } else {
                    NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_AIR_HOLD;
                    MotionModule::change_motion(
                        module_accessor,
                        Hash40::new("special_air_n_turn"),
                        0.0,
                        1.0,
                        false,
                        3.0,
                        false,
                        false,
                    );
                    KineticModule::clear_speed_all(module_accessor);
                }
                return 0.into();
            }

            // tap throw speed
            let wanted_rate = if motion_kind == get_hash40("special_air_n") { NEUTRAL_B_AIR_RATE } else { 1.0 };
            if (MotionModule::rate(module_accessor) - wanted_rate).abs() > 1e-3 {
                MotionModule::set_rate(module_accessor, wanted_rate);
            }
        }
        // stance
        NEUTRAL_B_PHASE_STANCE => {
            if MotionModule::is_end(module_accessor) {
                NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_FIRST_PAIR;
                play_neutral_b_throw_from(module_accessor, NEUTRAL_B_THROW_START_FRAME);
            }
            return 0.into();
        }
        // first pair
        NEUTRAL_B_PHASE_FIRST_PAIR => {
            if MotionModule::frame(module_accessor) >= NEUTRAL_B_SECOND_PAIR_TRIGGER_FRAME {
                NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_SECOND_PAIR;
                play_neutral_b_throw_from(module_accessor, NEUTRAL_B_SECOND_PAIR_START_FRAME);
            }
            return 0.into();
        }
        // air hold
        NEUTRAL_B_PHASE_AIR_HOLD => {
            let current_frame = MotionModule::frame(module_accessor);
            let lr = PostureModule::lr(module_accessor);
            let is_ex_air = motion_kind == get_hash40(NEUTRAL_B_EX_AIR_MOTION);
            let throw_frame = if is_ex_air { NEUTRAL_B_EX_FAN_FRAME } else { NEUTRAL_B_AIR_FAN_FRAME };
            let x = PostureModule::pos_x(module_accessor);
            let y = PostureModule::pos_y(module_accessor);
            let z = PostureModule::pos_z(module_accessor);
            if current_frame < throw_frame {
                // hop
                KineticModule::clear_speed_all(module_accessor);
                let vel_y = (NEUTRAL_B_HOP_HEIGHT * 2.0 / throw_frame) * (1.0 - current_frame / throw_frame);
                PostureModule::set_pos(module_accessor, &Vector3f { x: x - NEUTRAL_B_HOP_DRIFT * lr, y: y + vel_y, z });
            } else if !is_ex_air && current_frame < throw_frame + NEUTRAL_B_RECOIL_FRAMES {
                // recoil
                KineticModule::clear_speed_all(module_accessor);
                let recoil_weight =
                    (2.0 / NEUTRAL_B_RECOIL_FRAMES) * (1.0 - (current_frame - throw_frame) / NEUTRAL_B_RECOIL_FRAMES);
                let vel_x = NEUTRAL_B_RECOIL_BACK * recoil_weight * lr;
                let vel_y = NEUTRAL_B_RECOIL_UP * recoil_weight;
                PostureModule::set_pos(module_accessor, &Vector3f { x: x - vel_x, y: y + vel_y, z });
            } else {
                PostureModule::set_pos(module_accessor, &Vector3f { x: x - NEUTRAL_B_AIR_DRIFT * lr, y, z });
            }

            // ex
            if SPECIAL_MODE[entry_id] == SPECIAL_MODE_EX
                && NEUTRAL_B_PAIR_COUNT[entry_id] == 0
                && current_frame >= NEUTRAL_B_EX_FAN_FRAME + 6.0
            {
                NEUTRAL_B_PAIR_COUNT[entry_id] = 1;
                crate::props::spawn_burger_fan(module_accessor);
            }
        }
        // ex pairs
        NEUTRAL_B_PHASE_EX_PAIRS => {
            if MotionModule::frame(module_accessor) >= NEUTRAL_B_EX_PAIR_FRAME
                && NEUTRAL_B_PAIR_COUNT[entry_id] < NEUTRAL_B_EX_PAIR_COUNT
            {
                NEUTRAL_B_PAIR_COUNT[entry_id] += 1;
                play_special_motion(module_accessor, "special_n", "special_air_n");
                MotionModule::set_rate(module_accessor, NEUTRAL_B_EX_RATE);
            }
        }

        // super
        NEUTRAL_B_PHASE_RAY => return ray_super_status_loop(fighter),
        _ => {}
    }

    if can_cancel_special(fighter) {
        return 1.into();
    }
    if MotionModule::is_end(module_accessor) {
        return finish_special(fighter);
    }
    0.into()
}

pub unsafe fn ray_super_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    if !is_grounded(module_accessor) {
        KineticModule::clear_speed_all(module_accessor);
    }

    // speed
    let current_frame = MotionModule::frame(module_accessor);
    let rate = if current_frame < RAY_SUPER_TURN_FRAME {
        RAY_SUPER_RATES[0]
    } else if current_frame < RAY_SUPER_POINT_FRAME {
        RAY_SUPER_RATES[1]
    } else {
        RAY_SUPER_RATES[2]
    };
    if MotionModule::is_end(module_accessor) {
        MotionModule::set_rate(module_accessor, 0.0);
    } else if (MotionModule::rate(module_accessor) - rate).abs() > 1e-3 {
        MotionModule::set_rate(module_accessor, rate);
    }

    // fire
    if RAY_SUPER_ELAPSED_FRAMES[entry_id] == 0 && current_frame >= RAY_SUPER_POINT_FRAME {
        RAY_SUPER_ELAPSED_FRAMES[entry_id] = 1;
        crate::props::spawn_ray(module_accessor);
        play_sound_on_accessor(module_accessor, RAY_SUPER_SOUND);
        return 0.into();
    }

    // pose hold 
    if RAY_SUPER_ELAPSED_FRAMES[entry_id] > 0 {
        RAY_SUPER_ELAPSED_FRAMES[entry_id] += 1;
        if RAY_SUPER_ELAPSED_FRAMES[entry_id] > RAY_SUPER_HOLD_FRAMES {
            return finish_special(fighter);
        }
    }
    0.into()
}


// helpers
pub unsafe fn start_neutral_b_mode(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    match SPECIAL_MODE[entry_id] {
        SPECIAL_MODE_SUPER => {
            NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_RAY;
            RAY_SUPER_ELAPSED_FRAMES[entry_id] = 0;
            play_sound_on_accessor(module_accessor, crate::hooks::SOUND_PARTY);
            KineticModule::clear_speed_all(module_accessor);
            MotionModule::change_motion(
                module_accessor,
                Hash40::new(RAY_SUPER_MOTION),
                0.0,
                RAY_SUPER_RATES[0],
                false,
                0.0,
                false,
                false,
            );
        }
        SPECIAL_MODE_EX => {
            if is_grounded(module_accessor) {
                NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_EX_PAIRS;
                play_special_motion(module_accessor, "special_n", "special_air_n");
                MotionModule::set_rate(module_accessor, NEUTRAL_B_EX_RATE);
            } else {
                NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_AIR_HOLD;
                MotionModule::change_motion(
                    module_accessor,
                    Hash40::new(NEUTRAL_B_EX_AIR_MOTION),
                    NEUTRAL_B_EX_AIR_START_FRAME,
                    NEUTRAL_B_EX_AIR_RATE,
                    false,
                    0.0,
                    false,
                    false,
                );
            }
        }
        _ => play_special_motion(module_accessor, "special_n", "special_air_n"),
    }
}

pub unsafe fn play_neutral_b_throw_from(module_accessor: Boma, start_frame: f32) {
    play_special_motion_at(module_accessor, "special_n", "special_air_n", start_frame, 1.0, 0.0);
}


// game scripts
pub unsafe extern "C" fn game_specialn(agent: &mut L2CAgentBase) {
    let module_accessor = agent.module_accessor;
    let entry_id = entry(module_accessor);

    let is_second_pair = NEUTRAL_B_PHASE[entry_id] == NEUTRAL_B_PHASE_SECOND_PAIR
        || (NEUTRAL_B_PHASE[entry_id] == NEUTRAL_B_PHASE_EX_PAIRS && NEUTRAL_B_PAIR_COUNT[entry_id] % 2 == 1);
    let first_height_index = if is_second_pair { 2 } else { 0 };

    if wait_frame(agent, 9.0) {
        if NEUTRAL_B_PHASE[entry_id] >= NEUTRAL_B_PHASE_FIRST_PAIR {
            crate::props::spawn_burger_with_index(
                module_accessor,
                crate::props::BURGER_MODE_STRAIGHT,
                first_height_index,
            );
        } else {
            crate::props::spawn_burger(module_accessor, crate::props::BURGER_MODE_ARC);
        }
        mark_projectile_released(module_accessor);
    }

    if wait_frame(agent, 13.0) && NEUTRAL_B_PHASE[entry_id] >= NEUTRAL_B_PHASE_FIRST_PAIR {
        crate::props::spawn_burger_with_index(
            module_accessor,
            crate::props::BURGER_MODE_STRAIGHT,
            first_height_index + 1,
        );
    }
}

pub unsafe extern "C" fn game_specialairn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 6.0) {
        crate::props::spawn_burger(agent.module_accessor, crate::props::BURGER_MODE_AIR);
        mark_projectile_released(agent.module_accessor);
    }
}

pub unsafe extern "C" fn game_specialairnturn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, NEUTRAL_B_AIR_FAN_FRAME) {
        crate::props::spawn_burger_fan(agent.module_accessor);
        mark_projectile_released(agent.module_accessor);
    }
}

pub unsafe extern "C" fn game_speciallwwallend(agent: &mut L2CAgentBase) {
    if wait_frame(agent, NEUTRAL_B_EX_FAN_FRAME) {
        crate::props::spawn_burger_fan(agent.module_accessor);
        mark_projectile_released(agent.module_accessor);
    }
}


// sound scripts
pub unsafe extern "C" fn sound_specialn(agent: &mut L2CAgentBase) {
    let entry_id = entry(agent.module_accessor);
    if wait_frame(agent, 8.0) {
        play_sound(agent, "se_captain_special_N04");
        if NEUTRAL_B_PHASE[entry_id] == NEUTRAL_B_PHASE_TAP {
            play_sound(agent, "vc_captain_004");
        }
    }
    if wait_frame(agent, 13.0) && NEUTRAL_B_PHASE[entry_id] >= NEUTRAL_B_PHASE_FIRST_PAIR {
        play_sound(agent, "se_captain_special_N04");
    }
    if wait_frame(agent, 15.0) && NEUTRAL_B_PHASE[entry_id] == NEUTRAL_B_PHASE_SECOND_PAIR {
        play_sound(agent, "se_captain_special_N03");
    }
}

pub unsafe extern "C" fn sound_specialairn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 5.0) {
        play_sound(agent, "se_captain_special_N04");
        play_sound(agent, "vc_captain_004");
    }
}

pub unsafe extern "C" fn sound_specialnturn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, "vc_captain_005");
    }
}

pub unsafe extern "C" fn sound_specialairnturn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 2.0) {
        play_sound(agent, "vc_captain_005");
    }
    if wait_frame(agent, NEUTRAL_B_AIR_FAN_FRAME) {
        play_sound(agent, "se_captain_special_N04");
        play_sound(agent, "se_captain_special_N03");
    }
}

pub unsafe extern "C" fn sound_speciallwwallend(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 2.0) {
        play_sound(agent, "vc_captain_005");
    }
    if wait_frame(agent, NEUTRAL_B_EX_FAN_FRAME) {
        play_sound(agent, "se_captain_special_N04");
        play_sound(agent, "se_captain_special_N03");
    }
}