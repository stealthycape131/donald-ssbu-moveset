use super::*;


// down b tuning
pub const DOWN_B_PAUSE_FRAME: f32 = 6.0;
pub const DOWN_B_TAP_RATE: f32 = 1.2;
pub const DOWN_B_GIRL_CALL_FRAME: f32 = 11.0;
pub const DOWN_B_MOTION_PAIRS: &[(&str, &str)] =
    &[("special_lw", "special_air_lw"), ("special_lw_end", "special_air_lw_end")];

// ==========================================================================================================

// status scripts
pub unsafe extern "C" fn down_b_status_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    special_status_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_LW, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_LW)
}

pub unsafe extern "C" fn down_b_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    if !start_special(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_LW) {
        return refuse_special(fighter);
    }
    set_special_kinetics(module_accessor, false);
    start_down_b_mode(module_accessor);
    fighter.sub_shift_status_main(L2CValue::Ptr(down_b_status_loop as *const () as _))
}

pub unsafe extern "C" fn down_b_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    if StatusModule::is_situation_changed(module_accessor) {
        set_special_kinetics(module_accessor, false);
        if SPECIAL_MODE[entry_id] != SPECIAL_MODE_SUPER {
            swap_ground_air_motion(module_accessor, DOWN_B_MOTION_PAIRS);
        }
    }
    SPECIAL_ELAPSED_FRAMES[entry_id] += 1;

    if check_late_ex_chord(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_LW) {
        start_down_b_mode(module_accessor);
        return 0.into();
    }
    let motion_kind = get_motion_kind(module_accessor);

    if SPECIAL_MODE[entry_id] == SPECIAL_MODE_SUPER {
        // donald girl rush
        let is_in_stance = is_either_motion(motion_kind, "special_lw_end_air", "special_air_lw_end_air");
        if !is_in_stance {
            if just_passed_frame(module_accessor, DOWN_B_GIRL_CALL_FRAME) {
                crate::props::summon_girl_rush(module_accessor);
            }
            if MotionModule::is_end(module_accessor) {
                if !crate::props::is_girl_rushing(module_accessor) {
                    return finish_special(fighter);
                }
                play_special_motion(module_accessor, "special_lw_end_air", "special_air_lw_end_air");
            }
            return 0.into();
        }

        if !crate::props::is_girl_rushing(module_accessor) {
            return finish_special(fighter);
        }
        return 0.into();
    }
    let is_clap_motion = is_either_motion(motion_kind, "special_lw_end", "special_air_lw_end");

    // tap or hold
    if SPECIAL_MODE[entry_id] == SPECIAL_MODE_NORMAL
        && (SPECIAL_IS_DECIDING[entry_id] || is_either_motion(motion_kind, "special_lw", "special_air_lw"))
    {
        let is_held = is_special_still_held(module_accessor);
        if is_held
            && SPECIAL_ELAPSED_FRAMES[entry_id] < SPECIAL_HOLD_FRAMES
            && (SPECIAL_IS_DECIDING[entry_id] || MotionModule::frame(module_accessor) >= DOWN_B_PAUSE_FRAME)
        {
            if !SPECIAL_IS_DECIDING[entry_id] {
                SPECIAL_IS_DECIDING[entry_id] = true;
                play_special_motion_at(
                    module_accessor,
                    "special_lw_end",
                    "special_air_lw_end",
                    0.0,
                    0.0,
                    SPECIAL_DECIDE_BLEND_FRAMES,
                );
            }
            MotionModule::set_rate(module_accessor, 0.0);
            return 0.into();
        }
        if is_held && SPECIAL_ELAPSED_FRAMES[entry_id] >= SPECIAL_HOLD_FRAMES {
            if !is_clap_motion {
                play_special_motion(module_accessor, "special_lw_end", "special_air_lw_end");
            }
            SPECIAL_IS_DECIDING[entry_id] = false;
            MotionModule::set_rate(module_accessor, 1.0);
            return 0.into();
        }
        if SPECIAL_IS_DECIDING[entry_id] {
            SPECIAL_IS_DECIDING[entry_id] = false;
            play_special_motion_at(
                module_accessor,
                "special_lw",
                "special_air_lw",
                DOWN_B_PAUSE_FRAME,
                DOWN_B_TAP_RATE,
                SPECIAL_DECIDE_BLEND_FRAMES - 1.0,
            );
            return 0.into();
        }
    }

    // donald girl call
    if is_clap_motion
        && MotionModule::rate(module_accessor) > 0.0
        && just_passed_frame(module_accessor, DOWN_B_GIRL_CALL_FRAME)
    {
        crate::props::summon_girl(module_accessor);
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
pub unsafe fn start_down_b_mode(module_accessor: Boma) {
    if SPECIAL_MODE[entry(module_accessor)] == SPECIAL_MODE_SUPER {
        play_special_motion(module_accessor, "special_lw_end", "special_air_lw_end");
        return;
    }
    play_special_motion(module_accessor, "special_lw", "special_air_lw");
}


// game scripts
pub unsafe extern "C" fn game_speciallw(agent: &mut L2CAgentBase) {
    let module_accessor = agent.module_accessor;
    let entry_id = entry(module_accessor);
    if wait_frame(agent, 8.0) {
        let thrown_food = if SPECIAL_MODE[entry_id] == SPECIAL_MODE_EX {
            crate::props::spawn_food_pair(module_accessor)
        } else {
            crate::props::spawn_food(module_accessor)
        };

        if let Some(is_shake) = thrown_food {
            let sound = if is_shake { "se_captain_special_L02" } else { "se_captain_special_L01" };
            play_sound_on_accessor(module_accessor, sound);
        }
        mark_projectile_released(module_accessor);
    }
}


// sound scripts
pub unsafe extern "C" fn sound_speciallw(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 7.0) {
        play_sound(agent, "se_captain_special_N04");
    }
}

pub unsafe extern "C" fn sound_speciallwend(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, "se_captain_special_S01");
    }
    if wait_frame(agent, DOWN_B_GIRL_CALL_FRAME) {
        play_sound(agent, "se_captain_special_H03");
    }
}