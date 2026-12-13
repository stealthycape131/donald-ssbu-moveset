use super::*;

use crate::ronald::specials::{NEUTRAL_B_PHASE, NEUTRAL_B_PHASE_STANCE, NEUTRAL_B_PHASE_TAP, SPECIAL_IS_DECIDING};

// spawn requests
pub static mut SPAWN: [(i32, i32, i32); MAX_PLAYERS] = [(-1, 0, 0); MAX_PLAYERS];
pub static mut KIND: [(u32, i32); PROP_STATE_SLOTS] = [(0, -1); PROP_STATE_SLOTS];

// held props
pub static mut HELD_FRY_FLAGS: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut HELD_FRIES_BOX_FLAGS: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
pub static mut HELD_BOOK_FLAGS: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];

pub const HELD_BOOK_FLIPPED_MESHES: [&str; 4] =
    ["hpmagcoverfshape", "hpmaginsidefshape", "hpmagpagefshape", "hpmagcoverdarkfshape"];

// held prop motions
pub const FRY_MOTIONS: &[&str] = &["attack_s4_s", "attack_s4_hi", "attack_s4_lw", "attack_s4_hold", "attack_air_f"];
pub const FRIES_BOX_MOTIONS: &[&str] = &["attack_s3_s", "attack_s3_hi", "attack_s3_lw"];
pub const FORWARD_SMASH_MOTIONS: &[&str] = &["attack_s4_s", "attack_s4_hi", "attack_s4_lw"];
pub const FORWARD_AIR_FRY_END_FRAME: f32 = 17.0;
pub const FORWARD_SMASH_FRY_END_FRAME: f32 = 26.0;

// fries
pub static mut FRIES_GENERATIONS: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];

// dropped book
pub static mut MAGAZINE_DROP_POSITIONS: [Option<(f32, f32)>; MAX_PLAYERS] = [None; MAX_PLAYERS];
pub const MAGAZINE_SPAWN_DROPPED: i32 = 1;

// cheese
pub const CHEESE_MAX_COUNT: usize = 3;
pub static mut CHEESE_QUEUES: [[u32; CHEESE_MAX_COUNT]; MAX_PLAYERS] = [[0; CHEESE_MAX_COUNT]; MAX_PLAYERS];
pub static mut CHEESE_EXPIRING_IDS: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub const CHEESE_AHEAD_DISTANCE: f32 = 13.0;
pub const CHEESE_MAX_FLOOR_STEP: f32 = 5.0;

// food
pub const FOOD_SLOT_COUNT: usize = 3;
pub static mut FOOD_SLOTS: [[u32; FOOD_SLOT_COUNT]; MAX_PLAYERS] = [[0; FOOD_SLOT_COUNT]; MAX_PLAYERS];
pub static mut FOOD_PENDING_SLOTS: [usize; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub const SHAKE_CHANCE_PERCENT: i32 = 25;
pub const FOOD_MODE_APPLE: i32 = 0;
pub const FOOD_MODE_SHAKE: i32 = 1;

// victory props
pub const BENCH_MESHES: [&str; 2] = ["benchwoodshape", "benchironshape"];
pub const WIN1_BOOK_MESHES: [&str; 4] =
    ["w1magcovershape", "w1maginsideshape", "w1magpageshape", "w1magcoverdarkshape"];
pub const WIN1_GIRL_MATERIAL_COUNT: usize = 6;

pub const WIN1_GIRL_MESHES: [&str; 42] = [
    "w1g0skinshape",
    "w1g0hairshape",
    "w1g0shirtshape",
    "w1g0pantsshape",
    "w1g0faceshape",
    "w1g0noseshape",
    "w1g1skinshape",
    "w1g1hairshape",
    "w1g1shirtshape",
    "w1g1pantsshape",
    "w1g1faceshape",
    "w1g1noseshape",
    "w1g2skinshape",
    "w1g2hairshape",
    "w1g2shirtshape",
    "w1g2pantsshape",
    "w1g2faceshape",
    "w1g2noseshape",
    "w1g3skinshape",
    "w1g3hairshape",
    "w1g3shirtshape",
    "w1g3pantsshape",
    "w1g3faceshape",
    "w1g3noseshape",
    "w1g4skinshape",
    "w1g4hairshape",
    "w1g4shirtshape",
    "w1g4pantsshape",
    "w1g4faceshape",
    "w1g4noseshape",
    "w1g5skinshape",
    "w1g5hairshape",
    "w1g5shirtshape",
    "w1g5pantsshape",
    "w1g5faceshape",
    "w1g5noseshape",
    "w1g6skinshape",
    "w1g6hairshape",
    "w1g6shirtshape",
    "w1g6pantsshape",
    "w1g6faceshape",
    "w1g6noseshape",
];

pub const WIN1_LENGTH_FRAMES: f32 = 150.0;

// ==============================================================================================================

// spawning
pub unsafe fn spawn_prop(module_accessor: Boma, prop_kind: i32, mode: i32, prop_index: i32) {
    let entry_id = entry(module_accessor);

    SPAWN[entry_id] = (prop_kind, mode, prop_index);
    trace!(
        "p{} gen prop {} mode {} k {} (pool active {} generatable {})",
        entry_id,
        prop_kind,
        mode,
        prop_index,
        ArticleModule::get_active_num(module_accessor, PROP_ARTICLE_ID),
        ArticleModule::is_generatable(module_accessor, PROP_ARTICLE_ID)
    );

    install_boomerang_hit_handlers();

    let result = ArticleModule::generate_article(module_accessor, PROP_ARTICLE_ID, false, -1);
    SPAWN[entry_id].0 = -1;
    if result == 0 {
        #[cfg(feature = "trace")]
        debug_print(&format!("[ronald] prop {} not generated", prop_kind));
        trace("  -> not generated");
    } else {
        trace("  -> ok");
    }
}

pub fn kind_slot(battle_object_id: u32) -> usize {
    ((battle_object_id >> 16) ^ battle_object_id) as usize % PROP_STATE_SLOTS
}

pub unsafe fn kind_of(module_accessor: Boma) -> i32 {
    let battle_object_id = (*module_accessor).battle_object_id;
    let kind_entry = KIND[kind_slot(battle_object_id)];
    if kind_entry.0 == battle_object_id {
        kind_entry.1
    } else {
        -1
    }
}


// held props
pub unsafe fn set_fry_held(module_accessor: Boma) {
    HELD_FRY_FLAGS[entry(module_accessor)] = true;
}

pub unsafe fn set_fries_box_held(module_accessor: Boma) {
    HELD_FRIES_BOX_FLAGS[entry(module_accessor)] = true;
}

pub unsafe fn set_book_held(module_accessor: Boma) {
    HELD_BOOK_FLAGS[entry(module_accessor)] = true;
}

pub unsafe fn set_held_prop_visibility(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    let motion_kind = MotionModule::motion_kind(module_accessor);
    let motion_frame = MotionModule::frame(module_accessor);

    let is_motion_in = |names: &[&str]| names.iter().any(|name| motion_kind == get_hash40(name));

    // fry
    if !is_motion_in(FRY_MOTIONS) {
        HELD_FRY_FLAGS[entry_id] = false;
    }
    let is_fry_done = (motion_kind == get_hash40("attack_air_f") && motion_frame >= FORWARD_AIR_FRY_END_FRAME)
        || (is_motion_in(FORWARD_SMASH_MOTIONS) && motion_frame >= FORWARD_SMASH_FRY_END_FRAME);

    let is_flipped = MotionModule::is_flip(module_accessor);
    let show_mesh_pair = |name: &str, flipped_name: &str, is_visible: bool| {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(name), is_visible && !is_flipped);
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(flipped_name), is_visible && is_flipped);
    };
    show_mesh_pair("hpfryshape", "hpfryfshape", HELD_FRY_FLAGS[entry_id] && !is_fry_done);

    // fries box
    if !is_motion_in(FRIES_BOX_MOTIONS) {
        HELD_FRIES_BOX_FLAGS[entry_id] = false;
    }
    show_mesh_pair("hpfriesboxshape", "hpfriesboxfshape", HELD_FRIES_BOX_FLAGS[entry_id]);

    // facing left book fix
    if !is_motion_in(MAGAZINE_MOTIONS) {
        HELD_BOOK_FLAGS[entry_id] = false;
    }
    for name in HELD_BOOK_FLIPPED_MESHES {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(name), HELD_BOOK_FLAGS[entry_id] && is_flipped);
    }

    // stance burgers
    let neutral_b_phase = NEUTRAL_B_PHASE[entry_id];
    let is_holding_burgers = StatusModule::status_kind(module_accessor) == *FIGHTER_STATUS_KIND_SPECIAL_N
        && (neutral_b_phase == NEUTRAL_B_PHASE_STANCE
            || (neutral_b_phase == NEUTRAL_B_PHASE_TAP
                && SPECIAL_IS_DECIDING[entry_id]
                && StatusModule::situation_kind(module_accessor) == *SITUATION_KIND_GROUND));
    show_mesh_pair("hpburgerlshape", "hpburgerlfshape", is_holding_burgers);
    show_mesh_pair("hpburgerrshape", "hpburgerrfshape", is_holding_burgers);
}


// fries
pub unsafe fn spawn_fries(module_accessor: Boma, clump_index: i32) {
    if join_fries_group(module_accessor, clump_index) {
        return;
    }
    spawn_prop(module_accessor, PROP_KIND_FRIES, FRIES_MODE_NORMAL, clump_index);
}

unsafe fn join_fries_group(module_accessor: Boma, clump_index: i32) -> bool {
    if is_final_clump(clump_index) || clump_index % FRIES_GROUP_SIZE == 0 {
        return false;
    }
    let entry_id = entry(module_accessor);
    let group_index = (clump_index / FRIES_GROUP_SIZE) as usize;
    let lead_id = FRIES_LEAD_IDS[entry_id][group_index];
    if lead_id == 0 || !app::sv_battle_object::is_active(lead_id) {
        return false;
    }
    let lead_accessor = app::sv_battle_object::module_accessor(lead_id);
    if kind_of(lead_accessor) != PROP_KIND_FRIES {
        return false;
    }

    let state = get_prop_state(lead_accessor);
    let fries_group = get_fries_group(lead_accessor);
    if fries_group.group_index != group_index as i32
        || state.mode != FRIES_MODE_NORMAL
        || state.boom_timer >= 0
        || state.generation != FRIES_GENERATIONS[entry_id]
    {
        return false;
    }
    let member_index = (clump_index % FRIES_GROUP_SIZE) as usize;
    if fries_group.born_ages[member_index] < 0 {
        fries_group.born_ages[member_index] = state.age;
    }
    true
}

pub unsafe fn drop_old_fries(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    FRIES_GENERATIONS[entry_id] = FRIES_GENERATIONS[entry_id].wrapping_add(1);
}


// book
pub unsafe fn drop_magazine(module_accessor: Boma, x: f32, y: f32) {
    let entry_id = entry(module_accessor);
    HELD_BOOK_FLAGS[entry_id] = false;
    MAGAZINE_DROP_POSITIONS[entry_id] = Some((x, y));
    spawn_prop(module_accessor, PROP_KIND_MAGAZINE, MAGAZINE_SPAWN_DROPPED, 0);
    MAGAZINE_DROP_POSITIONS[entry_id] = None;
}


// burgers
pub unsafe fn spawn_burger(module_accessor: Boma, mode: i32) {
    spawn_prop(module_accessor, PROP_KIND_BURGER, mode, 0);
}

pub unsafe fn spawn_burger_with_index(module_accessor: Boma, mode: i32, burger_index: i32) {
    spawn_prop(module_accessor, PROP_KIND_BURGER, mode, burger_index);
}

pub unsafe fn spawn_burger_fan(module_accessor: Boma) {
    for fan_index in 0..BURGER_FAN_VELOCITIES.len() as i32 {
        spawn_prop(module_accessor, PROP_KIND_BURGER, BURGER_MODE_FAN, fan_index);
    }
}

pub unsafe fn spawn_big_part(module_accessor: Boma, part_index: usize) {
    let entry_id = entry(module_accessor);
    let battle_object_id = BIG_PART_IDS[entry_id][part_index];
    if battle_object_id != 0 && app::sv_battle_object::is_active(battle_object_id) {
        return;
    }
    BIG_PART_IDS[entry_id][part_index] = 0;
    spawn_prop(module_accessor, PROP_KIND_BURGER, BURGER_MODE_BIG, part_index as i32);
}

pub unsafe fn set_burger_mesh(module_accessor: Boma, part: i32) {
    for (mesh_index, mesh_name) in BURGER_MESH_NAMES.iter().enumerate() {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), mesh_index as i32 == part + 1);
    }
}


// cheese
pub unsafe fn find_cheese_floor(module_accessor: Boma, x: f32, y: f32) -> Option<f32> {
    find_floor_below(module_accessor, x, y + CHEESE_MAX_FLOOR_STEP, 2.0 * CHEESE_MAX_FLOOR_STEP)
}

pub unsafe fn spawn_cheese(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    let x = PostureModule::pos_x(module_accessor) + CHEESE_AHEAD_DISTANCE * PostureModule::lr(module_accessor);
    if StatusModule::situation_kind(module_accessor) != *SITUATION_KIND_GROUND
        || find_cheese_floor(module_accessor, x, PostureModule::pos_y(module_accessor)).is_none()
    {
        trace!("p{} cheese: no floor at {:.1}", entry_id, x);
        return;
    }

    // when queue full
    let queue = CHEESE_QUEUES[entry_id];
    if queue.iter().all(|&battle_object_id| battle_object_id != 0) {
        CHEESE_EXPIRING_IDS[entry_id] = queue[0];
        remove_cheese_from_queue(entry_id, queue[0]);
    }
    spawn_prop(module_accessor, PROP_KIND_CHEESE, 0, 0);
}

pub unsafe fn remove_cheese_from_queue(entry_id: usize, battle_object_id: u32) {
    let queue = &mut CHEESE_QUEUES[entry_id];
    let Some(queue_index) = queue.iter().position(|&queued_id| queued_id == battle_object_id) else {
        return;
    };
    for slot_index in queue_index..CHEESE_MAX_COUNT - 1 {
        queue[slot_index] = queue[slot_index + 1];
    }
    queue[CHEESE_MAX_COUNT - 1] = 0;
}


// food
pub unsafe fn is_food_out(entry_id: usize, slot: usize) -> bool {
    let battle_object_id = FOOD_SLOTS[entry_id][slot];
    if battle_object_id != 0 && !app::sv_battle_object::is_active(battle_object_id) {
        FOOD_SLOTS[entry_id][slot] = 0;
    }
    FOOD_SLOTS[entry_id][slot] != 0
}

pub unsafe fn remove_food_from_slots(battle_object_id: u32) {
    for entry_id in 0..MAX_PLAYERS {
        for slot in 0..FOOD_SLOT_COUNT {
            if FOOD_SLOTS[entry_id][slot] == battle_object_id {
                FOOD_SLOTS[entry_id][slot] = 0;
            }
        }
    }
}

pub unsafe fn throw_food(module_accessor: Boma, slot: usize, pair_index: i32) -> bool {
    let entry_id = entry(module_accessor);
    let roll = app::sv_math::rand(get_hash40("fighter"), 100);
    let is_shake = roll < SHAKE_CHANCE_PERCENT;
    trace!("p{} down B roll {} -> {}", entry_id, roll, if is_shake { "shake" } else { "apple" });

    let (prop_kind, food_mode) = if is_shake { (PROP_KIND_SHAKE, FOOD_MODE_SHAKE) } else { (PROP_KIND_APPLE, FOOD_MODE_APPLE) };
    FOOD_PENDING_SLOTS[entry_id] = slot;
    spawn_prop(module_accessor, prop_kind, food_mode, pair_index);
    is_shake
}

pub unsafe fn spawn_food(module_accessor: Boma) -> Option<bool> {
    let entry_id = entry(module_accessor);
    if is_food_out(entry_id, 0) {
        trace("down B: tap item still out, none thrown");
        return None;
    }
    Some(throw_food(module_accessor, 0, 0))
}

pub unsafe fn spawn_food_pair(module_accessor: Boma) -> Option<bool> {
    let entry_id = entry(module_accessor);
    if is_food_out(entry_id, 1) || is_food_out(entry_id, 2) {
        trace("down B: EX pair still out, none thrown");
        return None;
    }
    let is_first_shake = throw_food(module_accessor, 1, 0);
    let is_second_shake = throw_food(module_accessor, 2, 1);
    Some(is_first_shake || is_second_shake)
}


// victory props
pub unsafe fn set_victory_prop_visibility(module_accessor: Boma) {
    // bench
    let motion_kind = MotionModule::motion_kind(module_accessor);
    let is_bench_visible = motion_kind == get_hash40("win_3") || motion_kind == get_hash40("win_3_wait");
    for name in BENCH_MESHES {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(name), is_bench_visible);
    }

    // book
    let is_win1_start = motion_kind == get_hash40("win_1");
    let is_win1_wait = motion_kind == get_hash40("win_1_wait");

    let is_book_visible = is_win1_start
        || is_win1_wait
        || (HELD_BOOK_FLAGS[entry(module_accessor)] && !MotionModule::is_flip(module_accessor));
    for name in WIN1_BOOK_MESHES {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(name), is_book_visible);
    }

    // donald girl
    let pose = if is_win1_start {
        get_win1_girl_pose(MotionModule::frame(module_accessor))
    } else if is_win1_wait {
        get_win1_girl_pose(WIN1_LENGTH_FRAMES + MotionModule::frame(module_accessor))
    } else {
        -1
    };
    for (mesh_index, name) in WIN1_GIRL_MESHES.iter().enumerate() {
        ModelModule::set_mesh_visibility(
            module_accessor,
            Hash40::new(name),
            (mesh_index / WIN1_GIRL_MATERIAL_COUNT) as i32 == pose,
        );
    }
}

pub fn get_win1_girl_pose(timeline_frame: f32) -> i32 {
    let clap_start = 73.0;
    if timeline_frame < 18.0 {
        return -1;
    }
    if timeline_frame < 51.0 {
        return 0;
    }
    if timeline_frame < 56.0 {
        return 1;
    }
    if timeline_frame < clap_start {
        return 2;
    }

    // clap
    let phase = ((timeline_frame - clap_start) / 13.5).rem_euclid(1.0);
    let clap_blend = 0.5 - 0.5 * (core::f32::consts::TAU * phase).cos();
    3 + (3.0 * clap_blend).round() as i32
}