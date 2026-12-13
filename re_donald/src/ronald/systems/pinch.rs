use {
    smash::{
        app::{self, lua_bind::*},
        lib::lua_const::*,
        lua2cpp::{L2CAgentBase, L2CFighterCommon},
    },
};
use crate::util::*;
use crate::ronald::specials::{SPECIAL_MODE, SPECIAL_MODE_EX, SPECIAL_MODE_SUPER};


// pinch
pub const PINCH_MIN_PERCENT: f32 = 200.0;
pub const PINCH_MAX_EXTRA_JUMPS: i32 = 5;

// cooldowns
pub const SPECIAL_SLOT_N: usize = 0;
pub const SPECIAL_SLOT_S: usize = 1;
pub const SPECIAL_SLOT_HI: usize = 2;
pub const SPECIAL_SLOT_LW: usize = 3;
pub const SPECIAL_SLOT_COUNT: usize = 4;
pub const SPECIAL_COOLDOWN_FRAMES: [i32; SPECIAL_SLOT_COUNT] = [15, 90, 120, 60];
pub const EX_COOLDOWN_FRAMES: i32 = 120;
pub const SUPER_COOLDOWN_FRAMES: i32 = 210;
pub const SUPER_COST_PERCENT: f32 = 50.0;

// ex blink eff
const EX_BLINK_PERIOD_FRAMES: i32 = 6;
const EX_BLINK_ON_FRAMES: i32 = 3;

pub static mut SPECIAL_COOLDOWNS: [[i32; SPECIAL_SLOT_COUNT]; MAX_PLAYERS] = [[0; SPECIAL_SLOT_COUNT]; MAX_PLAYERS];
pub static mut SUPER_COOLDOWNS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub static mut EX_COOLDOWNS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
static mut PINCH_EXTRA_JUMPS_USED: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
static mut WAS_IN_PINCH: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
static mut EX_BLINK_TIMERS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
static mut EX_BLINK_IS_LIT: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];


// ========================================================================================================

// scaling
pub unsafe fn is_in_pinch(module_accessor: Boma) -> bool {
    get_damage_percent(module_accessor) >= PINCH_MIN_PERCENT
}

pub unsafe fn mul(module_accessor: Boma) -> f32 {
    let damage_percent = get_damage_percent(module_accessor);
    if damage_percent >= PINCH_MIN_PERCENT {
        (2.0 + (damage_percent - PINCH_MIN_PERCENT) / 100.0).min(4.0)
    } else if damage_percent > 100.0 {
        1.0 + (damage_percent - 100.0) / 200.0
    } else {
        1.0
    }
}


// cooldowns
pub fn get_special_slot(special_kind: i32) -> usize {
    if special_kind == *FIGHTER_STATUS_KIND_SPECIAL_S {
        SPECIAL_SLOT_S
    } else if special_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        SPECIAL_SLOT_HI
    } else if special_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW {
        SPECIAL_SLOT_LW
    } else {
        SPECIAL_SLOT_N
    }
}

pub unsafe fn is_special_cooling(module_accessor: Boma, special_kind: i32) -> bool {
    !is_in_pinch(module_accessor) && SPECIAL_COOLDOWNS[entry(module_accessor)][get_special_slot(special_kind)] > 0
}

pub unsafe fn start_special_cooldown(module_accessor: Boma, special_kind: i32) {
    let slot = get_special_slot(special_kind);
    let cooldown = &mut SPECIAL_COOLDOWNS[entry(module_accessor)][slot];
    *cooldown = if is_in_pinch(module_accessor) { 0 } else { (*cooldown).max(SPECIAL_COOLDOWN_FRAMES[slot]) };
}


// every frame
pub unsafe fn reset_pinch_state(entry_id: usize) {
    SPECIAL_COOLDOWNS[entry_id] = [0; SPECIAL_SLOT_COUNT];
    SUPER_COOLDOWNS[entry_id] = 0;
    EX_COOLDOWNS[entry_id] = 0;
    PINCH_EXTRA_JUMPS_USED[entry_id] = 0;
    WAS_IN_PINCH[entry_id] = false;
}

pub unsafe fn update_pinch(module_accessor: Boma) {
    let entry_id = entry(module_accessor);

    // tick to the special cooldowns
    for cooldown in SPECIAL_COOLDOWNS[entry_id].iter_mut() {
        if *cooldown > 0 {
            *cooldown -= 1;
        }
    }

    // upb cooldown
    if SPECIAL_COOLDOWNS[entry_id][SPECIAL_SLOT_HI] > 0
        && StatusModule::situation_kind(module_accessor) == *SITUATION_KIND_GROUND
        && StatusModule::status_kind(module_accessor) != *FIGHTER_STATUS_KIND_SPECIAL_HI
    {
        SPECIAL_COOLDOWNS[entry_id][SPECIAL_SLOT_HI] = 0;
    }

    if SUPER_COOLDOWNS[entry_id] > 0 {
        SUPER_COOLDOWNS[entry_id] -= 1;
    }
    if EX_COOLDOWNS[entry_id] > 0 {
        EX_COOLDOWNS[entry_id] -= 1;
    }

    // specials block
    let special_commands = [
        *FIGHTER_PAD_CMD_CAT1_SPECIAL_N,
        *FIGHTER_PAD_CMD_CAT1_SPECIAL_S,
        *FIGHTER_PAD_CMD_CAT1_SPECIAL_HI,
        *FIGHTER_PAD_CMD_CAT1_SPECIAL_LW,
    ];
    let is_pinch = is_in_pinch(module_accessor);
    if !is_pinch {
        for (cooldown, command) in SPECIAL_COOLDOWNS[entry_id].iter().zip(special_commands) {
            if *cooldown > 0 {
                ControlModule::clear_command_one(module_accessor, *FIGHTER_PAD_COMMAND_CATEGORY1, command);
            }
        }
    }

    AttackModule::set_power_mul(module_accessor, mul(module_accessor));

    // pinch behaviors
    if is_grounded(module_accessor) {
        PINCH_EXTRA_JUMPS_USED[entry_id] = 0;
    } else if is_pinch {
        let max_jumps = WorkModule::get_param_int(module_accessor, get_hash40("jump_count_max"), 0).max(2);
        let used_jumps = WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
        if used_jumps >= max_jumps && PINCH_EXTRA_JUMPS_USED[entry_id] < PINCH_MAX_EXTRA_JUMPS {
            WorkModule::set_int(module_accessor, max_jumps - 1, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
            PINCH_EXTRA_JUMPS_USED[entry_id] += 1;
        }
    }

    if is_pinch != WAS_IN_PINCH[entry_id] {
        WAS_IN_PINCH[entry_id] = is_pinch;
        if is_pinch {
            spawn_effect(module_accessor, "sys_flash", [0.0, 10.0, 0.0], 1.6);
            play_sound_on_accessor(module_accessor, "vc_captain_appeal01");
            trace!("p{} pinch on at {:.0}%", entry_id, get_damage_percent(module_accessor));
        }
    }
}

pub unsafe fn update_ex_blink(fighter: &mut L2CFighterCommon) {
    let entry_id = entry(fighter.module_accessor);
    let agent: &mut L2CAgentBase = fighter;
    let mode = SPECIAL_MODE[entry_id];
    if mode == SPECIAL_MODE_EX || mode == SPECIAL_MODE_SUPER {
        let is_lit = EX_BLINK_TIMERS[entry_id] % EX_BLINK_PERIOD_FRAMES < EX_BLINK_ON_FRAMES;
        EX_BLINK_TIMERS[entry_id] += 1;
        if is_lit {
            // titilar azul en las super y amarillo en los ex
            if mode == SPECIAL_MODE_SUPER {
                smash_script::macros::FLASH(agent, 0.15, 0.45, 1.0, 0.65);
            } else {
                smash_script::macros::FLASH(agent, 1.0, 0.85, 0.1, 0.65);
            }
        } else if EX_BLINK_IS_LIT[entry_id] {
            smash_script::macros::COL_NORMAL(agent);
        }
        EX_BLINK_IS_LIT[entry_id] = is_lit;
    } else {
        if EX_BLINK_IS_LIT[entry_id] {
            smash_script::macros::COL_NORMAL(agent);
        }
        EX_BLINK_IS_LIT[entry_id] = false;
        EX_BLINK_TIMERS[entry_id] = 0;
    }
}


// opponents
pub unsafe fn for_each_opponent(module_accessor: Boma, mut visit: impl FnMut(Boma, f32)) {
    let own_id = (*module_accessor).battle_object_id;
    let own_x = PostureModule::pos_x(module_accessor);
    let own_y = PostureModule::pos_y(module_accessor);
    for entry_id in 0..MAX_PLAYERS as i32 {
        let battle_object_id = app::Fighter::get_id_from_entry_id(entry_id);
        if battle_object_id == *BATTLE_OBJECT_ID_INVALID as u32
            || battle_object_id == own_id
            || !app::sv_battle_object::is_active(battle_object_id)
        {
            continue;
        }
        let opponent = app::sv_battle_object::module_accessor(battle_object_id);
        if opponent.is_null() || app::utility::get_category(&mut *opponent) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
            continue;
        }

        // skip teammates
        if TeamModule::hit_team_no(opponent) == TeamModule::hit_team_no(module_accessor) {
            continue;
        }

        let status_kind = StatusModule::status_kind(opponent);
        if [*FIGHTER_STATUS_KIND_DEAD, *FIGHTER_STATUS_KIND_REBIRTH, *FIGHTER_STATUS_KIND_ENTRY]
            .contains(&status_kind)
        {
            continue;
        }
        let delta_x = PostureModule::pos_x(opponent) - own_x;
        let delta_y = PostureModule::pos_y(opponent) - own_y;
        visit(opponent, (delta_x * delta_x + delta_y * delta_y).sqrt());
    }
}

pub unsafe fn freeze_opponents(module_accessor: Boma, frames: i32) {
    for_each_opponent(module_accessor, |opponent, _| {
        SlowModule::set(opponent, 0, 8, frames, false, 0x50000000);
    });
}

pub unsafe fn find_nearest_opponent(module_accessor: Boma) -> Option<Boma> {
    let mut nearest: Option<(Boma, f32)> = None;
    for_each_opponent(module_accessor, |opponent, distance| {
        if nearest.map_or(true, |(_, nearest_distance)| distance < nearest_distance) {
            nearest = Some((opponent, distance));
        }
    });
    nearest.map(|(opponent, _)| opponent)
}