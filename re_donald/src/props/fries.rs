use super::*;


pub const FRIES_LIFETIME_FRAMES: i32 = 60;

pub const FRIES_ARC_POINTS: [(f32, f32); 8] =
    [(18.2, 10.0), (16.9, 12.8), (15.2, 15.2), (13.4, 17.4), (11.6, 19.3), (9.7, 20.0), (8.0, 20.2), (6.8, 20.3)];

// fries clumps
pub const FRIES_CLUMP_COUNT: i32 = 16;
pub const FRIES_CRACK_FRAMES: i32 = 6;
pub const FRIES_BREAK_FRAMES: i32 = 14;
pub const FRIES_GROUP_SIZE: i32 = 4;
pub const FRIES_GROUP_COUNT: usize = (FRIES_CLUMP_COUNT / FRIES_GROUP_SIZE) as usize;
pub static mut FRIES_LEAD_IDS: [[u32; FRIES_GROUP_COUNT]; MAX_PLAYERS] = [[0; FRIES_GROUP_COUNT]; MAX_PLAYERS];

// fries drop
pub const FRIES_MODE_NORMAL: i32 = 0;
pub const FRIES_MODE_DROPPING: i32 = 1;
pub const FRIES_DROP_GRAVITY: f32 = 0.3;
pub const FRIES_DROP_MAX_FRAMES: i32 = 12;

// ===========================================================================================================

// fries group state
#[derive(Clone, Copy)]
pub struct FriesGroup {
    pub battle_object_id: u32,
    pub group_index: i32,
    pub born_ages: [i32; FRIES_GROUP_SIZE as usize],
    pub break_timers: [i32; FRIES_GROUP_SIZE as usize],
    pub has_hitbox: [bool; FRIES_GROUP_SIZE as usize],
    pub is_dropping: bool,
}

pub const EMPTY_FRIES_GROUP: FriesGroup = FriesGroup {
    battle_object_id: 0,
    group_index: -1,
    born_ages: [-1; FRIES_GROUP_SIZE as usize],
    break_timers: [-1; FRIES_GROUP_SIZE as usize],
    has_hitbox: [false; FRIES_GROUP_SIZE as usize],
    is_dropping: false,
};

pub static mut FRIES_GROUPS: [FriesGroup; PROP_STATE_SLOTS] = [EMPTY_FRIES_GROUP; PROP_STATE_SLOTS];

pub unsafe fn get_fries_group(module_accessor: Boma) -> &'static mut FriesGroup {
    let battle_object_id = (*module_accessor).battle_object_id;
    let fries_group = &mut FRIES_GROUPS[kind_slot(battle_object_id)];
    if fries_group.battle_object_id != battle_object_id {
        *fries_group = FriesGroup { battle_object_id, ..EMPTY_FRIES_GROUP };
    }
    fries_group
}


// fries meshes
pub fn get_clump_stage(fries_group: &FriesGroup, clump_index: usize) -> i32 {
    if fries_group.born_ages[clump_index] < 0 {
        return -1;
    }
    if fries_group.is_dropping {
        return 2;
    }
    match fries_group.break_timers[clump_index] {
        break_timer if break_timer < 0 => 0,
        break_timer if break_timer < FRIES_CRACK_FRAMES => 1,
        break_timer if break_timer < FRIES_BREAK_FRAMES => 2,
        _ => -1,
    }
}

pub unsafe fn set_fries_meshes(module_accessor: Boma, fries_group: &FriesGroup) {
    let group_index = fries_group.group_index.max(0) as usize;
    for clump_index in 0..FRIES_GROUP_SIZE as usize {
        if fries_group.group_index < 0 && clump_index > 0 {
            break;
        }
        let stage = get_clump_stage(fries_group, clump_index);
        for (stage_index, mesh_name) in FRIES_GROUP_MESHES[group_index][clump_index].iter().enumerate() {
            if !mesh_name.is_empty() {
                ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), stage_index as i32 == stage);
            }
        }
    }
}


// fries hits
pub fn is_final_clump(clump_index: i32) -> bool {
    clump_index >= FRIES_CLUMP_COUNT - 1
}

pub unsafe fn get_fries_hit(clump_index: i32) -> Hit {
    if is_final_clump(clump_index) {
        Hit::food(6.0, 50, 80, 60).lag(1.3)
    } else {
        Hit::food(1.2, 361, 100, 0).link().rehit(8).lag(0.8)
    }
}


// status scripts
pub unsafe extern "C" fn fries_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let battle_object_id = (*module_accessor).battle_object_id;
    trace!("init fries {:#x} status {}", battle_object_id, StatusModule::status_kind(module_accessor));
    let (_, clump_index) = get_spawn_info(module_accessor);

    let last_arc_index = FRIES_ARC_POINTS.len() - 1;
    let arc_index = ((clump_index / 2).max(0) as usize).min(last_arc_index);
    let point = FRIES_ARC_POINTS[arc_index];
    let previous_point = FRIES_ARC_POINTS[arc_index.saturating_sub(1)];
    let next_point = FRIES_ARC_POINTS[(arc_index + 1).min(last_arc_index)];
    let tangent_x = next_point.0 - previous_point.0;
    let tangent_y = next_point.1 - previous_point.1;
    let length = (tangent_x * tangent_x + tangent_y * tangent_y).sqrt().max(1e-3);
    let side = if clump_index % 2 == 0 { 1.0 } else { -1.0 };
    place_at_owner(module_accessor, point.0 + side * tangent_y / length, point.1 - side * tangent_x / length);

    let state = reset_prop_state(module_accessor);
    let arc_progress = arc_index as f32 / last_arc_index as f32;
    state.vel_x = 0.1 * MK * PostureModule::lr(module_accessor);
    state.vel_y = 0.2 * MK * arc_progress;
    state.lifetime = FRIES_LIFETIME_FRAMES;
    state.k = clump_index;

    let owner = get_owner(module_accessor);
    let entry_id = entry(owner);
    state.generation = FRIES_GENERATIONS[entry_id];

    // group
    let fries_group = get_fries_group(module_accessor);
    *fries_group = FriesGroup { battle_object_id, ..EMPTY_FRIES_GROUP };
    fries_group.group_index = if !is_final_clump(clump_index) && clump_index % FRIES_GROUP_SIZE == 0 {
        clump_index / FRIES_GROUP_SIZE
    } else {
        -1
    };
    fries_group.born_ages[0] = 0;
    if fries_group.group_index >= 0 {
        FRIES_LEAD_IDS[entry_id][fries_group.group_index as usize] = battle_object_id;
    }

    // meshes
    for mesh_name in PROP_MESHES[PROP_KIND_FRIES as usize].iter() {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), false);
    }
    set_fries_meshes(module_accessor, fries_group);
    ModelModule::set_visibility(module_accessor, true);
    0.into()
}

pub unsafe extern "C" fn fries_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let clump_index = get_prop_state(module_accessor).k;
    let fries_group = get_fries_group(module_accessor);

    if fries_group.group_index >= 0 {
        AttackModule::set_overlap_hit(module_accessor, true);
    }
    set_prop_hitbox(weapon, get_fries_hit(clump_index).sound_small(), 2.2, 0.0);
    fries_group.has_hitbox[0] = true;
    weapon.fastshift(L2CValue::Ptr(fries_status_loop as *const () as _))
}

pub unsafe extern "C" fn fries_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.age += 1;

    // dropping
    if state.mode == FRIES_MODE_DROPPING {
        state.boom_timer += 1;
        if state.settled_at > 0 {
            if state.boom_timer - state.settled_at >= 4 || state.boom_timer >= FRIES_DROP_MAX_FRAMES {
                return remove_prop(weapon);
            }
            return 0.into();
        }
        if state.boom_timer >= FRIES_DROP_MAX_FRAMES {
            return remove_prop(weapon);
        }
        state.vel_y = (state.vel_y - FRIES_DROP_GRAVITY).max(-2.5);
        if move_with_collision(module_accessor, state.vel_x, state.vel_y).is_some() && state.vel_y < 0.0 {
            state.settled_at = state.boom_timer.max(1);
        }
        return 0.into();
    }

    // new forward tilt behavior
    let owner = get_owner(module_accessor);
    if !owner.is_null() && state.generation != FRIES_GENERATIONS[entry(owner)] {
        AttackModule::clear_all(module_accessor);
        let fries_group = get_fries_group(module_accessor);
        fries_group.is_dropping = true;
        set_fries_meshes(module_accessor, fries_group);
        state.mode = FRIES_MODE_DROPPING;
        state.boom_timer = 0;
        state.settled_at = 0;
        state.vel_x *= 0.5;
        state.vel_y = 0.3;
        return 0.into();
    }
    let is_new_hit = check_new_hit(module_accessor, state);
    #[cfg(feature = "trace")]
    if is_new_hit {
        trace!("fries g{} k{} hit (hit {})", get_fries_group(module_accessor).group_index, state.k, state.hit_count);
    }

    // clumps
    let fries_group = get_fries_group(module_accessor);
    let mut is_mesh_changed = false;
    let mut clumps_left = 0;
    for clump_index in 0..FRIES_GROUP_SIZE as usize {
        if fries_group.born_ages[clump_index] < 0 {
            continue;
        }
        if fries_group.break_timers[clump_index] < 0 {
            if !fries_group.has_hitbox[clump_index] {
                let (offset_z, offset_y) = FRIES_GROUP_OFS[fries_group.group_index.max(0) as usize][clump_index];
                let hit_data = get_fries_hit(state.k).sound_small();
                let agent: &mut L2CAgentBase = weapon;
                set_prop_hitbox_at(agent, clump_index as u64, hit_data, 2.2, offset_y, offset_z);
                fries_group.has_hitbox[clump_index] = true;
                is_mesh_changed = true;
            }

            let clump_age = state.age - fries_group.born_ages[clump_index];
            if clump_age >= state.lifetime || (is_new_hit && is_final_clump(state.k)) {
                trace!(
                    "fries g{} k{} clump {} breaks: age {} of {}, hit {}",
                    fries_group.group_index,
                    state.k,
                    clump_index,
                    clump_age,
                    state.lifetime,
                    is_new_hit
                );
                AttackModule::clear(module_accessor, clump_index as i32, false);
                fries_group.break_timers[clump_index] = 0;
                if state.boom_timer < 0 {
                    state.boom_timer = 0;
                    state.vel_y = 0.0;
                }
                is_mesh_changed = true;
            }
        } else if fries_group.break_timers[clump_index] < FRIES_BREAK_FRAMES {
            fries_group.break_timers[clump_index] += 1;
            if fries_group.break_timers[clump_index] == FRIES_CRACK_FRAMES
                || fries_group.break_timers[clump_index] == FRIES_BREAK_FRAMES
            {
                is_mesh_changed = true;
            }
        }
        if fries_group.break_timers[clump_index] < FRIES_BREAK_FRAMES {
            clumps_left += 1;
        }
    }
    if is_mesh_changed {
        set_fries_meshes(module_accessor, fries_group);
    }

    if clumps_left == 0 {
        return remove_prop(weapon);
    }

    // fall
    if state.boom_timer >= 0 {
        state.vel_y -= 0.06;
        let x = PostureModule::pos_x(module_accessor) + state.vel_x;
        let y = PostureModule::pos_y(module_accessor) + state.vel_y;
        let z = PostureModule::pos_z(module_accessor);
        PostureModule::set_pos(module_accessor, &Vector3f { x, y, z });
        return 0.into();
    }

    // drift
    move_with_collision(module_accessor, state.vel_x, state.vel_y);
    0.into()
}