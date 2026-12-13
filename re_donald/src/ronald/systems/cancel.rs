use {
    smash::{
        app::lua_bind::*,
        lib::lua_const::*,
        lua2cpp::L2CFighterCommon,
        phx::Hash40,
    },
};
use crate::util::*;

pub const DOWN_TILT_CHEESE_SOUND: &str = crate::hooks::SOUND_CHEESE;

// cancel window
const CANCEL_MIN_OPEN_FRAMES: i32 = 4;
const CANCEL_MAX_OPEN_FRAMES: i32 = 14;
const CANCEL_MIN_JUMP_FRAMES: i32 = 3;

static mut CANCEL_LAST_MOTION_KINDS: [u64; MAX_PLAYERS] = [0; MAX_PLAYERS];
static mut CANCEL_HAS_CONTACT: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
static mut CANCEL_CONTACT_FRAMES: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
static mut CANCEL_PENDING_ACTIONS: [CancelAction; MAX_PLAYERS] = [CancelAction::None; MAX_PLAYERS];
static mut CANCEL_HAS_HIT: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut CANCEL_PROJECTILE_RELEASED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];


// ========================================================================================================

#[derive(Clone, Copy, PartialEq)]
enum CancelAction {
    None,
    Status(i32),
    Air(&'static str),
    Special(i32),
}

#[derive(Clone, Copy, PartialEq)]
enum CancelSource {
    Ground,
    Air,
    Special(i32),
}

unsafe fn get_cancel_source(status_kind: i32) -> Option<CancelSource> {
    let ground_statuses = [
        *FIGHTER_STATUS_KIND_ATTACK,
        *FIGHTER_STATUS_KIND_ATTACK_DASH,
        *FIGHTER_STATUS_KIND_ATTACK_S3,
        *FIGHTER_STATUS_KIND_ATTACK_HI3,
        *FIGHTER_STATUS_KIND_ATTACK_LW3,
        *FIGHTER_STATUS_KIND_ATTACK_S4,
        *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4,
    ];
    if ground_statuses.contains(&status_kind) {
        return Some(CancelSource::Ground);
    }
    if status_kind == *FIGHTER_STATUS_KIND_ATTACK_AIR {
        return Some(CancelSource::Air);
    }
    for special_kind in [
        *FIGHTER_STATUS_KIND_SPECIAL_N,
        *FIGHTER_STATUS_KIND_SPECIAL_S,
        *FIGHTER_STATUS_KIND_SPECIAL_HI,
        *FIGHTER_STATUS_KIND_SPECIAL_LW,
    ] {
        if status_kind == special_kind {
            return Some(CancelSource::Special(special_kind));
        }
    }
    None
}

unsafe fn get_ground_attack_rank(status_kind: i32) -> i32 {
    if status_kind == *FIGHTER_STATUS_KIND_ATTACK {
        1
    } else if [
        *FIGHTER_STATUS_KIND_ATTACK_S4,
        *FIGHTER_STATUS_KIND_ATTACK_S4_START,
        *FIGHTER_STATUS_KIND_ATTACK_HI4,
        *FIGHTER_STATUS_KIND_ATTACK_HI4_START,
        *FIGHTER_STATUS_KIND_ATTACK_LW4,
        *FIGHTER_STATUS_KIND_ATTACK_LW4_START,
    ]
    .contains(&status_kind)
    {
        3
    } else {
        2
    }
}

unsafe fn can_ground_cancel(status_kind: i32, next_status: i32) -> bool {
    let smash_start_pairs = [
        (*FIGHTER_STATUS_KIND_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_S4_START),
        (*FIGHTER_STATUS_KIND_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_HI4_START),
        (*FIGHTER_STATUS_KIND_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK_LW4_START),
    ];
    if smash_start_pairs
        .iter()
        .any(|(smash_status, start_status)| status_kind == *smash_status && next_status == *start_status)
    {
        return false;
    }

    if status_kind == next_status {
        return false;
    }
    get_ground_attack_rank(next_status) >= get_ground_attack_rank(status_kind)
}

unsafe fn is_hitbox_out(module_accessor: Boma) -> bool {
    (0..8).any(|hitbox_id| AttackModule::is_attack(module_accessor, hitbox_id, false))
}


// inputs
pub unsafe fn get_special_kind_from_stick(module_accessor: Boma) -> i32 {
    let stick_x = ControlModule::get_stick_x(module_accessor);
    let stick_y = ControlModule::get_stick_y(module_accessor);
    if stick_y >= 0.5 && stick_y.abs() >= stick_x.abs() {
        *FIGHTER_STATUS_KIND_SPECIAL_HI
    } else if stick_y <= -0.5 && stick_y.abs() >= stick_x.abs() {
        *FIGHTER_STATUS_KIND_SPECIAL_LW
    } else if stick_x.abs() >= 0.5 {
        *FIGHTER_STATUS_KIND_SPECIAL_S
    } else {
        *FIGHTER_STATUS_KIND_SPECIAL_N
    }
}

pub unsafe fn get_special_request(module_accessor: Boma) -> Option<i32> {
    if !ControlModule::check_button_trigger(module_accessor, *CONTROL_PAD_BUTTON_SPECIAL) {
        return None;
    }
    Some(get_special_kind_from_stick(module_accessor))
}

unsafe fn get_ground_request(module_accessor: Boma) -> Option<i32> {
    let command_flags = ControlModule::get_command_flag_cat(module_accessor, 0);
    let command_statuses = [
        (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S4, *FIGHTER_STATUS_KIND_ATTACK_S4_START),
        (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI4, *FIGHTER_STATUS_KIND_ATTACK_HI4_START),
        (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW4, *FIGHTER_STATUS_KIND_ATTACK_LW4_START),
        (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_S3, *FIGHTER_STATUS_KIND_ATTACK_S3),
        (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_HI3, *FIGHTER_STATUS_KIND_ATTACK_HI3),
        (*FIGHTER_PAD_CMD_CAT1_FLAG_ATTACK_LW3, *FIGHTER_STATUS_KIND_ATTACK_LW3),
    ];
    command_statuses
        .iter()
        .find(|(command_flag, _)| command_flags & *command_flag != 0)
        .map(|(_, status_kind)| *status_kind)
}

unsafe fn get_air_request(module_accessor: Boma) -> Option<&'static str> {
    if !ControlModule::check_button_trigger(module_accessor, *CONTROL_PAD_BUTTON_ATTACK) {
        return None;
    }
    let stick_x = ControlModule::get_stick_x(module_accessor) * PostureModule::lr(module_accessor);
    let stick_y = ControlModule::get_stick_y(module_accessor);
    Some(if stick_y >= 0.5 && stick_y.abs() >= stick_x.abs() {
        "attack_air_hi"
    } else if stick_y <= -0.5 && stick_y.abs() >= stick_x.abs() {
        "attack_air_lw"
    } else if stick_x >= 0.4 {
        "attack_air_f"
    } else if stick_x <= -0.4 {
        "attack_air_b"
    } else {
        "attack_air_n"
    })
}


// cancels
unsafe fn try_jump_cancel(fighter: &mut L2CFighterCommon) -> bool {
    let module_accessor = fighter.module_accessor;
    let is_on_ground = is_grounded(module_accessor);
    let jump_terms: [i32; 2] = if is_on_ground {
        [*FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_SQUAT, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_SQUAT_BUTTON]
    } else {
        [
            *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL,
            *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_JUMP_AERIAL_BUTTON,
        ]
    };

    let was_enabled = jump_terms.map(|jump_term| WorkModule::is_enable_transition_term(module_accessor, jump_term));
    for jump_term in jump_terms {
        WorkModule::enable_transition_term(module_accessor, jump_term);
    }
    let did_jump = if is_on_ground {
        fighter.sub_transition_group_check_ground_jump().get_bool()
    } else {
        fighter.sub_transition_group_check_air_jump_aerial().get_bool()
    };
    for (term_index, jump_term) in jump_terms.iter().enumerate() {
        if !was_enabled[term_index] {
            WorkModule::unable_transition_term(module_accessor, *jump_term);
        }
    }
    did_jump
}

unsafe fn start_cancel_action(fighter: &mut L2CFighterCommon, action: CancelAction) {
    let module_accessor = fighter.module_accessor;
    AttackModule::clear_all(module_accessor);
    match action {
        CancelAction::Status(status_kind) => {
            fighter.change_status(status_kind.into(), false.into());
        }

        CancelAction::Air(motion_name) => {
            WorkModule::set_int64(
                module_accessor,
                get_hash40(motion_name),
                *FIGHTER_STATUS_ATTACK_AIR_WORK_INT_MOTION_KIND,
            );
            MotionModule::change_motion(module_accessor, Hash40::new(motion_name), 0.0, 1.0, false, 0.0, false, false);
        }

        CancelAction::Special(status_kind) => {

            if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_S
                && ControlModule::get_stick_x(module_accessor) * PostureModule::lr(module_accessor) < -0.3
            {
                PostureModule::reverse_lr(module_accessor);
                PostureModule::update_rot_y_lr(module_accessor);
            }
            fighter.change_status(status_kind.into(), false.into());
        }
        CancelAction::None => {}
    }
}

pub unsafe fn update_cancel(fighter: &mut L2CFighterCommon) -> bool {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    let status_kind = StatusModule::status_kind(module_accessor);
    let motion_kind = get_motion_kind(module_accessor);

    if CANCEL_LAST_MOTION_KINDS[entry_id] != motion_kind {
        CANCEL_LAST_MOTION_KINDS[entry_id] = motion_kind;
        CANCEL_HAS_CONTACT[entry_id] = false;
        CANCEL_HAS_HIT[entry_id] = false;
        CANCEL_CONTACT_FRAMES[entry_id] = 0;
        CANCEL_PENDING_ACTIONS[entry_id] = CancelAction::None;
        CANCEL_PROJECTILE_RELEASED[entry_id] = false;
    }
    let Some(source) = get_cancel_source(status_kind) else {
        return false;
    };

    if AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD)
        || CANCEL_PROJECTILE_RELEASED[entry_id]
    {
        CANCEL_HAS_CONTACT[entry_id] = true;
    }

    if AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT) {
        if !CANCEL_HAS_HIT[entry_id] && status_kind == *FIGHTER_STATUS_KIND_ATTACK_LW3 {
            play_sound_on_accessor(module_accessor, DOWN_TILT_CHEESE_SOUND);
        }
        CANCEL_HAS_HIT[entry_id] = true;
    }
    if !CANCEL_HAS_CONTACT[entry_id] {
        return false;
    }

    let is_stopped = StopModule::is_stop(module_accessor) || StatusModule::is_changing(module_accessor);
    if !is_stopped {
        CANCEL_CONTACT_FRAMES[entry_id] += 1;
    }

    if CANCEL_PENDING_ACTIONS[entry_id] == CancelAction::None {
        let mut next_action = CancelAction::None;

        if let Some(special_kind) = get_special_request(module_accessor) {
            let is_same_special = matches!(source, CancelSource::Special(current_kind) if current_kind == special_kind);
            let is_cooling = crate::ronald::systems::pinch::is_special_cooling(module_accessor, special_kind)
                && !ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_GUARD);
            if !is_same_special && !is_cooling {
                next_action = CancelAction::Special(special_kind);
            }
        }

        if next_action == CancelAction::None {
            match source {
                CancelSource::Ground => {
                    if let Some(next_status) = get_ground_request(module_accessor) {
                        if can_ground_cancel(status_kind, next_status) {
                            next_action = CancelAction::Status(next_status);
                        }
                    }
                }
                CancelSource::Air => {
                    if let Some(motion_name) = get_air_request(module_accessor) {
                        if get_hash40(motion_name) != motion_kind {
                            next_action = CancelAction::Air(motion_name);
                        }
                    }
                }
                CancelSource::Special(_) => {}
            }
        }
        CANCEL_PENDING_ACTIONS[entry_id] = next_action;
    }
    if is_stopped {
        return false;
    }

    // jump cancel on a hit
    let next_action = CANCEL_PENDING_ACTIONS[entry_id];
    if next_action == CancelAction::None
        && CANCEL_HAS_HIT[entry_id]
        && CANCEL_CONTACT_FRAMES[entry_id] >= CANCEL_MIN_JUMP_FRAMES
        && try_jump_cancel(fighter)
    {
        return true;
    }
    if next_action == CancelAction::None {
        return false;
    }

    // window
    let is_open = CANCEL_CONTACT_FRAMES[entry_id] >= CANCEL_MIN_OPEN_FRAMES
        && (!is_hitbox_out(module_accessor) || CANCEL_CONTACT_FRAMES[entry_id] >= CANCEL_MAX_OPEN_FRAMES);
    if !is_open {
        return false;
    }

    let is_on_ground = is_grounded(module_accessor);
    let is_wrong_situation = (matches!(next_action, CancelAction::Air(_)) && is_on_ground)
        || (matches!(next_action, CancelAction::Status(_)) && !is_on_ground);
    CANCEL_PENDING_ACTIONS[entry_id] = CancelAction::None;
    if is_wrong_situation {
        return false;
    }

    trace!(
        "p{} cancel {:#x} -> {}",
        entry_id,
        motion_kind,
        match next_action {
            CancelAction::Status(next_status) | CancelAction::Special(next_status) => format!("status {}", next_status),
            CancelAction::Air(motion_name) => motion_name.to_string(),
            CancelAction::None => String::new(),
        }
    );
    start_cancel_action(fighter, next_action);
    true
}

pub unsafe fn mark_projectile_released(module_accessor: Boma) {
    CANCEL_PROJECTILE_RELEASED[entry(module_accessor)] = true;
}