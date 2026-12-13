use {
    smash::{
        app::{self, lua_bind::*},
        lib::{lua_const::*, L2CValue},
        lua2cpp::{L2CAgentBase, L2CFighterCommon},
        phx::{Hash40, Vector3f},
    },
    smash_script::*,
    smashline::*,
};
use crate::util::*;
use crate::ronald::systems::pinch;
use crate::ronald::systems::cancel::mark_projectile_released;
use crate::ronald::systems::frame::{EX_CHORD_STARTED, EX_CHORD_WINDOW_FRAMES};


mod neutral;
mod side;
mod up;
mod down;
pub use {
    neutral::*,
    side::*,
    up::*,
    down::*,
};

// modes
pub const SPECIAL_MODE_NORMAL: i32 = 0;
pub const SPECIAL_MODE_EX: i32 = 1;
pub const SPECIAL_MODE_SUPER: i32 = 2;
pub static mut SPECIAL_MODE: [i32; MAX_PLAYERS] = [SPECIAL_MODE_NORMAL; MAX_PLAYERS];
pub const SPECIAL_EX_COSTS: [f32; pinch::SPECIAL_SLOT_COUNT] = [10.0, 13.0, 13.0, 10.0];
pub const SUPER_FREEZE_FRAMES: i32 = 30;
pub const SUPER_FLASH_COLOR: (f32, f32, f32) = (0.2, 0.5, 1.0);
pub const EX_FLASH_COLOR: (f32, f32, f32) = (1.0, 0.9, 0.15);

// tap or hold
pub const SPECIAL_HOLD_FRAMES: i32 = 20;
pub const SPECIAL_DECIDE_BLEND_FRAMES: f32 = 4.0;
pub static mut SPECIAL_IS_DECIDING: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut SPECIAL_BUTTON_RELEASED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];

// states
pub static mut SPECIAL_WAS_REFUSED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut SPECIAL_ELAPSED_FRAMES: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];

// neutral b ex air 
pub const NEUTRAL_B_EX_AIR_MOTION: &str = "special_lw_wall_end";

// ===========================================================================================================
// should find a way to stop making this file longer than it is :S

pub fn install() {
    use Priority::Low as LowPriority;
    let mut agent = Agent::new("captain");

    agent
        .set_costume(costumes())
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_N, neutral_b_status_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_N, neutral_b_status_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_N, special_status_end)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_S, side_b_status_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, side_b_status_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_S, special_status_end)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_HI, up_b_status_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_HI, up_b_status_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_HI, special_status_end)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_LW, down_b_status_pre)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_LW, down_b_status_main)
        .status(End, *FIGHTER_STATUS_KIND_SPECIAL_LW, special_status_end);

    let special_scripts: &[(&str, AcmdFunction, AcmdFunction)] = &[
        ("specialn", game_specialn, sound_specialn),
        ("specialairn", game_specialairn, sound_specialairn),
        ("specialnturn", script_blank, sound_specialnturn),
        ("specialairnturn", game_specialairnturn, sound_specialairnturn),
        ("speciallwwallend", game_speciallwwallend, sound_speciallwwallend),
        ("specialsend", game_specials, sound_specials),
        ("specialairsend", game_specials, sound_specials),
        ("specialhi", game_specialhi, sound_specialhi),
        ("specialairhi", game_specialhi, sound_specialhi),
        ("specialhicatch", game_specialhicatch, sound_specialhicatch),
        ("specialhithrow", game_specialhithrow, sound_specialhithrow),
        ("speciallw", game_speciallw, sound_speciallw),
        ("specialairlw", game_speciallw, sound_speciallw),
        ("speciallwend", script_blank, sound_speciallwend),
        ("specialairlwend", script_blank, sound_speciallwend),
        ("speciallwendair", script_blank, script_blank),
        ("specialairlwendair", script_blank, script_blank),
    ];

    for (script_name, game_script, sound_script) in special_scripts {
        agent
            .game_acmd(format!("game_{}", script_name).as_str(), *game_script, LowPriority)
            .sound_acmd(format!("sound_{}", script_name).as_str(), *sound_script, LowPriority)
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }
    agent.install();
}


// status scripts
pub unsafe fn special_status_pre(fighter: &mut L2CFighterCommon, log: i32, power: i32) -> L2CValue {
    let module_accessor = fighter.module_accessor;

    StatusModule::init_settings(
        module_accessor,
        app::SituationKind(*SITUATION_KIND_NONE),
        *FIGHTER_KINETIC_TYPE_UNIQ,
        *GROUND_CORRECT_KIND_KEEP as u32,
        app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE),
        true,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT,
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT,
        0,
    );

    FighterStatusModuleImpl::set_fighter_status_data(
        module_accessor,
        false,
        *FIGHTER_TREADED_KIND_NO_REAC,
        false,
        false,
        false,
        (log | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON) as u64,
        *FIGHTER_STATUS_ATTR_START_TURN as u32,
        power as u32,
        0,
    );
    0.into()
}

pub unsafe extern "C" fn special_status_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    MotionModule::set_rate(module_accessor, 1.0);
    let status_kind = StatusModule::status_kind(module_accessor);
    let mode = SPECIAL_MODE[entry_id];

    // cooldowns
    if mode == SPECIAL_MODE_SUPER {
        pinch::SUPER_COOLDOWNS[entry_id] = pinch::SUPER_COOLDOWN_FRAMES;
    } else if mode == SPECIAL_MODE_EX {
        pinch::EX_COOLDOWNS[entry_id] = pinch::EX_COOLDOWN_FRAMES;
    } else if !SPECIAL_WAS_REFUSED[entry_id] {
        pinch::start_special_cooldown(module_accessor, status_kind);
    }
    SPECIAL_WAS_REFUSED[entry_id] = false;

    // drop the armour
    if mode != SPECIAL_MODE_NORMAL {
        DamageModule::reset_no_reaction_mode_status(module_accessor);
        HitModule::set_whole(module_accessor, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }

    SPECIAL_MODE[entry_id] = SPECIAL_MODE_NORMAL;
    NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_TAP;
    SPECIAL_IS_DECIDING[entry_id] = false;
    0.into()
}


// modes
pub unsafe fn start_special(module_accessor: Boma, status_kind: i32) -> bool {
    let entry_id = entry(module_accessor);

    let has_ex_chord =
        EX_CHORD_STARTED[entry_id] || ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_GUARD);
    EX_CHORD_STARTED[entry_id] = false;

    SPECIAL_MODE[entry_id] = SPECIAL_MODE_NORMAL;
    SPECIAL_ELAPSED_FRAMES[entry_id] = 0;
    SPECIAL_IS_DECIDING[entry_id] = false;
    SPECIAL_BUTTON_RELEASED[entry_id] = false;
    if has_ex_chord {
        upgrade_special(module_accessor, status_kind);
    }

    if SPECIAL_MODE[entry_id] == SPECIAL_MODE_NORMAL && pinch::is_special_cooling(module_accessor, status_kind) {
        return false;
    }
    true
}

pub unsafe fn upgrade_special(module_accessor: Boma, status_kind: i32) -> bool {
    let entry_id = entry(module_accessor);

    let is_super_ready = pinch::is_in_pinch(module_accessor)
        && pinch::SUPER_COOLDOWNS[entry_id] == 0
        && status_kind != *FIGHTER_STATUS_KIND_SPECIAL_HI
        && status_kind != *FIGHTER_STATUS_KIND_SPECIAL_S;

    if !is_super_ready && pinch::EX_COOLDOWNS[entry_id] > 0 {
        trace!("p{} EX {} cooling ({} left): normal", entry_id, status_kind, pinch::EX_COOLDOWNS[entry_id]);
        return false;
    }
    if is_super_ready {
        // super
        SPECIAL_MODE[entry_id] = SPECIAL_MODE_SUPER;
        pinch::freeze_opponents(module_accessor, SUPER_FREEZE_FRAMES);
        play_sound_on_accessor(module_accessor, "se_captain_final_jingle");
        DamageModule::add_damage(module_accessor, pinch::SUPER_COST_PERCENT, 0);
        play_flash(module_accessor, 1.4, SUPER_FLASH_COLOR);
        HitModule::set_whole(module_accessor, app::HitStatus(*HIT_STATUS_XLU), 0);
    } else {
        // ex
        SPECIAL_MODE[entry_id] = SPECIAL_MODE_EX;
        DamageModule::add_damage(module_accessor, SPECIAL_EX_COSTS[pinch::get_special_slot(status_kind)], 0);
        play_flash(module_accessor, 1.3, EX_FLASH_COLOR);
    }

    // armour
    DamageModule::set_no_reaction_mode_status(
        module_accessor,
        app::DamageNoReactionMode { _address: *DAMAGE_NO_REACTION_MODE_ALWAYS as u8 },
        -1.0,
        -1.0,
        -1,
    );
    trace!(
        "p{} special {} mode {} at {:.0}%",
        entry_id,
        status_kind,
        SPECIAL_MODE[entry_id],
        get_damage_percent(module_accessor)
    );
    true
}

unsafe fn play_flash(module_accessor: Boma, size: f32, color: (f32, f32, f32)) {
    let zero_vector = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let effect_handle = EffectModule::req_on_joint(
        module_accessor,
        Hash40::new("sys_flash"),
        Hash40::new("top"),
        &Vector3f { x: 0.0, y: 10.0, z: 0.0 },
        &zero_vector,
        size,
        &zero_vector,
        &zero_vector,
        false,
        0,
        0,
        0,
    );
    EffectModule::set_rgb(module_accessor, effect_handle as u32, color.0, color.1, color.2);
}

pub unsafe fn check_late_ex_chord(module_accessor: Boma, status_kind: i32) -> bool {
    let entry_id = entry(module_accessor);
    if SPECIAL_MODE[entry_id] != SPECIAL_MODE_NORMAL
        || SPECIAL_ELAPSED_FRAMES[entry_id] > EX_CHORD_WINDOW_FRAMES
        || !ControlModule::check_button_trigger(module_accessor, *CONTROL_PAD_BUTTON_GUARD)
    {
        return false;
    }
    upgrade_special(module_accessor, status_kind)
}

pub unsafe fn reset_special_state(entry_id: usize) {
    SPECIAL_MODE[entry_id] = SPECIAL_MODE_NORMAL;
    NEUTRAL_B_PHASE[entry_id] = NEUTRAL_B_PHASE_TAP;
    SPECIAL_WAS_REFUSED[entry_id] = false;
    SPECIAL_IS_DECIDING[entry_id] = false;
}


// refused specials
pub unsafe fn refuse_special(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    SPECIAL_WAS_REFUSED[entry(module_accessor)] = true;

    if !ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL) {
        return finish_special(fighter);
    }

    // idle
    set_special_kinetics(module_accessor, false);
    play_special_motion(module_accessor, "wait", "fall");

    // every action but specials
    for transition_group in [
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ATTACK,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_CATCH,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_ESCAPE,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_GUARD,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_JUMP,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ATTACK,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_CLIFF,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_ESCAPE,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_JUMP_AERIAL,
        *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_LANDING,
    ] {
        WorkModule::enable_transition_term_group(module_accessor, transition_group);
    }

    WorkModule::unable_transition_term_group(module_accessor, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_GROUND_SPECIAL);
    WorkModule::unable_transition_term_group(module_accessor, *FIGHTER_STATUS_TRANSITION_GROUP_CHK_AIR_SPECIAL);

    fighter.sub_shift_status_main(L2CValue::Ptr(refused_special_status_loop as *const () as _))
}

pub unsafe extern "C" fn refused_special_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    if !ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL)
        || StatusModule::is_situation_changed(module_accessor)
    {
        return finish_special(fighter);
    }
    if check_wait_or_fall(fighter) {
        return 1.into();
    }
    0.into()
}


// helpers
pub unsafe fn set_special_kinetics(module_accessor: Boma, motion_driven: bool) {
    if is_grounded(module_accessor) {
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(
            module_accessor,
            if motion_driven { *FIGHTER_KINETIC_TYPE_MOTION } else { *FIGHTER_KINETIC_TYPE_GROUND_STOP },
        );
    } else {
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        KineticModule::change_kinetic(
            module_accessor,
            if motion_driven { *FIGHTER_KINETIC_TYPE_MOTION_AIR } else { *FIGHTER_KINETIC_TYPE_FALL },
        );
    }
}

pub unsafe fn play_special_motion(module_accessor: Boma, ground_motion: &str, air_motion: &str) {
    play_special_motion_at(module_accessor, ground_motion, air_motion, 0.0, 1.0, 0.0);
}

pub unsafe fn play_special_motion_at(
    module_accessor: Boma,
    ground_motion: &str,
    air_motion: &str,
    start_frame: f32,
    rate: f32,
    blend_frames: f32,
) {
    let motion_name = if is_grounded(module_accessor) { ground_motion } else { air_motion };
    MotionModule::change_motion(
        module_accessor,
        Hash40::new(motion_name),
        start_frame,
        rate,
        false,
        blend_frames,
        false,
        false,
    );
}

pub unsafe fn swap_ground_air_motion(module_accessor: Boma, motion_pairs: &[(&str, &str)]) {
    let motion_kind = get_motion_kind(module_accessor);
    for (ground_motion, air_motion) in motion_pairs {
        if is_either_motion(motion_kind, ground_motion, air_motion) {
            let motion_name = if is_grounded(module_accessor) { ground_motion } else { air_motion };
            let rate = MotionModule::rate(module_accessor);
            MotionModule::change_motion_inherit_frame(
                module_accessor,
                Hash40::new(motion_name),
                -1.0,
                1.0,
                0.0,
                false,
                false,
            );
            MotionModule::set_rate(module_accessor, rate);
            return;
        }
    }
}

pub fn is_either_motion(motion_kind: u64, ground_motion: &str, air_motion: &str) -> bool {
    motion_kind == get_hash40(ground_motion) || motion_kind == get_hash40(air_motion)
}

pub unsafe fn just_passed_frame(module_accessor: Boma, frame: f32) -> bool {
    MotionModule::frame(module_accessor) >= frame && MotionModule::prev_frame(module_accessor) < frame
}

pub unsafe fn is_special_still_held(module_accessor: Boma) -> bool {
    let entry_id = entry(module_accessor);

    if !ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL) {
        SPECIAL_BUTTON_RELEASED[entry_id] = true;
    }
    !SPECIAL_BUTTON_RELEASED[entry_id]
}

pub unsafe fn check_wait_or_fall(fighter: &mut L2CFighterCommon) -> bool {
    if is_grounded(fighter.module_accessor) {
        fighter.sub_wait_ground_check_common(false.into()).get_bool()
    } else {
        fighter.sub_air_check_fall_common().get_bool()
    }
}

pub unsafe fn can_cancel_special(fighter: &mut L2CFighterCommon) -> bool {
    CancelModule::is_enable_cancel(fighter.module_accessor) && check_wait_or_fall(fighter)
}

pub unsafe fn finish_special(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let status_kind = if is_grounded(module_accessor) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
    fighter.change_status(status_kind.into(), false.into());
    1.into()
}