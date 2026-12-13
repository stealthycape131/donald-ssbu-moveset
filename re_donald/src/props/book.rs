use super::*;


// magazine o menú
pub const MAGAZINE_MOTIONS: &[&str] = &["appeal_lw_l", "appeal_lw_r"];

pub const MAGAZINE_HELD_MESHES: [&str; 4] = ["magcovershape", "maginsideshape", "magpageshape", "magcoverdarkshape"];

pub const MAGAZINE_LYING_MESHES: [&str; 4] =
    ["magcoverlieshape", "maginsidelieshape", "magpagelieshape", "magcoverdarklieshape"];

pub const MAGAZINE_MIRRORED_MESHES: [&str; 4] =
    ["magcovermirshape", "maginsidemirshape", "magpagemirshape", "magcoverdarkmirshape"];

pub const MAGAZINE_MODE_DROPPED: i32 = 1;
pub const MAGAZINE_LIE_FRAMES: i32 = 90;
pub const MAGAZINE_MAX_FRAMES: i32 = 400;
pub const MAGAZINE_FALL_GRAVITY: f32 = 0.12;

// donald girl
pub const GIRL_MESHES: [&str; 6] =
    ["girlskinshape", "girlhairshape", "girlshirtshape", "girlpantsshape", "girlfaceshape", "girlnoseshape"];

pub const GIRL_MODE_DIVE: i32 = 7;
pub const GIRL_MODE_LAND: i32 = GIRL_MODE_DIVE + 1;
pub const GIRL_MODE_LEAVE: i32 = GIRL_MODE_DIVE + 2;
pub const GIRL_START_DISTANCE: f32 = 400.0 * MK;
pub const GIRL_START_HEIGHT: f32 = 85.0 * MK;
pub const GIRL_DIVE_SPEED: f32 = 12.0 * MK;
pub const GIRL_DIVE_GRAVITY: f32 = 1.0 * MK;
pub const GIRL_DIVE_HIT_FRAME: i32 = 18;
pub const GIRL_DIVE_MAX_FRAMES: i32 = 150;
pub const GIRL_POSE_FRAMES: i32 = 65;
pub const GIRL_LEAVE_SPEED: f32 = 14.0 * MK;
pub const GIRL_LEAVE_GRAVITY: f32 = 0.45 * MK;
pub const GIRL_LEAVE_FRAMES: i32 = 70;
pub const GIRL_COOLDOWN_FRAMES: i32 = 180;
pub static mut GIRL_IDS: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub static mut GIRL_COOLDOWNS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];

// donald girl rush
pub const GIRL_SPAWN_RUSH: i32 = 8;
pub const GIRL_MODE_RUSH_START: i32 = GIRL_MODE_DIVE + 3;
pub const GIRL_MODE_RUSH_LOOP: i32 = GIRL_MODE_DIVE + 4;
pub const GIRL_MODE_RUSH_END: i32 = GIRL_MODE_DIVE + 5;
pub const GIRL_RUSH_BACK_DISTANCE: f32 = 30.0;
pub const GIRL_RUSH_SPEED: f32 = 3.0 * MK;
pub const GIRL_RUSH_START_FRAMES: i32 = 26;
pub const GIRL_RUSH_FRAMES: i32 = 180;
pub const GIRL_RUSH_REHIT_FRAMES: i32 = 4;
pub const GIRL_RUSH_END_FRAMES: i32 = 40;
pub const GIRL_RUSH_LAST_HIT_FRAME: i32 = 5;
pub const GIRL_RUSH_LAST_HIT_FRAMES: i32 = 6;

// donald girl push
pub const GIRL_SPAWN_PUSH: i32 = 9;
pub const GIRL_MODE_PUSH: i32 = GIRL_MODE_DIVE + 6;
pub static mut GIRL_PUSH_POSITIONS: [Option<(f32, f32)>; MAX_PLAYERS] = [None; MAX_PLAYERS];

// ===========================================================================================================

// magazine
pub unsafe fn set_magazine_meshes(module_accessor: Boma) {
    for mesh_name in MAGAZINE_HELD_MESHES.iter().chain(MAGAZINE_MIRRORED_MESHES.iter()) {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), false);
    }
    for mesh_name in MAGAZINE_LYING_MESHES {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), true);
    }
    for mesh_name in GIRL_MESHES {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), false);
    }
}

pub unsafe extern "C" fn magazine_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let battle_object_id = (*module_accessor).battle_object_id;
    trace!("init magazine {:#x}", battle_object_id);
    reset_prop_state(module_accessor);

    // donald girl
    let owner = get_owner(module_accessor);
    let entry_id = entry(owner);
    let (spawn_mode, _) = get_spawn_info(module_accessor);
    if spawn_mode == GIRL_MODE_DIVE {
        girl_init(module_accessor, owner);
        return 0.into();
    }
    if spawn_mode == GIRL_SPAWN_RUSH {
        girl_rush_init(module_accessor, owner);
        return 0.into();
    }
    if spawn_mode == GIRL_SPAWN_PUSH {
        girl_push_init(module_accessor, owner);
        return 0.into();
    }

    if GIRL_IDS[entry_id] == battle_object_id {
        set_girl_gone(entry_id);
    }
    place_at_owner(module_accessor, 0.0, 10.0);

    // dropped book
    let drop_position = if spawn_mode == MAGAZINE_SPAWN_DROPPED { MAGAZINE_DROP_POSITIONS[entry_id] } else { None };
    let Some((x, y)) = drop_position else {
        ModelModule::set_visibility(module_accessor, false);
        return 0.into();
    };

    let state = get_prop_state(module_accessor);
    state.mode = MAGAZINE_MODE_DROPPED;
    state.vel_y = 0.8;
    state.gravity = MAGAZINE_FALL_GRAVITY;
    ModelModule::set_visibility(module_accessor, true);
    set_magazine_meshes(module_accessor);
    PostureModule::set_rot(module_accessor, &Vector3f { x: 0.0, y: 0.0, z: 0.0 }, 0);
    PostureModule::set_pos(module_accessor, &Vector3f { x, y: y - 1.5, z: PostureModule::pos_z(owner) });
    trace!("magazine dropped at {:.1},{:.1}", x, y);
    0.into()
}

pub unsafe extern "C" fn magazine_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let mode = get_prop_state(weapon.module_accessor).mode;
    if mode >= GIRL_MODE_DIVE || mode == MAGAZINE_MODE_DROPPED {
        return weapon.fastshift(L2CValue::Ptr(magazine_status_loop as *const () as _));
    }
    remove_prop(weapon)
}

pub unsafe extern "C" fn magazine_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    if state.mode >= GIRL_MODE_DIVE {
        return girl_status_loop(weapon);
    }

    // dropped book behavior
    if state.mode == MAGAZINE_MODE_DROPPED {
        state.age += 1;
        if state.gravity != 0.0 {
            state.vel_y = (state.vel_y - state.gravity).max(-2.5);
            if move_with_collision(module_accessor, 0.0, state.vel_y).is_some() && state.vel_y <= 0.0 {
                state.gravity = 0.0;
                state.vel_y = 0.0;
                state.settled_at = state.age.max(1);
            }
        }

        if (state.settled_at > 0 && state.age - state.settled_at >= MAGAZINE_LIE_FRAMES) || state.age > MAGAZINE_MAX_FRAMES {
            return remove_prop(weapon);
        }
        return 0.into();
    }
    remove_prop(weapon)
}


// donald girl
pub unsafe fn update_girl_cooldown(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    if GIRL_IDS[entry_id] != 0 && !app::sv_battle_object::is_active(GIRL_IDS[entry_id]) {
        set_girl_gone(entry_id);
    }
    if GIRL_IDS[entry_id] == 0 && GIRL_COOLDOWNS[entry_id] > 0 {
        GIRL_COOLDOWNS[entry_id] -= 1;
    }
}

pub unsafe fn reset_girl_state(entry_id: usize) {
    GIRL_IDS[entry_id] = 0;
    GIRL_COOLDOWNS[entry_id] = 0;
}

pub unsafe fn set_girl_gone(entry_id: usize) {
    GIRL_IDS[entry_id] = 0;
    GIRL_COOLDOWNS[entry_id] = GIRL_COOLDOWN_FRAMES;
}

pub unsafe fn summon_girl(module_accessor: Boma) {
    let entry_id = entry(module_accessor);
    if GIRL_IDS[entry_id] != 0 || GIRL_COOLDOWNS[entry_id] > 0 {
        trace!("p{} girl: busy (id {:#x} cd {})", entry_id, GIRL_IDS[entry_id], GIRL_COOLDOWNS[entry_id]);
        return;
    }
    spawn_prop(module_accessor, PROP_KIND_MAGAZINE, GIRL_MODE_DIVE, 0);
}

pub unsafe fn summon_girl_rush(module_accessor: Boma) {
    spawn_prop(module_accessor, PROP_KIND_MAGAZINE, GIRL_SPAWN_RUSH, 0);
}

pub unsafe fn is_girl_rushing(module_accessor: Boma) -> bool {
    let battle_object_id = GIRL_IDS[entry(module_accessor)];
    if battle_object_id == 0 || !app::sv_battle_object::is_active(battle_object_id) {
        return false;
    }
    let girl_accessor = app::sv_battle_object::module_accessor(battle_object_id);
    if girl_accessor.is_null() {
        return false;
    }
    (GIRL_MODE_RUSH_START..=GIRL_MODE_RUSH_END).contains(&get_prop_state(girl_accessor).mode)
}

pub unsafe fn summon_girl_push(module_accessor: Boma) -> bool {
    let entry_id = entry(module_accessor);
    if GIRL_IDS[entry_id] != 0 {
        trace!("p{} girl push: busy (id {:#x})", entry_id, GIRL_IDS[entry_id]);
        return false;
    }
    spawn_prop(module_accessor, PROP_KIND_MAGAZINE, GIRL_SPAWN_PUSH, 0);
    GIRL_IDS[entry_id] != 0
}


// donald girl scripts
pub unsafe fn girl_init(module_accessor: Boma, owner: Boma) {
    let state = get_prop_state(module_accessor);
    let entry_id = entry(owner);
    GIRL_IDS[entry_id] = (*module_accessor).battle_object_id;

    // this checks the nearest opponent, facing ronald
    let owner_x = PostureModule::pos_x(owner);
    let owner_y = PostureModule::pos_y(owner);
    let (target_x, target_y) = match crate::ronald::systems::pinch::find_nearest_opponent(owner) {
        Some(opponent) => (PostureModule::pos_x(opponent), PostureModule::pos_y(opponent)),
        None => (owner_x + 30.0 * PostureModule::lr(owner), owner_y),
    };

    let side = if (target_x - owner_x).abs() > 0.5 { (target_x - owner_x).signum() } else { PostureModule::lr(owner) };
    let start_x = target_x + side * GIRL_START_DISTANCE;
    let start_y = target_y + GIRL_START_HEIGHT;
    PostureModule::set_lr(module_accessor, -side);
    PostureModule::update_rot_y_lr(module_accessor);
    PostureModule::set_pos(module_accessor, &Vector3f { x: start_x, y: start_y, z: PostureModule::pos_z(owner) });

    // dive
    state.mode = GIRL_MODE_DIVE;
    state.vel_x = -side * GIRL_DIVE_SPEED;
    state.vel_y = GIRL_DIVE_SPEED;
    state.gravity = GIRL_DIVE_GRAVITY;
    state.lifetime = (target_y - 40.0) as i32;
    show_girl_meshes(module_accessor);
    play_girl_motion(module_accessor, "girl_dive");
    trace!("girl in at {:.1},{:.1} (target {:.1},{:.1}, side {})", start_x, start_y, target_x, target_y, side);
}

pub unsafe fn girl_rush_init(module_accessor: Boma, owner: Boma) {
    let state = get_prop_state(module_accessor);
    GIRL_IDS[entry(owner)] = (*module_accessor).battle_object_id;
    let lr = PostureModule::lr(owner);
    let x = PostureModule::pos_x(owner) - lr * GIRL_RUSH_BACK_DISTANCE;
    let y = PostureModule::pos_y(owner);
    let z = PostureModule::pos_z(owner);
    PostureModule::set_lr(module_accessor, lr);
    PostureModule::update_rot_y_lr(module_accessor);
    PostureModule::set_pos(module_accessor, &Vector3f { x, y, z });
    state.mode = GIRL_MODE_RUSH_START;
    state.vel_x = lr * GIRL_RUSH_SPEED;
    show_girl_meshes(module_accessor);
    play_girl_motion(module_accessor, "girl_rush_st");
    trace!("girl rush in at {:.1}", x);
}

pub unsafe fn girl_push_init(module_accessor: Boma, owner: Boma) {
    let state = get_prop_state(module_accessor);
    let entry_id = entry(owner);
    GIRL_IDS[entry_id] = (*module_accessor).battle_object_id;
    let lr = PostureModule::lr(owner);
    PostureModule::set_lr(module_accessor, -lr);
    PostureModule::update_rot_y_lr(module_accessor);
    let (x, y) =
        GIRL_PUSH_POSITIONS[entry_id].unwrap_or((PostureModule::pos_x(owner) + lr * 60.0, PostureModule::pos_y(owner)));
    PostureModule::set_pos(module_accessor, &Vector3f { x, y, z: PostureModule::pos_z(owner) });
    state.mode = GIRL_MODE_PUSH;
    state.vel_x = -lr;

    // fix
    show_girl_meshes(module_accessor);
    play_girl_motion(module_accessor, "girl_push");
    trace!("girl push in at {:.1},{:.1}", x, y);
}

pub unsafe fn show_girl_meshes(module_accessor: Boma) {
    ModelModule::set_visibility(module_accessor, true);
    for mesh_name in MAGAZINE_HELD_MESHES
        .iter()
        .chain(MAGAZINE_LYING_MESHES.iter())
        .chain(MAGAZINE_MIRRORED_MESHES.iter())
    {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), false);
    }
    for mesh_name in GIRL_MESHES {
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), true);
    }
}

pub unsafe fn play_girl_motion(module_accessor: Boma, name: &str) {
    MotionModule::change_motion(module_accessor, Hash40::new(name), 0.0, 1.0, false, 0.0, false, false);
}

pub unsafe fn start_girl_leave(module_accessor: Boma, state: &mut PropState) {
    state.mode = GIRL_MODE_LEAVE;
    state.k = 0;
    state.vel_x = -state.vel_x.signum() * GIRL_LEAVE_SPEED;
    state.vel_y = GIRL_LEAVE_SPEED;
    state.gravity = GIRL_LEAVE_GRAVITY;
    play_girl_motion(module_accessor, "girl_leave");
}

pub unsafe fn remove_girl(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let owner = get_owner(module_accessor);
    if !owner.is_null() && GIRL_IDS[entry(owner)] == (*module_accessor).battle_object_id {
        set_girl_gone(entry(owner));
    }
    remove_prop(weapon)
}

pub unsafe fn girl_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.age += 1;
    if state.mode == GIRL_MODE_PUSH {
        girl_push_status_loop(module_accessor);
        return 0.into();
    }
    if state.mode >= GIRL_MODE_RUSH_START {
        return girl_rush_status_loop(weapon);
    }
    match state.mode {
        GIRL_MODE_DIVE => {
            // heel drop
            if state.age == GIRL_DIVE_HIT_FRAME {
                let owner = get_owner(module_accessor);
                let mut hit_data = Hit::kick(10.5, 276, 100, 156).lag(1.2).sound_large();
                if !owner.is_null() {
                    hit_data.dmg *= crate::ronald::systems::pinch::mul(owner);
                }
                let agent: &mut L2CAgentBase = weapon;
                atk(agent, 0, "top", hit_data, 4.9, [0.0, 5.8, 12.2], Some([0.0, 8.3, 12.2]));
            }
            if state.age > GIRL_DIVE_HIT_FRAME && did_hit_anything(module_accessor, state) {
                AttackModule::clear_all(module_accessor);
            }

            // landing
            state.vel_y -= state.gravity;
            let has_landed =
                move_with_collision(module_accessor, state.vel_x, state.vel_y).is_some() && state.vel_y <= 0.0;
            if has_landed {
                AttackModule::clear_all(module_accessor);
                state.mode = GIRL_MODE_LAND;
                state.k = 0;
                play_girl_motion(module_accessor, "girl_land");
                return 0.into();
            }

            // girl removal to avoid her getting stuck
            let x = PostureModule::pos_x(module_accessor);
            let y = PostureModule::pos_y(module_accessor);
            let is_below = y < state.lifetime as f32
                && state.vel_y < 0.0
                && find_floor_below(module_accessor, x, y, 300.0).is_none();
            if state.age >= GIRL_DIVE_MAX_FRAMES || is_below {
                trace!("girl gone in the air (age {}, y {:.1})", state.age, y);
                return remove_girl(weapon);
            }
        }
        GIRL_MODE_LAND => {
            state.k += 1;
            if state.k >= GIRL_POSE_FRAMES {
                start_girl_leave(module_accessor, state);
            }
        }
        _ => {
            // jumping away
            state.k += 1;
            state.vel_y -= state.gravity;
            let x = PostureModule::pos_x(module_accessor) + state.vel_x;
            let y = PostureModule::pos_y(module_accessor) + state.vel_y;
            let z = PostureModule::pos_z(module_accessor);
            PostureModule::set_pos(module_accessor, &Vector3f { x, y, z });
            if state.k >= GIRL_LEAVE_FRAMES {
                return remove_girl(weapon);
            }
        }
    }
    0.into()
}

pub unsafe fn girl_rush_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.k += 1;
    let x = PostureModule::pos_x(module_accessor);
    let y = PostureModule::pos_y(module_accessor);
    let z = PostureModule::pos_z(module_accessor);

    let owner = get_owner(module_accessor);
    let damage_multiplier = if owner.is_null() { 1.0 } else { crate::ronald::systems::pinch::mul(owner) };
    match state.mode {
        GIRL_MODE_RUSH_START => {
            // punch loop
            PostureModule::set_pos(module_accessor, &Vector3f { x: x + state.vel_x, y, z });
            if state.k >= GIRL_RUSH_START_FRAMES {
                state.mode = GIRL_MODE_RUSH_LOOP;
                state.k = 0;
                play_girl_motion(module_accessor, "girl_rush_lp");
                if !owner.is_null() {
                    play_sound_on_accessor(owner, crate::hooks::SOUND_GIRL_RUSH);
                }
                let mut hit_data = Hit::punch(1.0, 361, 100, 0).link().rehit(GIRL_RUSH_REHIT_FRAMES).lag(0.6);
                hit_data.dmg *= damage_multiplier;
                let agent: &mut L2CAgentBase = weapon;
                atk(agent, 0, "top", hit_data, 5.0, [0.0, 10.0, 4.0], Some([0.0, 14.0, 13.0]));
            }
        }
        GIRL_MODE_RUSH_LOOP => {
            // punching while walking
            PostureModule::set_pos(module_accessor, &Vector3f { x: x + state.vel_x, y, z });
            if state.k >= GIRL_RUSH_FRAMES {
                AttackModule::clear_all(module_accessor);
                state.mode = GIRL_MODE_RUSH_END;
                state.k = 0;
                play_girl_motion(module_accessor, "girl_rush_ed");
            }
        }
        _ => {
            // last punch into jump away
            if state.k == GIRL_RUSH_LAST_HIT_FRAME {
                let mut hit_data = Hit::punch(8.0, 45, 95, 70).lag(1.5).sound_large();
                hit_data.dmg *= damage_multiplier;
                if !owner.is_null() {
                    play_sound_on_accessor(owner, crate::hooks::SOUND_GIRL_FINISH);
                }
                let agent: &mut L2CAgentBase = weapon;
                atk(agent, 0, "top", hit_data, 6.5, [0.0, 10.0, 4.0], Some([0.0, 14.0, 14.0]));
            }
            if state.k == GIRL_RUSH_LAST_HIT_FRAME + GIRL_RUSH_LAST_HIT_FRAMES {
                AttackModule::clear_all(module_accessor);
            }
            if state.k >= GIRL_RUSH_END_FRAMES {
                start_girl_leave(module_accessor, state);
            }
        }
    }
    0.into()
}

pub unsafe fn girl_push_status_loop(module_accessor: Boma) {
    let state = get_prop_state(module_accessor);
    let owner = get_owner(module_accessor);
    let push_position = if owner.is_null() { None } else { GIRL_PUSH_POSITIONS[entry(owner)] };
    match push_position {
        Some((x, y)) => PostureModule::set_pos(
            module_accessor,
            &Vector3f { x, y, z: PostureModule::pos_z(module_accessor) },
        ),
        None => start_girl_leave(module_accessor, state),
    }
}