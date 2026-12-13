use {
    smash::{
        app::{self, lua_bind::*},
        lib::lua_const::*,
        lua2cpp::{L2CAgentBase, L2CFighterCommon},
    },
    smash_script::*,
};
use crate::util::*;


// dance loop
const UP_TAUNT_MOTIONS: [&str; 2] = ["appeal_hi_l", "appeal_hi_r"];
const UP_TAUNT_LOOP_START_FRAME: f32 = 12.0;
const UP_TAUNT_LOOP_END_FRAME: f32 = 148.0;
const UP_TAUNT_LOOP_FRAMES: f32 = UP_TAUNT_LOOP_END_FRAME - UP_TAUNT_LOOP_START_FRAME;
const UP_TAUNT_POSE_CLIP_FRAMES: [f32; 7] = [12.0, 44.0, 62.0, 80.0, 112.0, 130.0, 148.0];

const UP_TAUNT_FULL_FRAMES: i32 = 300;
const UP_TAUNT_MAX_RATE: f32 = 2.0;
const UP_TAUNT_GLOW_FRAMES: i32 = 90;
const UP_TAUNT_GLOW_START_FRAME: i32 = UP_TAUNT_FULL_FRAMES - UP_TAUNT_GLOW_FRAMES;
const UP_TAUNT_GLOW_INTERVAL_FRAMES: i32 = 15;
const UP_TAUNT_BLINK_PERIOD_FRAMES: i32 = 8;
const UP_TAUNT_BLINK_ON_FRAMES: i32 = 4;

static mut UP_TAUNT_TIMERS: [i32; MAX_PLAYERS] = [-1; MAX_PLAYERS];
static mut UP_TAUNT_STOPPED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
static mut UP_TAUNT_GLOWING: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
static mut UP_TAUNT_LAST_CLIP_FRAMES: [f32; MAX_PLAYERS] = [-1.0; MAX_PLAYERS];
static mut UP_TAUNT_POSE_COUNTS: [usize; MAX_PLAYERS] = [0; MAX_PLAYERS];


// ==========================================================================================================

// up taunt behavior
unsafe fn is_in_up_taunt(module_accessor: Boma) -> bool {
    let motion_kind = MotionModule::motion_kind(module_accessor);
    UP_TAUNT_MOTIONS.iter().any(|name| motion_kind == get_hash40(name))
}

pub unsafe fn update_up_taunt(fighter: &mut L2CFighterCommon) {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    if !is_in_up_taunt(module_accessor) {
        if UP_TAUNT_GLOWING[entry_id] {
            let agent: &mut L2CAgentBase = fighter;
            macros::COL_NORMAL(agent);
            UP_TAUNT_GLOWING[entry_id] = false;
        }
        UP_TAUNT_TIMERS[entry_id] = -1;
        UP_TAUNT_STOPPED[entry_id] = false;
        return;
    }

    if UP_TAUNT_TIMERS[entry_id] < 0 {
        UP_TAUNT_TIMERS[entry_id] = 0;
        trace!("p{} up taunt: dance", entry_id);
        UP_TAUNT_LAST_CLIP_FRAMES[entry_id] = MotionModule::frame(module_accessor);
        UP_TAUNT_POSE_COUNTS[entry_id] = 0;
    }
    if StopModule::is_stop(module_accessor) {
        return;
    }
    UP_TAUNT_TIMERS[entry_id] += 1;
    let timer = UP_TAUNT_TIMERS[entry_id];

    // uncompleted
    let is_held = ControlModule::check_button_on(module_accessor, *CONTROL_PAD_BUTTON_APPEAL_HI);
    if !UP_TAUNT_STOPPED[entry_id] && !is_held {
        UP_TAUNT_STOPPED[entry_id] = true;
        trace!("p{} up taunt: let go at {} frames, no gift", entry_id, timer);
    }

    if !UP_TAUNT_STOPPED[entry_id] && timer >= UP_TAUNT_FULL_FRAMES {
        UP_TAUNT_STOPPED[entry_id] = true;
        give_up_taunt_gift(module_accessor, entry_id);
    }

    // pose sfx
    let motion_frame = MotionModule::frame(module_accessor);
    for &pose_frame in UP_TAUNT_POSE_CLIP_FRAMES.iter() {
        if UP_TAUNT_LAST_CLIP_FRAMES[entry_id] < pose_frame && motion_frame >= pose_frame {
            play_sound_on_accessor(module_accessor, crate::hooks::SOUND_UP_POSES[UP_TAUNT_POSE_COUNTS[entry_id] % 2]);
            UP_TAUNT_POSE_COUNTS[entry_id] += 1;
            break;
        }
    }
    UP_TAUNT_LAST_CLIP_FRAMES[entry_id] = motion_frame;

    // mercy gift behavior
    if !UP_TAUNT_STOPPED[entry_id] {
        let rate = 1.0 + (UP_TAUNT_MAX_RATE - 1.0) * (timer as f32 / UP_TAUNT_FULL_FRAMES as f32).min(1.0);
        if (MotionModule::rate(module_accessor) - rate).abs() > 1e-3 {
            MotionModule::set_rate(module_accessor, rate);
        }
        if motion_frame >= UP_TAUNT_LOOP_END_FRAME {
            MotionModule::set_frame(module_accessor, motion_frame - UP_TAUNT_LOOP_FRAMES, true);
            UP_TAUNT_LAST_CLIP_FRAMES[entry_id] = motion_frame - UP_TAUNT_LOOP_FRAMES;
        }
    } else if motion_frame >= UP_TAUNT_LOOP_END_FRAME && MotionModule::rate(module_accessor) != 1.0 {
        MotionModule::set_rate(module_accessor, 1.0);
    }

    let is_glowing = !UP_TAUNT_STOPPED[entry_id] && timer >= UP_TAUNT_GLOW_START_FRAME;
    let agent: &mut L2CAgentBase = fighter;
    if is_glowing {
        if (timer - UP_TAUNT_GLOW_START_FRAME) % UP_TAUNT_GLOW_INTERVAL_FRAMES == 0 {
            spawn_effect(module_accessor, "sys_recovery", [0.0, 0.0, 0.0], 1.0);
        }
        if timer % UP_TAUNT_BLINK_PERIOD_FRAMES < UP_TAUNT_BLINK_ON_FRAMES {
            macros::FLASH(agent, 0.45, 1.0, 0.45, 0.55);
        } else {
            macros::COL_NORMAL(agent);
        }
        UP_TAUNT_GLOWING[entry_id] = true;
    } else if UP_TAUNT_GLOWING[entry_id] {
        macros::COL_NORMAL(agent);
        UP_TAUNT_GLOWING[entry_id] = false;
    }
}

pub unsafe fn reset_up_taunt(entry_id: usize) {
    UP_TAUNT_TIMERS[entry_id] = -1;
    UP_TAUNT_STOPPED[entry_id] = false;
    UP_TAUNT_GLOWING[entry_id] = false;
}


unsafe fn give_up_taunt_gift(module_accessor: Boma, entry_id: usize) {
    let Some(opponent) = crate::ronald::systems::pinch::find_nearest_opponent(module_accessor) else {
        trace!("p{} up taunt: full, nobody to give it to", entry_id);
        return;
    };
    let opponent_entry_id = entry(opponent);
    spawn_effect(opponent, "sys_level_up", [0.0, 0.0, 0.0], 1.0);
    spawn_effect(opponent, "sys_recovery", [0.0, 0.0, 0.0], 1.2);
    if !give_stock(opponent_entry_id) {
        let damage = get_damage_percent(opponent);
        DamageModule::add_damage(opponent, -damage, 0);
        trace!(
            "p{} up taunt: full, no stock to give: p{} healed {:.0}% -> 0",
            entry_id,
            opponent_entry_id,
            damage
        );
    }
}

unsafe fn give_stock(entry_id: usize) -> bool {
    let Some(fighter_manager) = crate::ronald::final_smash::get_fighter_manager() else {
        trace("up taunt: FighterManager not found");
        return false;
    };

    let fighter_information =
        FighterManager::get_fighter_information(fighter_manager, app::FighterEntryID(entry_id as i32));
    if fighter_information.is_null() {
        return false;
    }
    let before = FighterInformation::stock_count(fighter_information);
    if before == 0 || before >= 99 {
        trace!("up taunt: p{} stock count {} (not a stock match)", entry_id, before);
        return false;
    }

    let Some((field_address, field_size)) = find_stock_field(fighter_information) else {
        return false;
    };
    let field_value = match field_size {
        1 => *(field_address as *const u8) as u64,
        2 => *(field_address as *const u16) as u64,
        4 => *(field_address as *const u32) as u64,
        _ => *(field_address as *const u64),
    };
    if field_value != before {
        trace!("up taunt: stock field reads {} but the getter says {}", field_value, before);
        return false;
    }
    match field_size {
        1 => *(field_address as *mut u8) += 1,
        2 => *(field_address as *mut u16) += 1,
        4 => *(field_address as *mut u32) += 1,
        _ => *(field_address as *mut u64) += 1,
    }
    let after = FighterInformation::stock_count(fighter_information);
    trace!("up taunt: p{} stock {} -> {}", entry_id, before, after);
    after == before + 1
}

unsafe fn find_stock_field(fighter_information: *mut app::FighterInformation) -> Option<(usize, usize)> {
    let mut instruction_address: usize = 0;
    let symbol_name = b"_ZN3app8lua_bind36FighterInformation__stock_count_implEPNS_18FighterInformationE\0";
    if skyline::nn::ro::LookupSymbol(&mut instruction_address, symbol_name.as_ptr()) != 0 || instruction_address == 0 {
        trace("up taunt: stock getter not found");
        return None;
    }

    let mut registers: [Option<usize>; 32] = [None; 32];
    registers[0] = Some(fighter_information as usize);
    let mut last_load: Option<(usize, usize)> = None;
    for _ in 0..24 {
        let instruction = *(instruction_address as *const u32);

        if instruction == 0xD65F03C0 {
            return last_load;
        }

        if instruction & 0xFC00_0000 == 0x1400_0000 {
            let branch_offset = (((instruction & 0x03FF_FFFF) << 6) as i32) >> 6;
            instruction_address = (instruction_address as isize + branch_offset as isize * 4) as usize;
            continue;
        }

        let load_size = match instruction & 0xFFC0_0000 {
            0xF940_0000 => 8,
            0xB940_0000 => 4,
            0x7940_0000 => 2,
            0x3940_0000 => 1,
            0xB980_0000 => 4,
            _ => 0,
        };
        if load_size > 0 {
            let target_register = (instruction & 31) as usize;
            let base_register = ((instruction >> 5) & 31) as usize;
            let offset = (((instruction >> 10) & 0xFFF) as usize) * load_size;
            let Some(base_address) = registers[base_register] else {
                trace!("up taunt: stock getter loads from an unknown register at {:#x}", instruction);
                return None;
            };
            if base_address < 0x1000_0000 {
                trace("up taunt: stock getter base looks invalid");
                return None;
            }
            let load_address = base_address + offset;
            registers[target_register] =
                if load_size == 8 { Some(*(load_address as *const u64) as usize) } else { None };
            if target_register == 0 {
                last_load = Some((load_address, load_size));
            }
            instruction_address += 4;
            continue;
        }

        if (instruction & 0x1F80_0000 == 0x1200_0000 || instruction & 0x1F80_0000 == 0x1300_0000)
            && instruction & 31 == 0
            && (instruction >> 5) & 31 == 0
        {
            instruction_address += 4;
            continue;
        }
        trace!("up taunt: stock getter instruction {:#010x} not followed", instruction);
        return None;
    }
    None
}