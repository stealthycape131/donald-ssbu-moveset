use {
    smash::{
        app::{self, lua_bind::*},
        lib::{lua_const::*, L2CValue},
        lua2cpp::{L2CAgentBase, L2CFighterCommon},
        phx::{Hash40, Vector2f, Vector3f},
    },
    smash_script::*,
    smashline::*,
};
use crate::util::*;
use crate::ronald::systems::pinch;


mod tuning;
mod unhappy_set;
mod hamburger_da;
pub use {
    tuning::*,
    unhappy_set::*,
    hamburger_da::*,
};

// ground phases
pub const PHASE_GROUND_RUSH: u8 = 0;
pub const PHASE_GROUND_ASSEMBLE: u8 = 1;
pub const PHASE_GROUND_INTRO: u8 = 2;
pub const PHASE_GROUND_POINT: u8 = 3;
pub const PHASE_GROUND_MISS: u8 = 4;

// air phases
pub const PHASE_AIR_JUMP: u8 = 10;
pub const PHASE_AIR_FALL: u8 = 11;
pub const PHASE_AIR_LAND: u8 = 12;
pub const PHASE_AIR_ARMS_UP: u8 = 13;
pub const PHASE_AIR_PUNCH: u8 = 14;
pub const PHASE_AIR_HOP: u8 = 15;

// burger parts
pub const PART_BOTTOM_BUN: usize = 0;
pub const PART_PATTY: usize = 1;
pub const PART_LETTUCE: usize = 2;
pub const PART_TOP_BUN: usize = 3;
pub const PART_SHAKE: usize = 4;
pub const PART_FRIES: usize = 5;
pub const BIG_PART_COUNT: usize = crate::props::BIG_PART_NAMES.len();

// timing
pub const FINAL_SMASH_MAX_FRAMES: i32 = 1200;
pub const SLOW_LIFT_FRAME: i32 = 60;
pub const ZOOM_OUT_FRAME: i32 = 45;
pub const READY_GUARD_FRAMES: i32 = 180;
pub const VICTIM_WATCH_FRAMES: i32 = 240;

// game
pub const FINAL_START_EVENT: u64 = 0x201bc9217c;
pub const FINAL_FLAG_EVENT: u64 = 0x1f20a9d549;
pub const FINAL_END_EVENT: u64 = 0x1e0aba2d68;
pub const FINAL_ACTOR_OFFSET: usize = 0xA8;
pub const FINAL_AURA_EFFECTS: [&str; 3] = ["sys_final_aura", "sys_final_aura2", "sys_final_aura_charge"];

// per player
pub static mut TOP_BLAST_ZONES: [f32; MAX_PLAYERS] = [0.0; MAX_PLAYERS];
pub static mut STANDARD_START_PLAYED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut END_POSITIONS: [(f32, f32, f32); MAX_PLAYERS] = [(0.0, 0.0, 1.0); MAX_PLAYERS];
pub static mut READY_GUARD_TIMERS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub static mut FINAL_SMASH_IN_USE: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut VICTIM_WATCH_TIMERS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub static mut ACTOR_MISMATCH_LOGGED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut CHECK_ATTACK_LOGGED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];

// held victims
pub const VICTIM_START_POSE: &str = "damage_hi_3";
pub static mut IN_HELD_STATUS: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut HOLDER_TAGS: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];

pub static mut FIGHTER_MANAGER_ADDRESS: usize = 0;


// =========================================================================================================

pub fn install_final_smash() {
    use Priority::Low as LowPriority;
    let mut agent = Agent::new("captain");

    agent
        .set_costume(costumes())
        .status(Main, *FIGHTER_STATUS_KIND_FINAL, final_status_main)
        .status(End, *FIGHTER_STATUS_KIND_FINAL, final_status_end)
        .status(Init, *FIGHTER_STATUS_KIND_FINAL, final_status_blank)
        .status(Exec, *FIGHTER_STATUS_KIND_FINAL, final_status_blank)
        .status(Exit, *FIGHTER_STATUS_KIND_FINAL, final_status_blank)
        .status(CheckAttack, *FIGHTER_STATUS_KIND_FINAL, final_status_check_attack)
        .status(Init, *FIGHTER_CAPTAIN_STATUS_KIND_FINAL_END, final_end_status_init)
        .status(Main, *FIGHTER_CAPTAIN_STATUS_KIND_FINAL_END, final_end_status_main)
        .status(Exec, *FIGHTER_CAPTAIN_STATUS_KIND_FINAL_END, final_status_blank);

    for motion_name in [
        "finalstart",
        "finalairstart",
        "finalridel",
        "finalrider",
        "finalairridel",
        "finalairrider",
        "finalend",
        "finalairend",
    ] {
        let game_script: AcmdFunction = match motion_name {
            "finalstart" => final_start_game,
            "finalairstart" => final_air_start_game,
            _ => script_blank,
        };
        agent
            .game_acmd(format!("game_{}", motion_name).as_str(), game_script, LowPriority)
            .effect_acmd(format!("effect_{}", motion_name).as_str(), script_blank, LowPriority)
            .sound_acmd(format!("sound_{}", motion_name).as_str(), script_blank, LowPriority)
            .expression_acmd(format!("expression_{}", motion_name).as_str(), script_blank, LowPriority);
    }
    agent.install();

    // held victims
    Agent::new("fighter")
        .status(Pre, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP, victim_status_pre)
        .status(Main, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP, victim_status_main)
        .status(End, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP, victim_status_end)
        .status(Init, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP, victim_status_init)
        .status(Exec, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP, victim_status_exec)
        .status(Exit, *FIGHTER_STATUS_KIND_DAMAGE_SLEEP, victim_status_exit)
        .install();
}

#[derive(Clone, Copy)]
pub struct BurgerPart {
    pub is_active: bool,
    pub x: f32,
    pub y: f32,
    pub vel_x: f32,
    pub vel_y: f32,
    pub is_flying: bool,
}

pub const EMPTY_BURGER_PART: BurgerPart =
    BurgerPart { is_active: false, x: 0.0, y: 0.0, vel_x: 0.0, vel_y: 0.0, is_flying: false };

#[derive(Clone, Copy)]
pub struct FinalSmashState {
    pub is_active: bool,
    pub phase: u8,
    pub phase_frame: i32,
    pub start_x: f32,
    pub start_y: f32,
    pub lr: f32,
    pub floor_y: f32,
    pub burger_x: f32,
    pub vel_y: f32,
    pub vel_x: f32,

    pub victim_count: usize,
    pub victim_ids: [u32; MAX_PLAYERS],
    pub victim_positions: [(f32, f32); MAX_PLAYERS],
    pub victim_start_positions: [(f32, f32); MAX_PLAYERS],
    pub parts: [BurgerPart; BIG_PART_COUNT],
    pub burst: i32,
    pub has_landed: bool,

    pub age: i32,
    pub victim_pose: &'static str,
    pub voice: &'static str,
    pub rise_height: f32,
    pub flight_frame: i32,
    pub apex_height: f32,
}

pub const EMPTY_FINAL_SMASH_STATE: FinalSmashState = FinalSmashState {
    is_active: false,
    phase: 0,
    phase_frame: 0,
    start_x: 0.0,
    start_y: 0.0,
    lr: 1.0,
    floor_y: 0.0,
    burger_x: 0.0,
    vel_y: 0.0,
    vel_x: 0.0,

    victim_count: 0,
    victim_ids: [0; MAX_PLAYERS],
    victim_positions: [(0.0, 0.0); MAX_PLAYERS],
    victim_start_positions: [(0.0, 0.0); MAX_PLAYERS],
    parts: [EMPTY_BURGER_PART; BIG_PART_COUNT],
    burst: -1,
    has_landed: false,

    age: 0,
    victim_pose: VICTIM_START_POSE,
    voice: "",
    rise_height: AIR_RISE_HEIGHT,
    flight_frame: 0,
    apex_height: LAUNCH_APEX_HEIGHT,
};

pub static mut FINAL_SMASH_STATES: [FinalSmashState; MAX_PLAYERS] = [EMPTY_FINAL_SMASH_STATE; MAX_PLAYERS];

pub unsafe fn get_burger_part(entry_id: usize, part_index: usize) -> Option<(f32, f32, f32)> {
    let state = &FINAL_SMASH_STATES[entry_id];
    if !state.is_active || !state.parts[part_index].is_active {
        return None;
    }
    Some((state.parts[part_index].x, state.parts[part_index].y, state.lr))
}

pub unsafe fn reset_final_smash_state(entry_id: usize) {
    FINAL_SMASH_STATES[entry_id] = EMPTY_FINAL_SMASH_STATE;
    FINAL_SMASH_IN_USE[entry_id] = false;
    READY_GUARD_TIMERS[entry_id] = 0;
    VICTIM_WATCH_TIMERS[entry_id] = 0;
}

pub unsafe fn get_victim_status() -> i32 {
    *FIGHTER_STATUS_KIND_DAMAGE_SLEEP
}

pub unsafe fn get_holder_tag(victim_entry_id: usize) -> u32 {
    let tag = HOLDER_TAGS[victim_entry_id];
    if tag != 0 && !find_fighter_by_tag(tag).map_or(false, |holder| FINAL_SMASH_STATES[entry(holder)].is_active) {
        HOLDER_TAGS[victim_entry_id] = 0;
    }
    HOLDER_TAGS[victim_entry_id]
}

pub unsafe fn get_fighter_id(module_accessor: Boma) -> u32 {
    (*module_accessor).battle_object_id
}

pub unsafe fn get_fighter_tag(module_accessor: Boma) -> u32 {
    (*module_accessor).battle_object_id + 1
}

pub unsafe fn find_fighter_by_tag(tag: u32) -> Option<Boma> {
    if tag == 0 {
        None
    } else {
        find_module_accessor(tag - 1)
    }
}

pub unsafe fn find_module_accessor(battle_object_id: u32) -> Option<Boma> {
    if battle_object_id == *BATTLE_OBJECT_ID_INVALID as u32 || !app::sv_battle_object::is_active(battle_object_id) {
        return None;
    }
    let module_accessor = app::sv_battle_object::module_accessor(battle_object_id);
    if module_accessor.is_null() {
        None
    } else {
        Some(module_accessor)
    }
}

unsafe fn for_each_other_fighter(module_accessor: Boma, mut visit: impl FnMut(Boma, u32)) {
    let own_id = get_fighter_id(module_accessor);
    for other_entry_id in 0..MAX_PLAYERS as i32 {
        let battle_object_id = app::Fighter::get_id_from_entry_id(other_entry_id);
        if battle_object_id == own_id {
            continue;
        }
        let Some(other) = find_module_accessor(battle_object_id) else {
            continue;
        };
        if app::utility::get_category(&mut *other) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
            continue;
        }
        visit(other, battle_object_id);
    }
}


// helpers
pub fn ease_in_out(progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    progress * progress * (3.0 - 2.0 * progress)
}

pub unsafe fn play_effect_at(module_accessor: Boma, name: &str, x: f32, y: f32, size: f32) {
    let position = Vector3f { x, y, z: PostureModule::pos_z(module_accessor) };
    let rotation = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req(module_accessor, Hash40::new(name), &position, &rotation, size, 0, -1, false, 0);
}

pub unsafe fn find_floor_at(module_accessor: Boma, x: f32, y: f32, depth: f32) -> Option<f32> {
    ray_hit(module_accessor, Vector2f { x, y }, Vector2f { x: 0.0, y: -depth }).map(|point| point.y)
}

pub unsafe fn set_position(module_accessor: Boma, x: f32, y: f32) {
    PostureModule::set_pos(module_accessor, &Vector3f { x, y, z: PostureModule::pos_z(module_accessor) });
}

pub unsafe fn set_hand_moved_air(module_accessor: Boma) {
    StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_AIR), true);
    GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_NONE));
    KineticModule::change_kinetic(module_accessor, *FIGHTER_KINETIC_TYPE_NONE);
    KineticModule::clear_speed_all(module_accessor);
}

pub unsafe fn set_ground_stop(module_accessor: Boma) {
    StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_GROUND), true);
    GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
    KineticModule::change_kinetic(module_accessor, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
    KineticModule::clear_speed_all(module_accessor);
}

pub unsafe fn add_burger_part(module_accessor: Boma, state: &mut FinalSmashState, part_index: usize, x: f32, y: f32) {
    state.parts[part_index] = BurgerPart { is_active: true, x, y, ..EMPTY_BURGER_PART };
    crate::props::spawn_big_part(module_accessor, part_index);
}

pub unsafe fn get_fighter_manager() -> Option<*mut app::FighterManager> {
    if FIGHTER_MANAGER_ADDRESS == 0 {
        let mut address: usize = 0;
        if skyline::nn::ro::LookupSymbol(
            &mut address,
            b"_ZN3lib9SingletonIN3app14FighterManagerEE9instance_E\0".as_ptr(),
        ) != 0
            || address == 0
        {
            return None;
        }
        FIGHTER_MANAGER_ADDRESS = address;
    }
    let fighter_manager = *(FIGHTER_MANAGER_ADDRESS as *const *mut app::FighterManager);
    if fighter_manager.is_null() {
        None
    } else {
        Some(fighter_manager)
    }
}


// motions /sounds
pub unsafe fn play_final_motion(module_accessor: Boma, name: &str, frame: f32, rate: f32) {
    play_final_motion_blend(module_accessor, name, frame, rate, 0.0);
}

pub unsafe fn play_final_motion_blend(module_accessor: Boma, name: &str, frame: f32, rate: f32, blend: f32) {
    MotionModule::change_motion(module_accessor, Hash40::new(name), frame, rate, false, blend, false, false);
}

pub unsafe fn play_voice_line(module_accessor: Boma, entry_id: usize, name: &'static str) {
    if !FINAL_SMASH_STATES[entry_id].voice.is_empty() {
        SoundModule::stop_se(module_accessor, get_sound_hash(FINAL_SMASH_STATES[entry_id].voice), 0);
    }
    FINAL_SMASH_STATES[entry_id].voice = name;
    play_sound_on_accessor(module_accessor, name);
}

pub unsafe fn get_held_victims(module_accessor: Boma, entry_id: usize) -> Vec<Boma> {
    let own_tag = get_fighter_tag(module_accessor);
    (0..FINAL_SMASH_STATES[entry_id].victim_count)
        .filter_map(|victim_index| find_module_accessor(FINAL_SMASH_STATES[entry_id].victim_ids[victim_index]))
        .filter(|victim| HOLDER_TAGS[entry(*victim)] == own_tag)
        .collect()
}

pub unsafe fn hurt_victims(module_accessor: Boma, entry_id: usize, damage: f32) {
    let damage = damage * pinch::mul(module_accessor);
    for victim in get_held_victims(module_accessor, entry_id) {
        DamageModule::add_damage(victim, damage, 0);
    }
}

pub unsafe fn play_victim_motion(module_accessor: Boma, entry_id: usize, name: &'static str) {
    FINAL_SMASH_STATES[entry_id].victim_pose = name;
    for victim in get_held_victims(module_accessor, entry_id) {
        play_final_motion(victim, name, 0.0, 1.0);
    }
}


// status fix
pub unsafe extern "C" fn final_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    let state = &mut FINAL_SMASH_STATES[entry_id];
    *state = EMPTY_FINAL_SMASH_STATE;
    state.is_active = true;
    state.start_x = PostureModule::pos_x(module_accessor);
    state.start_y = PostureModule::pos_y(module_accessor);
    state.lr = PostureModule::lr(module_accessor);
    if state.lr.abs() < 0.5 {
        state.lr = 1.0;
    }

    for flag in [
        *FIGHTER_INSTANCE_WORK_ID_FLAG_ONE_MORE_FINAL,
        *FIGHTER_INSTANCE_WORK_ID_FLAG_RESERVE_ONE_MORE_FINAL,
        *FIGHTER_INSTANCE_WORK_ID_FLAG_RESERVE_ONE_MORE_CHARGE_FINAL,
    ] {
        WorkModule::off_flag(module_accessor, flag);
    }
    for effect_name in FINAL_AURA_EFFECTS {
        EffectModule::kill_kind(module_accessor, Hash40::new(effect_name), false, true);
    }
    FINAL_SMASH_IN_USE[entry_id] = true;
    READY_GUARD_TIMERS[entry_id] = 0;
    CHECK_ATTACK_LOGGED[entry_id] = false;

    notify_event_msc_cmd!(fighter, Hash40::new_raw(FINAL_START_EVENT));
    notify_event_msc_cmd!(fighter, Hash40::new_raw(FINAL_FLAG_EVENT), false);
    set_final_common_flags(module_accessor, true);

    ModelModule::enable_gold_eye(module_accessor);

    KineticModule::clear_speed_all(module_accessor);
    HitModule::set_whole(module_accessor, app::HitStatus(*HIT_STATUS_XLU), 0);

    let dead_range = app::sv_camera_manager::dead_range(fighter.lua_state_agent);
    TOP_BLAST_ZONES[entry_id] = dead_range.z.max(dead_range.w);
    STANDARD_START_PLAYED[entry_id] = false;
    if is_grounded(module_accessor) {
        // happy set
        state.phase = PHASE_GROUND_INTRO;
        state.floor_y = state.start_y;
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        KineticModule::change_kinetic(module_accessor, *FIGHTER_KINETIC_TYPE_MOTION);
        play_final_motion(module_accessor, "entry_r", DRAGON_INSTALL_START_FRAME, DRAGON_INSTALL_START_RATE);
        play_sound_on_accessor(module_accessor, SOUND_FLASH);
        play_voice_line(module_accessor, entry_id, SOUND_CALL_GROUND);
    } else {
        // hamburger da
        state.phase = PHASE_AIR_JUMP;
        let top = TOP_BLAST_ZONES[entry_id];
        if top > state.start_y + 20.0 {
            state.rise_height = AIR_RISE_HEIGHT.min(top - AIR_RISE_TOP_MARGIN - state.start_y).max(0.0);
        }
        set_hand_moved_air(module_accessor);
        play_final_motion(module_accessor, "final_air_start", AIR_LEAP_FRAME, 1.0);
        play_sound_on_accessor(module_accessor, SOUND_FLASH);
    }
    trace!(
        "p{} FINAL at ({:.1}, {:.1}) lr {} {} rise {:.0} | {}",
        entry_id,
        state.start_x,
        state.start_y,
        state.lr,
        if state.phase < PHASE_AIR_JUMP { "Unhappy Set" } else { "Hamburger da" },
        state.rise_height,
        get_final_flags_text(module_accessor)
    );
    fighter.sub_shift_status_main(L2CValue::Ptr(final_status_loop as *const () as _))
}

pub unsafe extern "C" fn final_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    let is_done = match FINAL_SMASH_STATES[entry_id].phase {
        PHASE_GROUND_INTRO => run_ground_intro(module_accessor, entry_id),
        PHASE_GROUND_RUSH => run_ground_rush(module_accessor, entry_id),
        PHASE_GROUND_ASSEMBLE => run_ground_assemble(module_accessor, entry_id),
        PHASE_GROUND_POINT => run_ground_point(module_accessor, entry_id),
        PHASE_GROUND_MISS => MotionModule::is_end(module_accessor),
        PHASE_AIR_JUMP => run_air_jump(module_accessor, entry_id),
        PHASE_AIR_FALL => run_air_fall(module_accessor, entry_id),
        PHASE_AIR_LAND | PHASE_AIR_ARMS_UP | PHASE_AIR_PUNCH => run_air_ride(module_accessor, entry_id),
        PHASE_AIR_HOP => run_air_hop(module_accessor, entry_id),
        _ => true,
    };

    move_flying_parts(entry_id);
    if FINAL_SMASH_STATES[entry_id].phase <= PHASE_GROUND_MISS {
        move_launched_victims(module_accessor, entry_id);
    }
    hold_victims(module_accessor, entry_id);

    if FINAL_SMASH_STATES[entry_id].burst >= 0 {
        update_burst_hitbox(fighter, module_accessor, entry_id);
        release_blue_falcon_victims(entry_id);
    }
    FINAL_SMASH_STATES[entry_id].phase_frame += 1;
    FINAL_SMASH_STATES[entry_id].age += 1;
    if FINAL_SMASH_STATES[entry_id].age == SLOW_LIFT_FRAME {
        remove_opponent_slow(module_accessor, "start over");
    }

    if FINAL_SMASH_STATES[entry_id].age == ZOOM_OUT_FRAME {
        macros::CAM_ZOOM_OUT_FINAL(fighter);
        trace!("p{} FINAL: zoom out", entry_id);
    }

    // safety stop
    let is_too_long = FINAL_SMASH_STATES[entry_id].age > FINAL_SMASH_MAX_FRAMES;
    if !is_done && is_too_long {
        trace!(
            "p{} FINAL: still running after {} frames in phase {} (t {}), ended",
            entry_id,
            FINAL_SMASH_STATES[entry_id].age,
            FINAL_SMASH_STATES[entry_id].phase,
            FINAL_SMASH_STATES[entry_id].phase_frame
        );
    }
    if is_done || is_too_long {
        finish_final_smash(fighter, module_accessor, entry_id);
        return 1.into();
    }
    0.into()
}

pub unsafe extern "C" fn final_status_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    cleanup_final_smash(fighter, module_accessor, entry(module_accessor));
    0.into()
}

pub unsafe extern "C" fn final_status_blank(_fighter: &mut L2CFighterCommon) -> L2CValue {
    0.into()
}

pub unsafe extern "C" fn final_status_check_attack(
    fighter: &mut L2CFighterCommon,
    _arg1: &L2CValue,
    _arg2: &L2CValue,
) -> L2CValue {
    let entry_id = entry(fighter.module_accessor);
    if !CHECK_ATTACK_LOGGED[entry_id] {
        CHECK_ATTACK_LOGGED[entry_id] = true;
        trace!("p{} FINAL: hit landed, Falcon's CheckAttack skipped", entry_id);
    }
    0.into()
}

pub unsafe fn remove_opponent_slow(module_accessor: Boma, reason: &str) {
    let mut slowed_count = 0;
    for_each_other_fighter(module_accessor, |opponent, _| {
        if SlowModule::is_slow(opponent) {
            slowed_count += 1;
        }
        SlowModule::clear_whole(opponent);
        SlowModule::clear(opponent);
    });
    trace!("p{} FINAL: slow lifted ({}), {} were slowed", entry(module_accessor), reason, slowed_count);
}


// catching
pub unsafe fn catch_victims_in_box(
    module_accessor: Boma,
    entry_id: usize,
    from_x: f32,
    to_x: f32,
    bottom_y: f32,
    top_y: f32,
) {
    let own_tag = get_fighter_tag(module_accessor);
    let state = &mut FINAL_SMASH_STATES[entry_id];
    for_each_other_fighter(module_accessor, |opponent, battle_object_id| {
        // not held or caught
        let opponent_entry_id = entry(opponent);
        if get_holder_tag(opponent_entry_id) != 0
            || state.victim_ids[..state.victim_count].contains(&battle_object_id)
            || state.victim_count >= MAX_PLAYERS
        {
            return;
        }

        if HitModule::get_total_status(opponent, 0) != *HIT_STATUS_NORMAL as u64 {
            return;
        }

        if TeamModule::hit_team_no(opponent) == TeamModule::hit_team_no(module_accessor) {
            return;
        }

        let status_kind = StatusModule::status_kind(opponent);
        if [
            *FIGHTER_STATUS_KIND_DEAD,
            *FIGHTER_STATUS_KIND_STANDBY,
            *FIGHTER_STATUS_KIND_REBIRTH,
            *FIGHTER_STATUS_KIND_ENTRY,
            *FIGHTER_STATUS_KIND_DAMAGE_SONG,
        ]
        .contains(&status_kind)
        {
            return;
        }

        let (opponent_x, opponent_y) = (PostureModule::pos_x(opponent), PostureModule::pos_y(opponent));
        if opponent_x < from_x.min(to_x) || opponent_x > from_x.max(to_x) || opponent_y < bottom_y || opponent_y > top_y
        {
            return;
        }

        // caught
        let victim_index = state.victim_count;
        state.victim_count += 1;
        state.victim_ids[victim_index] = battle_object_id;
        state.victim_positions[victim_index] = (opponent_x, opponent_y);
        HOLDER_TAGS[opponent_entry_id] = own_tag;
        StatusModule::change_status_request_from_script(opponent, get_victim_status(), false);

        if state.phase == PHASE_GROUND_RUSH && MotionModule::frame(module_accessor) > RUSH_BLOW_FRAME {
            DamageModule::add_damage(opponent, RUSH_BLOW_DAMAGE * pinch::mul(module_accessor), 0);
        }
        trace!("p{} FINAL caught entry {} at ({:.1}, {:.1})", entry_id, opponent_entry_id, opponent_x, opponent_y);
    });
}

pub unsafe fn hold_victims(module_accessor: Boma, entry_id: usize) {
    let own_tag = get_fighter_tag(module_accessor);
    let state = &mut FINAL_SMASH_STATES[entry_id];
    for victim_index in 0..state.victim_count {
        let Some(victim) = find_module_accessor(state.victim_ids[victim_index]) else {
            continue;
        };
        let victim_entry_id = entry(victim);
        if HOLDER_TAGS[victim_entry_id] != own_tag {
            continue;
        }
        let status_kind = StatusModule::status_kind(victim);
        if status_kind == *FIGHTER_STATUS_KIND_DEAD || status_kind == *FIGHTER_STATUS_KIND_STANDBY {
            HOLDER_TAGS[victim_entry_id] = 0;
            continue;
        }
        if state.burst >= 0 {
            continue;
        }

        if status_kind != get_victim_status() {
            StatusModule::change_status_request_from_script(victim, get_victim_status(), false);
        } else if IN_HELD_STATUS[victim_entry_id] && MotionModule::motion_kind(victim) != get_hash40(state.victim_pose) {
            play_final_motion(victim, state.victim_pose, 0.0, 1.0);
        }

        KineticModule::clear_speed_all(victim);
        set_position(victim, state.victim_positions[victim_index].0, state.victim_positions[victim_index].1);
    }
}


// burst
pub unsafe fn start_burst(module_accessor: Boma, entry_id: usize) {
    let state = &mut FINAL_SMASH_STATES[entry_id];

    if state.burst >= 0 {
        return;
    }
    state.burst = 0;
    fling_burger_parts(state);

    let is_pinned_in_air = state.phase >= PHASE_AIR_JUMP && state.victim_count > 0;
    for victim in get_held_victims(module_accessor, entry_id) {
        if is_pinned_in_air {
            let (victim_x, victim_y) = (PostureModule::pos_x(victim), PostureModule::pos_y(victim));
            play_effect_at(module_accessor, "sys_bomb_b", victim_x, victim_y + 6.0, 2.2);
            play_effect_at(module_accessor, "sys_bomb_a", victim_x, victim_y + 14.0, 1.4);
        }
        HitModule::set_whole(victim, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    }

    // exit anim
    if !is_pinned_in_air {
        let center_y = state.floor_y + BIG_BURGER_HEIGHT * 0.5;
        play_effect_at(module_accessor, "sys_bomb_b", state.burger_x, center_y, 2.5);
        play_effect_at(module_accessor, "sys_erace_smoke", state.burger_x, state.floor_y, 2.2);
    }
    CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_L);
    play_sound_on_accessor(module_accessor, SOUND_BURST);
    remove_opponent_slow(module_accessor, "burst");

    if is_pinned_in_air {
        trace!("p{} FINAL: the pinned explode, {} to launch, the burger falls apart", entry_id, state.victim_count);
    } else {
        trace!("p{} FINAL: burst, {} to launch", entry_id, state.victim_count);
    }
}

fn fling_burger_parts(state: &mut FinalSmashState) {
    let (burger_x, lr) = (state.burger_x, state.lr);
    for (part_index, burger_part) in state.parts.iter_mut().enumerate() {
        if !burger_part.is_active {
            continue;
        }
        burger_part.is_flying = true;
        let side = if (burger_part.x - burger_x) * lr > 1.0 {
            1.0
        } else if part_index % 2 == 0 {
            -1.0
        } else {
            1.0
        };
        burger_part.vel_x = lr * side * (0.9 + 0.3 * part_index as f32);
        burger_part.vel_y = 2.2 + 0.5 * (part_index % 3) as f32;
    }
}

pub unsafe fn move_flying_parts(entry_id: usize) {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    for burger_part in state.parts.iter_mut() {
        if !burger_part.is_active || !burger_part.is_flying {
            continue;
        }
        burger_part.vel_y -= BURST_PIECE_GRAVITY;
        burger_part.x += burger_part.vel_x;
        burger_part.y += burger_part.vel_y;
    }
    if state.burst >= BURST_PIECE_FRAMES {
        for burger_part in state.parts.iter_mut() {
            if burger_part.is_flying {
                burger_part.is_active = false;
            }
        }
    }
}

pub unsafe fn update_burst_hitbox(fighter: &mut L2CFighterCommon, module_accessor: Boma, entry_id: usize) {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    let burst_frame = state.burst;
    state.burst += 1;
    let is_ground = state.phase == PHASE_GROUND_POINT;
    if burst_frame == 0 && state.victim_count > 0 {
        let (damage, angle, knockback_growth, base_knockback) =
            if is_ground { UNHAPPY_SET_BURST_HIT } else { HAMBURGER_DA_BURST_HIT };
        let hit_data = Hit::punch(damage, angle, knockback_growth, base_knockback)
            .lag(2.0)
            .sound_extra_large()
            .lr_from_position()
            .hit_downed();
        let lr = PostureModule::lr(module_accessor);
        let offset_z = (state.burger_x - PostureModule::pos_x(module_accessor)) * lr;
        let offset_y = state.floor_y - PostureModule::pos_y(module_accessor);
        let agent: &mut L2CAgentBase = fighter;

        atk(
            agent,
            0,
            "top",
            hit_data,
            BIG_BUN_RADIUS * 0.6,
            [0.0, offset_y + 6.0 * BIG_PART_SCALE, offset_z - BIG_BUN_RADIUS * 0.5],
            Some([0.0, offset_y + 6.0 * BIG_PART_SCALE, offset_z + BIG_BUN_RADIUS * 0.5]),
        );
        atk(agent, 1, "top", hit_data, BIG_BUN_RADIUS * 0.5, [0.0, offset_y + 18.0 * BIG_PART_SCALE, offset_z], None);
        atk(
            agent,
            2,
            "top",
            hit_data,
            12.0,
            [0.0, offset_y + VICTIM_LIE_HEIGHT + 2.0, offset_z - VICTIM_LIE_SPACING],
            Some([0.0, offset_y + VICTIM_LIE_HEIGHT + 2.0, offset_z + VICTIM_LIE_SPACING]),
        );

        trace!("p{} FINAL: finishing hit out ({} victims)", entry_id, state.victim_count);
    }

    if burst_frame == BURST_HITBOX_FRAMES {
        AttackModule::clear_all(module_accessor);
        for victim in get_held_victims(module_accessor, entry_id) {
            HOLDER_TAGS[entry(victim)] = 0;
        }
    }
}


// ending
pub unsafe fn finish_final_smash(fighter: &mut L2CFighterCommon, module_accessor: Boma, entry_id: usize) {
    cleanup_final_smash(fighter, module_accessor, entry_id);
    trace!("p{} FINAL: over", entry_id);
    fighter.change_status(FIGHTER_CAPTAIN_STATUS_KIND_FINAL_END.into(), false.into());
}

pub unsafe fn cleanup_final_smash(fighter: &mut L2CFighterCommon, module_accessor: Boma, entry_id: usize) {
    if !FINAL_SMASH_STATES[entry_id].is_active {
        return;
    }

    set_final_common_flags(module_accessor, false);
    ModelModule::disable_gold_eye(module_accessor);
    VICTIM_WATCH_TIMERS[entry_id] = VICTIM_WATCH_FRAMES;
    WorkModule::set_float(module_accessor, 0.0, *FIGHTER_INSTANCE_WORK_ID_FLOAT_CHECK_DEAD_OFFSET_Y);
    ColorBlendModule::cancel_main_color(module_accessor, 0);
    notify_event_msc_cmd!(fighter, Hash40::new_raw(FINAL_END_EVENT));

    macros::CAM_ZOOM_OUT(fighter);
    CameraModule::end_final_zoom_out(module_accessor);
    CameraModule::reset_all(module_accessor);

    let lr = PostureModule::lr(module_accessor);
    END_POSITIONS[entry_id] = (
        PostureModule::pos_x(module_accessor),
        PostureModule::pos_y(module_accessor),
        if lr.abs() < 0.5 { FINAL_SMASH_STATES[entry_id].lr } else { lr },
    );
    remove_opponent_slow(module_accessor, "end");

    FINAL_SMASH_IN_USE[entry_id] = false;
    READY_GUARD_TIMERS[entry_id] = READY_GUARD_FRAMES;

    AttackModule::clear_all(module_accessor);
    for victim in get_held_victims(module_accessor, entry_id) {
        HOLDER_TAGS[entry(victim)] = 0;
    }

    FINAL_SMASH_STATES[entry_id].is_active = false;
    HitModule::set_whole(module_accessor, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    MotionModule::set_rate(module_accessor, 1.0);
}

pub unsafe fn set_final_common_flags(module_accessor: Boma, is_on: bool) {
    WorkModule::set_flag(module_accessor, is_on, *FIGHTER_INSTANCE_WORK_ID_FLAG_NO_DEAD);
    WorkModule::set_flag(module_accessor, is_on, *FIGHTER_INSTANCE_WORK_ID_FLAG_KO_SURVIVE);
    WorkModule::set_flag(module_accessor, !is_on, *FIGHTER_INSTANCE_WORK_ID_FLAG_NAME_CURSOR);
    WorkModule::set_flag(module_accessor, !is_on, *FIGHTER_INSTANCE_WORK_ID_FLAG_LOUPE);
    AreaModule::set_whole(module_accessor, !is_on);
}

pub unsafe fn place_at_end_position(module_accessor: Boma) {
    let (x, y, lr) = END_POSITIONS[entry(module_accessor)];
    set_position(module_accessor, x, y);
    PostureModule::set_lr(module_accessor, if lr < 0.0 { -1.0 } else { 1.0 });
    PostureModule::update_rot_y_lr(module_accessor);
}

pub unsafe extern "C" fn final_end_status_init(fighter: &mut L2CFighterCommon) -> L2CValue {
    place_at_end_position(fighter.module_accessor);
    0.into()
}

pub unsafe extern "C" fn final_end_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    trace!("p{} FINAL_END | {}", entry_id, get_final_flags_text(module_accessor));
    place_at_end_position(module_accessor);
    consume_final_smash(module_accessor);
    FINAL_SMASH_IN_USE[entry_id] = false;
    READY_GUARD_TIMERS[entry_id] = READY_GUARD_FRAMES;

    let (x, y) = (PostureModule::pos_x(module_accessor), PostureModule::pos_y(module_accessor));
    if let Some(floor_y) = find_floor_at(module_accessor, x, y + 3.0, 6.0) {
        set_position(module_accessor, x, floor_y);
        StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_GROUND), true);
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP));
        trace!("p{} FINAL_END: on the floor at {:.1},{:.1} -> wait", entry_id, x, floor_y);
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
    } else {
        StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_AIR), true);
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        trace!("p{} FINAL_END: in the air at {:.1},{:.1} -> fall", entry_id, x, y);
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
    }
    0.into()
}

pub unsafe fn get_ready_flags() -> [i32; 5] {
    [
        *FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL,
        *FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL_AVAILABLE,
        *FIGHTER_INSTANCE_WORK_ID_FLAG_ONE_MORE_FINAL,
        *FIGHTER_INSTANCE_WORK_ID_FLAG_RESERVE_ONE_MORE_FINAL,
        *FIGHTER_INSTANCE_WORK_ID_FLAG_RESERVE_ONE_MORE_CHARGE_FINAL,
    ]
}

pub unsafe fn consume_final_smash(module_accessor: Boma) {
    for flag in get_ready_flags() {
        WorkModule::off_flag(module_accessor, flag);
    }

    let aura_handle =
        WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_RESERVE_FINAL_AURA_EFFECT_HANDLE);
    if aura_handle != 0 {
        EffectModule::kill(module_accessor, aura_handle as u32, false, true);
    }
    for effect_name in FINAL_AURA_EFFECTS {
        EffectModule::kill_kind(module_accessor, Hash40::new(effect_name), false, true);
    }
}

pub unsafe fn guard_final_smash_ready(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    watch_released_victims(entry_id);
    release_final_smash_actor(module_accessor, entry_id);

    if !FINAL_SMASH_IN_USE[entry_id] && READY_GUARD_TIMERS[entry_id] <= 0 {
        return;
    }

    if !FINAL_SMASH_IN_USE[entry_id] {
        READY_GUARD_TIMERS[entry_id] -= 1;
    }

    let status_kind = StatusModule::status_kind(module_accessor);
    if status_kind == *FIGHTER_STATUS_KIND_FINAL || status_kind == *FIGHTER_CAPTAIN_STATUS_KIND_FINAL_END {
        return;
    }
    if READY_GUARD_TIMERS[entry_id] == READY_GUARD_FRAMES - 30 {
        trace!("p{} FINAL: 30 frames after the end | {}", entry_id, get_final_flags_text(module_accessor));
    }

    if get_ready_flags().iter().any(|flag| WorkModule::is_flag(module_accessor, *flag)) {
        trace!(
            "p{} FINAL: ready state back {} frames after the end, taken away",
            entry_id,
            READY_GUARD_FRAMES - READY_GUARD_TIMERS[entry_id]
        );
        consume_final_smash(module_accessor);
    }
}

pub unsafe fn watch_released_victims(entry_id: usize) {
    if VICTIM_WATCH_TIMERS[entry_id] <= 0 {
        return;
    }
    release_blue_falcon_victims(entry_id);
    VICTIM_WATCH_TIMERS[entry_id] -= 1;
}

pub unsafe fn release_blue_falcon_victims(entry_id: usize) {
    for victim_index in 0..FINAL_SMASH_STATES[entry_id].victim_count {
        if let Some(victim) = find_module_accessor(FINAL_SMASH_STATES[entry_id].victim_ids[victim_index]) {
            let status_kind = StatusModule::status_kind(victim);
            if (*FIGHTER_STATUS_KIND_CAPTAIN_FINAL_START..=*FIGHTER_STATUS_KIND_CAPTAIN_FINAL_END)
                .contains(&status_kind)
            {
                StatusModule::change_status_request_from_script(victim, *FIGHTER_STATUS_KIND_DAMAGE_FALL, false);
                trace!(
                    "p{} FINAL: entry {} was in Blue Falcon state {}, let fall",
                    entry_id,
                    entry(victim),
                    status_kind
                );
            }
        }
    }
}

pub unsafe fn release_final_smash_actor(module_accessor: Boma, entry_id: usize) {
    let status_kind = StatusModule::status_kind(module_accessor);
    if status_kind == *FIGHTER_STATUS_KIND_FINAL
        || status_kind == *FIGHTER_CAPTAIN_STATUS_KIND_FINAL_END
        || FINAL_SMASH_STATES[entry_id].is_active
    {
        return;
    }
    let Some(fighter_manager) = get_fighter_manager() else {
        return;
    };

    let actor_entry_id = FighterManager::get_final_actor_entry_id(fighter_manager) as u32;
    if actor_entry_id as usize != entry_id {
        ACTOR_MISMATCH_LOGGED[entry_id] = false;
        return;
    }

    let data = *(fighter_manager as *const *mut u8);
    if data.is_null() {
        return;
    }
    let actor_field = (data.add(FINAL_ACTOR_OFFSET)) as *mut u32;

    if *actor_field == actor_entry_id {
        *actor_field = u32::MAX;
        let actor_after = FighterManager::get_final_actor_entry_id(fighter_manager) as u32;
        trace!(
            "p{} FINAL: the game still had him as the Final Smash actor after it ended (status {}), released -> actor {} | game final {} | {}",
            entry_id,
            status_kind,
            actor_after as i32,
            FighterManager::is_final(fighter_manager) as i32,
            get_final_flags_text(module_accessor)
        );
    } else if !ACTOR_MISMATCH_LOGGED[entry_id] {
        ACTOR_MISMATCH_LOGGED[entry_id] = true;
        trace!(
            "p{} FINAL: still the Final Smash actor after it ended, but +0xA8 reads {} (not {}): left alone",
            entry_id,
            *actor_field,
            actor_entry_id
        );
    }
}


// victim status scripts
pub unsafe extern "C" fn victim_status_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    if get_holder_tag(entry_id) == 0 {
        IN_HELD_STATUS[entry_id] = false;
        return original_status(Pre, fighter, get_victim_status())(fighter);
    }
    IN_HELD_STATUS[entry_id] = true;
    StatusModule::init_settings(
        module_accessor,
        app::SituationKind(*SITUATION_KIND_AIR),
        *FIGHTER_KINETIC_TYPE_NONE,
        *GROUND_CORRECT_KIND_NONE as u32,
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
        0,
        0,
        0,
        0,
    );
    0.into()
}

pub unsafe extern "C" fn victim_status_init(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !IN_HELD_STATUS[entry(fighter.module_accessor)] {
        return original_status(Init, fighter, get_victim_status())(fighter);
    }
    0.into()
}

pub unsafe extern "C" fn victim_status_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    if !IN_HELD_STATUS[entry_id] {
        return original_status(Main, fighter, get_victim_status())(fighter);
    }
    KineticModule::clear_speed_all(module_accessor);
    HitModule::set_whole(module_accessor, app::HitStatus(*HIT_STATUS_XLU), 0);

    let pose = find_fighter_by_tag(HOLDER_TAGS[entry_id])
        .map_or(VICTIM_START_POSE, |holder| FINAL_SMASH_STATES[entry(holder)].victim_pose);
    play_final_motion(module_accessor, pose, 0.0, 1.0);
    fighter.sub_shift_status_main(L2CValue::Ptr(victim_status_loop as *const () as _))
}

pub unsafe extern "C" fn victim_status_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    KineticModule::clear_speed_all(module_accessor);
    if HOLDER_TAGS[entry_id] != 0 {
        let is_holding = find_fighter_by_tag(HOLDER_TAGS[entry_id])
            .map_or(false, |holder| FINAL_SMASH_STATES[entry(holder)].is_active);
        if is_holding {
            let motion_kind = MotionModule::motion_kind(module_accessor);
            if MotionModule::is_end(module_accessor)
                && motion_kind != get_hash40("down_wait_u")
                && motion_kind != get_hash40("down_wait_d")
            {
                MotionModule::set_rate(module_accessor, 0.0);
            }
            return 0.into();
        }
        HOLDER_TAGS[entry_id] = 0;
    }

    let status_kind = if is_grounded(module_accessor) { *FIGHTER_STATUS_KIND_WAIT } else { *FIGHTER_STATUS_KIND_FALL };
    fighter.change_status(status_kind.into(), false.into());
    0.into()
}

pub unsafe extern "C" fn victim_status_exec(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !IN_HELD_STATUS[entry(fighter.module_accessor)] {
        return original_status(Exec, fighter, get_victim_status())(fighter);
    }
    0.into()
}

pub unsafe extern "C" fn victim_status_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);
    if !IN_HELD_STATUS[entry_id] {
        return original_status(End, fighter, get_victim_status())(fighter);
    }
    IN_HELD_STATUS[entry_id] = false;
    HOLDER_TAGS[entry_id] = 0;
    HitModule::set_whole(module_accessor, app::HitStatus(*HIT_STATUS_NORMAL), 0);
    MotionModule::set_rate(module_accessor, 1.0);
    0.into()
}

pub unsafe extern "C" fn victim_status_exit(fighter: &mut L2CFighterCommon) -> L2CValue {
    if !IN_HELD_STATUS[entry(fighter.module_accessor)] {
        return original_status(Exit, fighter, get_victim_status())(fighter);
    }
    0.into()
}

//syart
pub unsafe fn play_standard_start(agent: &mut L2CAgentBase, camera: &str) {
    let module_accessor = agent.module_accessor;

    if StatusModule::status_kind(module_accessor) != *FIGHTER_STATUS_KIND_FINAL {
        return;
    }
    let entry_id = entry(module_accessor);
    if STANDARD_START_PLAYED[entry_id] {
        return;
    }
    STANDARD_START_PLAYED[entry_id] = true;
    trace!("p{} FINAL: standard start ({}) | {}", entry_id, camera, get_final_flags_text(module_accessor));

    if macros::is_excute(agent) {
        macros::CHECK_VALID_FINAL_START_CAMERA(agent, 0, 7, 20, 0, 0, 0);
        macros::SLOW_OPPONENT(agent, 10.0, 30.0);
    }

    // camera start
    if !WorkModule::is_flag(module_accessor, *FIGHTER_INSTANCE_WORK_ID_FLAG_DISABLE_FINAL_START_CAMERA) {
        if macros::is_excute(agent) {
            macros::FT_SET_FINAL_FEAR_FACE(agent, 60);
            macros::REQ_FINAL_START_CAMERA(agent, Hash40::new(camera), false);
            macros::FT_START_CUTIN(agent);
        }
    } else if macros::is_excute(agent) {
        macros::FT_START_CUTIN(agent);
    }
}

pub unsafe extern "C" fn final_start_game(agent: &mut L2CAgentBase) {
    play_standard_start(agent, "d04finalstart.nuanmb");
}

pub unsafe extern "C" fn final_air_start_game(agent: &mut L2CAgentBase) {
    play_standard_start(agent, "d04finalairstart.nuanmb");
}

pub unsafe extern "C" fn entry_game(agent: &mut L2CAgentBase) {
    play_standard_start(agent, "d04finalstart.nuanmb");
}


// logs
pub unsafe fn get_final_flags_text(module_accessor: Boma) -> String {
    let get_flag_number = |flag: i32| if WorkModule::is_flag(module_accessor, flag) { 1 } else { 0 };
    format!(
        "final {} available {} status {} charge {} one_more {} reserve_one_more {} aura_h {}",
        get_flag_number(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL),
        get_flag_number(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL_AVAILABLE),
        get_flag_number(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL_STATUS),
        get_flag_number(*FIGHTER_INSTANCE_WORK_ID_FLAG_FINAL_CHARGE),
        get_flag_number(*FIGHTER_INSTANCE_WORK_ID_FLAG_ONE_MORE_FINAL),
        get_flag_number(*FIGHTER_INSTANCE_WORK_ID_FLAG_RESERVE_ONE_MORE_FINAL),
        WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_RESERVE_FINAL_AURA_EFFECT_HANDLE)
    )
}