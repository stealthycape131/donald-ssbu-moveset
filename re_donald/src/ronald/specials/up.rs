use super::*;


// up b rise
pub const UP_B_RISE_START_FRAME: i32 = 2;
pub const UP_B_RISE_FRAMES: f32 = 24.0;
pub const UP_B_RISE_VEL_Y: f32 = 3.6;
pub const UP_B_RISE_VEL_X: f32 = 0.66;
pub const UP_B_CANCEL_FRAME: f32 = 14.0;

// heavy genocide cutter builder
pub static mut UP_B_IS_HEAVY: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut HEAVY_CUTTER_FRAME_OFFSET: [f32; MAX_PLAYERS] = [0.0; MAX_PLAYERS];
pub static mut HEAVY_CUTTER_VICTIM_ID: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];

pub const HEAVY_CUTTER_AIR_OFFSET: f32 = 6.0;
pub const HEAVY_CUTTER_RISE_FRAME: f32 = 6.0;
pub const HEAVY_CUTTER_RISE_END_FRAME: f32 = 30.0;
pub const HEAVY_CUTTER_RISE_VEL_Y: f32 = 3.5;
pub const HEAVY_CUTTER_RISE_VEL_X: f32 = 0.45;
pub const HEAVY_CUTTER_CATCH_RADIUS: f32 = 30.0;
pub const HEAVY_CUTTER_FIRST_KICK_FRAME: f32 = 9.0;
pub const HEAVY_CUTTER_FIRST_KICK_END_FRAME: f32 = 18.0;
pub const HEAVY_CUTTER_SECOND_KICK_FRAME: f32 = 29.0;
pub const HEAVY_CUTTER_SECOND_KICK_END_FRAME: f32 = 42.0;
pub const HEAVY_CUTTER_HOLD_X: f32 = 7.0;
pub const HEAVY_CUTTER_HOLD_Y: f32 = 6.0;

// =========================================================================================================================

// status scripts
pub unsafe extern "C" fn up_b_status_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    special_status_pre(fighter, *FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_HI, *FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_HI)
}

pub unsafe extern "C" fn up_b_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    if !start_special(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_HI) {
        return refuse_special(fighter);
    }
    set_special_kinetics(module_accessor, false);

    if !is_grounded(module_accessor) {
        KineticModule::clear_speed_all(module_accessor);
    }
    let entry_id = entry(module_accessor);
    UP_B_IS_HEAVY[entry_id] = false;
    if SPECIAL_MODE[entry_id] == SPECIAL_MODE_EX {
        start_heavy_cutter(module_accessor, 0.0);
    } else {
        play_special_motion(module_accessor, "special_hi", "special_air_hi");
    }
    fighter.sub_shift_status_main(L2CValue::Ptr(up_b_status_loop as *const () as _))
}

pub unsafe extern "C" fn up_b_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    // hitlag fix
    let is_frozen = StopModule::is_stop(module_accessor)
        || WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_HIT_STOP_ATTACK_SUSPEND_FRAME) > 0;
    if !is_frozen {
        SPECIAL_ELAPSED_FRAMES[entry_id] += 1;
    }
    let clip_frame = MotionModule::frame(module_accessor) as i32 + 1;
    let rise_frame = (clip_frame - UP_B_RISE_START_FRAME) as f32;

    if check_late_ex_chord(module_accessor, *FIGHTER_STATUS_KIND_SPECIAL_HI) {
        start_heavy_cutter(module_accessor, MotionModule::frame(module_accessor));
    }
    if UP_B_IS_HEAVY[entry_id] {
        return heavy_cutter_status_loop(fighter);
    }

    // take off
    if rise_frame >= 0.0
        && is_grounded(module_accessor)
        && get_motion_kind(module_accessor) == get_hash40("special_hi")
    {
        take_off(module_accessor);
        MotionModule::change_motion_inherit_frame(
            module_accessor,
            Hash40::new("special_air_hi"),
            -1.0,
            1.0,
            0.0,
            false,
            false,
        );
    }
    let lr = PostureModule::lr(module_accessor);

    let is_rising = (0.0..UP_B_RISE_FRAMES * 0.5).contains(&rise_frame);
    if is_rising && is_grounded(module_accessor) && !is_frozen {
        trace!("p{} up B: back on the floor at t {} during the rise, lifted again", entry_id, clip_frame);
        take_off(module_accessor);
    }

    // rise speed
    if !is_grounded(module_accessor) && (0.0..UP_B_RISE_FRAMES).contains(&rise_frame) {
        let rise_progress = rise_frame / UP_B_RISE_FRAMES;
        sv_kinetic_energy!(
            set_speed,
            fighter,
            FIGHTER_KINETIC_ENERGY_ID_GRAVITY,
            UP_B_RISE_VEL_Y * (1.0 - rise_progress)
        );
        let vel_x = (UP_B_RISE_VEL_X + 0.3 * ControlModule::get_stick_x(module_accessor) * lr).max(0.1) * lr;
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, vel_x, 0.0);
    }

    // landing
    if !is_rising && !is_frozen && rise_frame > 4.0 && is_grounded(module_accessor) {
        play_sound_on_accessor(module_accessor, "se_captain_special_H02");
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }

    // air cancels
    if !is_frozen && !is_grounded(module_accessor) && MotionModule::frame(module_accessor) >= UP_B_CANCEL_FRAME {
        for transition_group in [
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ATTACK,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ESCAPE,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_JUMP_AERIAL,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL,
            *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF,
        ] {
            WorkModule::enable_transition_term_group(module_accessor, transition_group);
        }
        if fighter.sub_air_check_fall_common().get_bool() {
            return 1.into();
        }
    }

    if rise_frame >= UP_B_RISE_FRAMES + 6.0 || MotionModule::is_end(module_accessor) {
        return finish_special(fighter);
    }
    0.into()
}

pub unsafe fn heavy_cutter_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    let timeline_frame = MotionModule::frame(module_accessor) + HEAVY_CUTTER_FRAME_OFFSET[entry_id];
    let lr = PostureModule::lr(module_accessor);
    let is_before_second_kick = timeline_frame < HEAVY_CUTTER_SECOND_KICK_FRAME;

    if AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT)
        && HEAVY_CUTTER_VICTIM_ID[entry_id] == 0
        && is_before_second_kick
    {
        let mut nearest_victim = (0u32, HEAVY_CUTTER_CATCH_RADIUS);
        pinch::for_each_opponent(module_accessor, |victim, distance| {
            if distance < nearest_victim.1 && StopModule::is_stop(victim) {
                nearest_victim = ((*victim).battle_object_id, distance);
            }
        });
        HEAVY_CUTTER_VICTIM_ID[entry_id] = nearest_victim.0;
    }

        let victim_id = HEAVY_CUTTER_VICTIM_ID[entry_id];
    if victim_id != 0 && is_before_second_kick {
        if app::sv_battle_object::is_active(victim_id) {
            let victim = app::sv_battle_object::module_accessor(victim_id);
            KineticModule::clear_speed_all(victim);
            let x = PostureModule::pos_x(module_accessor) + HEAVY_CUTTER_HOLD_X * lr;
            let y = PostureModule::pos_y(module_accessor) + HEAVY_CUTTER_HOLD_Y;
            PostureModule::set_pos(victim, &Vector3f { x, y, z: PostureModule::pos_z(victim) });
        } else {
            HEAVY_CUTTER_VICTIM_ID[entry_id] = 0;
        }
    } else if !is_before_second_kick {
        HEAVY_CUTTER_VICTIM_ID[entry_id] = 0;
    }

    // take off
    let is_take_off_frame = (HEAVY_CUTTER_RISE_FRAME..HEAVY_CUTTER_RISE_FRAME + 1.0).contains(&timeline_frame);
    if is_take_off_frame && is_grounded(module_accessor) {
        take_off(module_accessor);
    }
    let is_rising = (HEAVY_CUTTER_RISE_FRAME..HEAVY_CUTTER_RISE_END_FRAME).contains(&timeline_frame);
    if !is_grounded(module_accessor) && is_rising {
        // rise
        let rise_frames = HEAVY_CUTTER_RISE_END_FRAME - HEAVY_CUTTER_RISE_FRAME;
        let rise_progress = (timeline_frame - HEAVY_CUTTER_RISE_FRAME) / rise_frames;
        let vel_y = HEAVY_CUTTER_RISE_VEL_Y * (1.0 - rise_progress).max(0.0).powf(0.8);
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_GRAVITY, vel_y);
        let vel_x = (HEAVY_CUTTER_RISE_VEL_X + 0.35 * ControlModule::get_stick_x(module_accessor) * lr).max(0.1) * lr;
        sv_kinetic_energy!(set_speed, fighter, FIGHTER_KINETIC_ENERGY_ID_CONTROL, vel_x, 0.0);
    }

    // landing
    if is_grounded(module_accessor) && timeline_frame > HEAVY_CUTTER_RISE_END_FRAME + 1.0 {
        play_sound_on_accessor(module_accessor, "se_captain_special_H02");
        fighter.change_status(FIGHTER_STATUS_KIND_LANDING.into(), false.into());
        return 1.into();
    }

    // ledge grab (rugal needs this)
    if !is_grounded(module_accessor) && timeline_frame >= HEAVY_CUTTER_SECOND_KICK_END_FRAME {
        GroundModule::set_cliff_check(
            module_accessor,
            app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_ALWAYS_BOTH_SIDES),
        );
        if GroundModule::can_entry_cliff(module_accessor) == 1 {
            fighter.change_status(FIGHTER_STATUS_KIND_CLIFF_CATCH_MOVE.into(), false.into());
            return 1.into();
        }
    }
    if timeline_frame >= HEAVY_CUTTER_SECOND_KICK_END_FRAME + 6.0 || MotionModule::is_end(module_accessor) {
        return finish_special(fighter);
    }
    0.into()
}


// helpers
unsafe fn take_off(module_accessor: Boma) {
    StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_AIR), false);
    GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    KineticModule::change_kinetic(module_accessor, *FIGHTER_KINETIC_TYPE_FALL);
}

pub unsafe fn start_heavy_cutter(module_accessor: Boma, up_b_frame: f32) {
    let entry_id = entry(module_accessor);
    UP_B_IS_HEAVY[entry_id] = true;
    HEAVY_CUTTER_VICTIM_ID[entry_id] = 0;

    let is_on_ground = is_grounded(module_accessor);
    HEAVY_CUTTER_FRAME_OFFSET[entry_id] = if is_on_ground { 0.0 } else { HEAVY_CUTTER_AIR_OFFSET };
    if !is_on_ground {
        KineticModule::clear_speed_all(module_accessor);
    }
    let motion_name = if is_on_ground { "special_hi_catch" } else { "special_hi_throw" };

    let start_frame = (up_b_frame - HEAVY_CUTTER_FRAME_OFFSET[entry_id]).max(0.0);
    MotionModule::change_motion(module_accessor, Hash40::new(motion_name), start_frame, 1.0, false, 0.0, false, false);
    trace!("p{} up B: heavy Genocide Cutter ({})", entry_id, motion_name);
}


// game scripts
pub unsafe extern "C" fn game_specialhi(agent: &mut L2CAgentBase) {
    let link_hit_count = 4;
    for hit_index in 0..link_hit_count {
        let hit_frame = 3.0 + 2.0 * hit_index as f32;
        if wait_frame(agent, hit_frame) {
            clear_hitboxes(agent);

            let carry_height = 8.0 + 3.0 * hit_index as f32;
            set_capsule_hitbox(agent, 0, Hit::cut(2.5, 361, 100, 0).carry().lag(0.8), 6.5, 4.0, 6.5, 14.8, 5.6);
            carry(agent, 0, 6.0, carry_height + 6.0, 2);

            // beam sound
            if hit_index == 0 && macros::is_excute(agent) {
                play_sound_on_accessor(agent.module_accessor, "se_captain_special_S02");
            }
        }
    }

    // launcher
    let launcher_frame = 3.0 + 2.0 * link_hit_count as f32;
    if wait_frame(agent, launcher_frame) {
        clear_hitboxes(agent);
        set_capsule_hitbox(agent, 0, Hit::cut(7.0, 80, 70, 70).lag(1.8), 5.3, 8.0, 5.3, 16.0, 6.0);
    }
    if wait_frame(agent, launcher_frame + 3.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn game_specialhicatch(agent: &mut L2CAgentBase) {
    set_heavy_cutter_hitboxes(agent, 0.0);
}

pub unsafe extern "C" fn game_specialhithrow(agent: &mut L2CAgentBase) {
    set_heavy_cutter_hitboxes(agent, HEAVY_CUTTER_AIR_OFFSET);
}

pub unsafe fn set_heavy_cutter_hitboxes(agent: &mut L2CAgentBase, frame_offset: f32) {
    let get_clip_frame = |ground_frame: f32| (ground_frame - frame_offset).max(1.0);

    if wait_frame(agent, get_clip_frame(5.0)) {
        macros::WHOLE_HIT(agent, *HIT_STATUS_XLU);
    }
    if wait_frame(agent, get_clip_frame(6.0)) {
        let hit_data = Hit::kick(3.0, 90, 100, 0).fixed_knockback(85).lag(0.8);
        set_capsule_hitbox(agent, 0, hit_data, 5.0, 2.0, 7.0, 13.0, 6.5);
        AttackModule::set_add_reaction_frame(agent.module_accessor, 0, 8.0, false);
    }

    // first crescent kick
    if wait_frame(agent, get_clip_frame(HEAVY_CUTTER_FIRST_KICK_FRAME)) {
        macros::WHOLE_HIT(agent, *HIT_STATUS_NORMAL);
        clear_hitboxes(agent);
        let hit_data = Hit::kick(3.0, 88, 100, 0).fixed_knockback(95).lag(0.8).rehit(3);
        atk(agent, 0, "footr", hit_data, 5.0, [0.0, 0.0, 0.0], None);
        atk(agent, 1, "kneer", hit_data, 4.0, [0.0, 0.0, 0.0], None);

        AttackModule::set_add_reaction_frame(agent.module_accessor, 0, 15.0, false);
        AttackModule::set_add_reaction_frame(agent.module_accessor, 1, 15.0, false);
    }
    if wait_frame(agent, get_clip_frame(HEAVY_CUTTER_FIRST_KICK_END_FRAME)) {
        clear_hitboxes(agent);
    }

    // second crescent kick
    if wait_frame(agent, get_clip_frame(HEAVY_CUTTER_SECOND_KICK_FRAME)) {
        atk(agent, 0, "footl", Hit::kick(12.0, 75, 95, 65).lag(1.6).sound_extra_large(), 5.0, [0.0, 0.0, 0.0], None);
        atk(agent, 1, "kneel", Hit::kick(11.0, 75, 90, 60).lag(1.6).sound_extra_large(), 4.0, [0.0, 0.0, 0.0], None);
    }
    if wait_frame(agent, get_clip_frame(HEAVY_CUTTER_SECOND_KICK_END_FRAME)) {
        clear_hitboxes(agent);
    }
}


// sound scripts
pub unsafe extern "C" fn sound_specialhi(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, "se_captain_special_H01");
    }
    if wait_frame(agent, 2.0) {
        play_sound(agent, "se_captain_swing_l");
    }
}

pub unsafe extern "C" fn sound_specialhicatch(agent: &mut L2CAgentBase) {
    play_heavy_cutter_sounds(agent, 0.0);
}

pub unsafe extern "C" fn sound_specialhithrow(agent: &mut L2CAgentBase) {
    play_heavy_cutter_sounds(agent, HEAVY_CUTTER_AIR_OFFSET);
}

pub unsafe fn play_heavy_cutter_sounds(agent: &mut L2CAgentBase, frame_offset: f32) {
    let get_clip_frame = |ground_frame: f32| (ground_frame - frame_offset).max(1.0);
    if wait_frame(agent, 1.0) {
        play_sound(agent, "se_captain_special_H01");
    }
    if wait_frame(agent, get_clip_frame(HEAVY_CUTTER_FIRST_KICK_FRAME - 1.0)) {
        play_sound(agent, "se_captain_swing_l");
        play_sound(agent, "se_captain_special_S02");
    }
    if wait_frame(agent, get_clip_frame(HEAVY_CUTTER_SECOND_KICK_FRAME - 1.0)) {
        play_sound(agent, "se_captain_swing_l");
    }
}