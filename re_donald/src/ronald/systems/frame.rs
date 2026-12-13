use {
    smash::{
        app::lua_bind::*,
        lib::lua_const::*,
        lua2cpp::L2CFighterCommon,
    },
    smashline::*,
};
use crate::util::*;


// motion speed
const MOTION_RATES: &[(&str, f32)] = &[
    ("attack_s3_s", 1.5),
    ("attack_s3_hi", 1.5),
    ("attack_s3_lw", 1.5),
    ("attack_lw3", 1.25),
    ("attack_dash", 1.15),
    ("special_lw", 1.2),
    ("special_air_lw", 1.2),
    ("escape_b", 1.4),
];

// smash charge
pub const SMASH_HOLD_FRAMES: i32 = 4;
const SMASH_POSE_FRAME_S4: f32 = 10.0;
const SMASH_POSE_FRAME_HI4: f32 = 10.0;
const SMASH_POSE_FRAME_LW4: f32 = 5.0;

static mut LAST_STATUS_AND_MOTION: [(i32, u64); MAX_PLAYERS] = [(-1, 0); MAX_PLAYERS];
static mut LAST_VALID_LR: [f32; MAX_PLAYERS] = [1.0; MAX_PLAYERS];
static mut SMASH_HOLD_COUNTS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
static mut SMASH_HOLD_DONE: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
static mut FLIP_LOG_STATES: [i32; MAX_PLAYERS] = [-9; MAX_PLAYERS];

// ex
pub const EX_CHORD_WINDOW_FRAMES: i32 = 4;
const SPECIAL_PRESS_FRAMES_CAP: i32 = 99;
pub static mut FRAMES_SINCE_SPECIAL_PRESS: [i32; MAX_PLAYERS] = [SPECIAL_PRESS_FRAMES_CAP; MAX_PLAYERS];
pub static mut EX_CHORD_STARTED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];


// =========================================================================================================

pub fn install() {
    Agent::new("captain").set_costume(costumes()).on_line(Main, update_ronald_frame).install();
}


// every frame
unsafe extern "C" fn update_ronald_frame(fighter: &mut L2CFighterCommon) {
    let module_accessor = fighter.module_accessor;
    if !is_ronald(module_accessor) {
        return;
    }

    // props as meshes
    crate::props::set_held_prop_visibility(module_accessor);
    crate::props::set_victory_prop_visibility(module_accessor);

    // rapid jab removal
    let status_kind = StatusModule::status_kind(module_accessor);
    if status_kind == *FIGHTER_STATUS_KIND_ATTACK {
        WorkModule::off_flag(module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_100);
    }
    let entry_id = entry(module_accessor);
    let motion_kind = get_motion_kind(module_accessor);

    // entry and respawn behaviors
    if status_kind == *FIGHTER_STATUS_KIND_ENTRY || status_kind == *FIGHTER_STATUS_KIND_REBIRTH {
        crate::ronald::specials::reset_special_state(entry_id);
        crate::ronald::systems::pinch::reset_pinch_state(entry_id);
        crate::ronald::taunts::book_counter::reset_book_counter(entry_id);
        crate::ronald::final_smash::reset_final_smash_state(entry_id);
        crate::ronald::taunts::up_taunt::reset_up_taunt(entry_id);
        EX_CHORD_STARTED[entry_id] = false;
        crate::props::reset_girl_state(entry_id);
    }

    crate::props::update_girl_cooldown(module_accessor);

    // blue falcon removla
    if status_kind == *FIGHTER_STATUS_KIND_ENTRY
        && ArticleModule::is_exist(module_accessor, *FIGHTER_CAPTAIN_GENERATE_ARTICLE_BLUEFALCON)
    {
        ArticleModule::remove_exist(
            module_accessor,
            *FIGHTER_CAPTAIN_GENERATE_ARTICLE_BLUEFALCON,
            smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL),
        );
    }

    if LAST_STATUS_AND_MOTION[entry_id] != (status_kind, motion_kind) {
        if LAST_STATUS_AND_MOTION[entry_id].0 != status_kind {
            SMASH_HOLD_COUNTS[entry_id] = 0;
            SMASH_HOLD_DONE[entry_id] = false;
        }
        LAST_STATUS_AND_MOTION[entry_id] = (status_kind, motion_kind);
        trace!(
            "p{} status {} motion {:#x} sit {} pct {:.0}",
            entry_id,
            status_kind,
            motion_kind,
            StatusModule::situation_kind(module_accessor),
            get_damage_percent(module_accessor)
        );
    }

    if status_kind == *FIGHTER_STATUS_KIND_ATTACK_100 {
        StatusModule::change_status_request_from_script(module_accessor, *FIGHTER_STATUS_KIND_WAIT, false);
        return;
    }

    // results screen
    if is_results_screen(module_accessor, status_kind) {
        if MotionModule::is_flip(module_accessor) {
            MotionModule::set_flip(module_accessor, false, true, false);
        }
        if FLIP_LOG_STATES[entry_id] != -1 {
            FLIP_LOG_STATES[entry_id] = -1;
            trace!(
                "p{} results screen: status {} lr {}, not mirrored",
                entry_id,
                status_kind,
                PostureModule::lr(module_accessor)
            );
        }
        return;
    }

    let lr = PostureModule::lr(module_accessor);
    if lr.abs() < 0.5 {
        trace!(
            "p{} facing was {} in status {}, set back to {}",
            entry_id,
            lr,
            status_kind,
            LAST_VALID_LR[entry_id]
        );
        PostureModule::set_lr(module_accessor, LAST_VALID_LR[entry_id]);
        PostureModule::update_rot_y_lr(module_accessor);
    } else {
        LAST_VALID_LR[entry_id] = if lr < 0.0 { -1.0 } else { 1.0 };
    }

    crate::ronald::final_smash::guard_final_smash_ready(module_accessor);
    sync_motion_flip(module_accessor, entry_id, status_kind);

    // systems
    crate::props::update_floating_fighters();
    crate::ronald::normals::update_fry_trail(fighter);
    crate::ronald::systems::pinch::update_pinch(module_accessor);
    crate::ronald::systems::pinch::update_ex_blink(fighter);
    crate::ronald::taunts::up_taunt::update_up_taunt(fighter);
    if crate::ronald::taunts::book_counter::update_book_counter(fighter) {
        return;
    }

    FRAMES_SINCE_SPECIAL_PRESS[entry_id] =
        if ControlModule::check_button_trigger(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL) {
            0
        } else {
            (FRAMES_SINCE_SPECIAL_PRESS[entry_id] + 1).min(SPECIAL_PRESS_FRAMES_CAP)
        };
    if try_ex_chord(fighter, status_kind) {
        return;
    }

    if crate::ronald::systems::cancel::update_cancel(fighter) {
        return;
    }

    update_smash_hold(module_accessor, entry_id, status_kind);

    // speedups
    let rate = MotionModule::rate(module_accessor);
    for (motion_name, target_rate) in MOTION_RATES {
        if motion_kind == get_hash40(motion_name) && rate != 0.0 && (rate - target_rate).abs() > 1e-3 {
            MotionModule::set_rate(module_accessor, *target_rate);
        }
    }
}


// ex
unsafe fn try_ex_chord(fighter: &mut L2CFighterCommon, status_kind: i32) -> bool {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    let is_from_guard = [*FIGHTER_STATUS_KIND_GUARD_ON, *FIGHTER_STATUS_KIND_GUARD].contains(&status_kind);
    let is_from_dodge =
        status_kind == *FIGHTER_STATUS_KIND_ESCAPE_AIR && MotionModule::frame(module_accessor) < 5.0;
    if !(is_from_guard || is_from_dodge) || FRAMES_SINCE_SPECIAL_PRESS[entry_id] > EX_CHORD_WINDOW_FRAMES {
        return false;
    }
    if !ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL) {
        return false;
    }

    let special_kind = crate::ronald::systems::cancel::get_special_kind_from_stick(module_accessor);
    if special_kind == *FIGHTER_STATUS_KIND_SPECIAL_S
        && ControlModule::get_stick_x(module_accessor) * PostureModule::lr(module_accessor) < 0.0
    {
        PostureModule::reverse_lr(module_accessor);
        PostureModule::update_rot_y_lr(module_accessor);
    }
    FRAMES_SINCE_SPECIAL_PRESS[entry_id] = SPECIAL_PRESS_FRAMES_CAP;
    EX_CHORD_STARTED[entry_id] = true;
    trace!("p{} EX chord from status {} -> {}", entry_id, status_kind, special_kind);
    fighter.change_status(special_kind.into(), false.into());
    true
}


// smash charge
unsafe fn update_smash_hold(module_accessor: Boma, entry_id: usize, status_kind: i32) {
    let pose_frame = if status_kind == *FIGHTER_STATUS_KIND_ATTACK_S4_START {
        SMASH_POSE_FRAME_S4
    } else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_HI4_START {
        SMASH_POSE_FRAME_HI4
    } else if status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW4_START {
        SMASH_POSE_FRAME_LW4
    } else {
        return;
    };

    if MotionModule::is_end(module_accessor) {
        StatusModule::change_status_request_from_script(module_accessor, *FIGHTER_STATUS_KIND_WAIT, false);
        return;
    }
    if SMASH_HOLD_DONE[entry_id] || MotionModule::frame(module_accessor) < pose_frame {
        return;
    }

    let is_held = ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_ATTACK)
        || ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_CSTICK_ON);
    if is_held {
        SMASH_HOLD_COUNTS[entry_id] += 1;
    }
    if !is_held || SMASH_HOLD_COUNTS[entry_id] >= SMASH_HOLD_FRAMES {
        SMASH_HOLD_DONE[entry_id] = true;
        MotionModule::set_rate(module_accessor, 1.0);
        WorkModule::on_flag(module_accessor, *FIGHTER_STATUS_ATTACK_FLAG_START_SMASH_HOLD);
        return;
    }
    MotionModule::set_rate(module_accessor, 0.0);
}


// facing
unsafe fn is_results_screen(module_accessor: Boma, status_kind: i32) -> bool {
    if status_kind == *FIGHTER_STATUS_KIND_WIN || status_kind == *FIGHTER_STATUS_KIND_LOSE {
        return true;
    }
    let motion_kind = MotionModule::motion_kind(module_accessor);
    ["win_1", "win_1_wait", "win_2", "win_2_wait", "win_3", "win_3_wait", "lose"]
        .iter()
        .any(|motion_name| motion_kind == get_hash40(motion_name))
}

unsafe fn is_engine_mirrored(status_kind: i32) -> bool {
    [
        *FIGHTER_STATUS_KIND_DAMAGE,
        *FIGHTER_STATUS_KIND_DAMAGE_AIR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_METEOR,
        *FIGHTER_STATUS_KIND_DAMAGE_FALL,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
        *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_D,
    ]
    .contains(&status_kind)
}

unsafe fn sync_motion_flip(module_accessor: Boma, entry_id: usize, status_kind: i32) {
    if is_engine_mirrored(status_kind) {
        return;
    }
    let is_facing_left = PostureModule::lr(module_accessor) < 0.0;
    let was_flipped = MotionModule::is_flip(module_accessor);
    if was_flipped != is_facing_left {
        MotionModule::set_flip(module_accessor, is_facing_left, true, false);
    }
    let flip_state =
        (is_facing_left as i32) * 4 + (was_flipped as i32) * 2 + MotionModule::is_flip(module_accessor) as i32;
    if FLIP_LOG_STATES[entry_id] != flip_state {
        FLIP_LOG_STATES[entry_id] = flip_state;
        trace!(
            "p{} flip lr={} is_flip before={} after={} motion={:#x}",
            entry_id,
            PostureModule::lr(module_accessor),
            was_flipped,
            MotionModule::is_flip(module_accessor),
            MotionModule::motion_kind(module_accessor)
        );
    }
}