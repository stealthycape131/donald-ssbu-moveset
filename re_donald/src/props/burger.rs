use super::*;


// donaldu magic
pub const RAY_BALL_SCALES: [f32; 3] = [0.3, 0.55, 1.0];
pub const RAY_BEAM_FRAME: i32 = 3;
pub const RAY_LIFETIME_FRAMES: i32 = 17;
pub const RAY_BEAM_LENGTH: f32 = 138.0;
pub const RAY_BEAM_RADIUS: f32 = 3.0;
pub const RAY_FINGERTIP_BONES: [&str; 2] = ["fingerl23", "fingerr23"];
pub const RAY_BALL_MESH: usize = 7;
pub const RAY_BEAM_MESH: usize = 8;

// =========================================================================================================

// burger status scripts
pub unsafe extern "C" fn burger_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let battle_object_id = (*module_accessor).battle_object_id;
    trace!("init burger {:#x} status {}", battle_object_id, StatusModule::status_kind(module_accessor));
    let (mode, burger_index) = get_spawn_info(module_accessor);
    let state = reset_prop_state(module_accessor);
    state.mode = mode;
    state.k = burger_index;

    let owner = get_owner(module_accessor);
    let entry_id = entry(owner);
    for part_id in BIG_PART_IDS[entry_id].iter_mut() {
        if *part_id == battle_object_id {
            *part_id = 0;
        }
    }

    if mode == BURGER_MODE_RAY {
        state.k = get_ray_hand(owner);
        set_ray_meshes(module_accessor, true, false);
        ModelModule::set_scale(module_accessor, RAY_BALL_SCALES[0]);
        place_ray_at_hand(module_accessor, state.k);
        ModelModule::set_visibility(module_accessor, true);
        return 0.into();
    }

    if mode == BURGER_MODE_BIG {
        let part_index = clamp_index(burger_index, BIG_PART_NAMES.len());
        trace!("init {} {:#x}", BIG_PART_NAMES[part_index], battle_object_id);
        BIG_PART_IDS[entry_id][part_index] = battle_object_id;
        set_burger_mesh(module_accessor, part_index as i32);
        let scale = if part_index < 4 { crate::ronald::final_smash::BIG_PART_SCALE } else { 1.0 };
        ModelModule::set_scale(module_accessor, scale);
        let is_placed = place_big_part(module_accessor, part_index);
        ModelModule::set_visibility(module_accessor, is_placed);
        return 0.into();
    }

    // hamburger
    set_burger_mesh(module_accessor, -1);
    match mode {
        BURGER_MODE_STRAIGHT => {
            let height = BURGER_STRAIGHT_HEIGHTS[clamp_index(burger_index, BURGER_STRAIGHT_HEIGHTS.len())];
            place_at_owner(module_accessor, 60.0 * MK, height * MK);
            state.vel_x = 18.0 * MK;
            state.lifetime = 220;
        }

        BURGER_MODE_FAN => {
            let fan_index = clamp_index(burger_index, BURGER_FAN_VELOCITIES.len());
            place_at_owner(module_accessor, (-20.0 + 10.0 * fan_index as f32) * MK, 60.0 * MK);
            state.vel_x = BURGER_FAN_VELOCITIES[fan_index].0 * MK;
            state.vel_y = -BURGER_FAN_VELOCITIES[fan_index].1 * MK;
            state.lifetime = 110;
        }

        BURGER_MODE_AIR => {
            place_at_owner(module_accessor, 30.0 * MK, 70.0 * MK);
            state.vel_x = 1.1;
            state.vel_y = 0.6;
            state.gravity = 0.045;
            state.lifetime = 200;
        }

        _ => {
            place_at_owner(module_accessor, 75.0 * MK, 60.0 * MK);
            state.vel_x = 10.5 * MK;
            state.vel_y = 5.0 * MK;
            state.gravity = 0.4 * MK;
            state.lifetime = 200;
        }
    }

    ModelModule::set_scale(module_accessor, BURGER_SCALE);
    state.vel_x *= PostureModule::lr(module_accessor);
    ModelModule::set_visibility(module_accessor, true);
    0.into()
}

pub unsafe extern "C" fn burger_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let hit_data = match get_prop_state(module_accessor).mode {
        BURGER_MODE_STRAIGHT => Hit::food(4.5, 361, 70, 35).lag(1.0).sound_large(),
        BURGER_MODE_AIR => Hit::food(5.2, 53, 70, 35).lag(1.0).sound_large(),
        BURGER_MODE_FAN => Hit::food(4.5, 45, 70, 35).lag(1.0).sound_large(),
        BURGER_MODE_BIG => return weapon.fastshift(L2CValue::Ptr(big_part_status_loop as *const () as _)),
        BURGER_MODE_RAY => return weapon.fastshift(L2CValue::Ptr(ray_status_loop as *const () as _)),
        _ => Hit::food(5.5, 361, 75, 45).lag(1.0).sound_large(),
    };
    set_prop_hitbox(weapon, hit_data.rehit(BURGER_REHIT_FRAMES), 2.8, 0.0);
    weapon.fastshift(L2CValue::Ptr(burger_status_loop as *const () as _))
}

pub unsafe extern "C" fn burger_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.age += 1;

    if state.boom_timer >= 0 {
        state.boom_timer += 1;
        if state.boom_timer >= BURGER_POP_FRAMES {
            return remove_prop(weapon);
        }
        state.vel_y -= state.gravity;
        if move_with_collision(module_accessor, state.vel_x, state.vel_y).is_some() {
            return remove_prop(weapon);
        }
        return 0.into();
    }

    if state.bounce_count == 0 && AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_REFLECTOR) {
        state.vel_x = -state.vel_x;
        state.bounce_count = 1;
        PostureModule::reverse_lr(module_accessor);
        PostureModule::update_rot_y_lr(module_accessor);
    }

    check_new_hit(module_accessor, state);
    if state.hit_count >= BURGER_MAX_HITS || did_hit_shield(module_accessor, state) {
        trace!("burger mode {} pops back: age {}, hits {}", state.mode, state.age, state.hit_count);
        AttackModule::clear_all(module_accessor);
        let back_direction = if state.vel_x >= 0.0 { -1.0 } else { 1.0 };
        state.vel_x = back_direction * 37.0 / 16.0 * MK;
        state.vel_y = 0.25;
        state.gravity = 0.065;
        state.boom_timer = 0;
        return 0.into();
    }

    if state.age >= state.lifetime {
        trace!(
            "burger mode {} end: age {} of {}, hits {}",
            state.mode,
            state.age,
            state.lifetime,
            state.hit_count
        );
        spawn_effect(module_accessor, "sys_erace_smoke", [0.0, 0.0, 0.0], 0.5);
        return remove_prop(weapon);
    }

    state.vel_y -= state.gravity;
    if move_with_collision(module_accessor, state.vel_x, state.vel_y).is_some() {
        trace!("burger mode {} end: stage at age {}", state.mode, state.age);
        spawn_effect(module_accessor, "sys_erace_smoke", [0.0, 0.0, 0.0], 0.5);
        return remove_prop(weapon);
    }

    let rotation = Vector3f { x: (state.age as f32) * 18.0, y: 0.0, z: 0.0 };
    ModelModule::set_joint_rotate(
        module_accessor,
        Hash40::new("all"),
        &rotation,
        app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 },
        app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 },
    );
    0.into()
}

pub unsafe fn place_big_part(module_accessor: Boma, part_index: usize) -> bool {
    let owner = get_owner(module_accessor);
    if owner.is_null() {
        return false;
    }
    let Some((x, y, lr)) = crate::ronald::final_smash::get_burger_part(entry(owner), part_index) else {
        return false;
    };
    if PostureModule::lr(module_accessor) != lr {
        PostureModule::set_lr(module_accessor, lr);
        PostureModule::update_rot_y_lr(module_accessor);
    }
    PostureModule::set_pos(module_accessor, &Vector3f { x, y, z: PostureModule::pos_z(owner) });
    true
}

pub unsafe extern "C" fn big_part_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let part_index = clamp_index(get_prop_state(module_accessor).k, BIG_PART_NAMES.len());
    if place_big_part(module_accessor, part_index) {
        return 0.into();
    }

    let owner = get_owner(module_accessor);
    if !owner.is_null() {
        let entry_id = entry(owner);
        if BIG_PART_IDS[entry_id][part_index] == (*module_accessor).battle_object_id {
            BIG_PART_IDS[entry_id][part_index] = 0;
        }
    }
    remove_prop(weapon)
}

// ray
pub unsafe fn spawn_ray(module_accessor: Boma) {
    spawn_prop(module_accessor, PROP_KIND_BURGER, BURGER_MODE_RAY, 0);
}

pub unsafe fn set_ray_meshes(module_accessor: Boma, is_ball_visible: bool, is_beam_visible: bool) {
    for (mesh_index, mesh_name) in BURGER_MESH_NAMES.iter().enumerate() {
        let is_visible = (mesh_index == RAY_BALL_MESH && is_ball_visible) || (mesh_index == RAY_BEAM_MESH && is_beam_visible);
        ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), is_visible);
    }
}

pub unsafe fn get_ray_hand(owner: Boma) -> i32 {
    let lr = PostureModule::lr(owner);
    let left_tip = get_joint_position(owner, RAY_FINGERTIP_BONES[0]);
    let right_tip = get_joint_position(owner, RAY_FINGERTIP_BONES[1]);
    if right_tip.x * lr >= left_tip.x * lr {
        1
    } else {
        0
    }
}

pub unsafe fn place_ray_at_hand(module_accessor: Boma, hand: i32) {
    let owner = get_owner(module_accessor);
    if owner.is_null() {
        return;
    }
    let lr = PostureModule::lr(owner);
    if PostureModule::lr(module_accessor) != lr {
        PostureModule::set_lr(module_accessor, lr);
        PostureModule::update_rot_y_lr(module_accessor);
    }
    let tip = get_joint_position(owner, RAY_FINGERTIP_BONES[clamp_index(hand, RAY_FINGERTIP_BONES.len())]);
    PostureModule::set_pos(module_accessor, &Vector3f { x: tip.x, y: tip.y, z: PostureModule::pos_z(owner) });
}

// ray creation
pub unsafe extern "C" fn ray_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.age += 1;
    let owner = get_owner(module_accessor);
    let is_gone = owner.is_null() || StatusModule::status_kind(owner) != *FIGHTER_STATUS_KIND_SPECIAL_N;
    if is_gone || state.age >= RAY_LIFETIME_FRAMES {
        return remove_prop(weapon);
    }
    place_ray_at_hand(module_accessor, state.k);
    if state.age < RAY_BEAM_FRAME {
        // ball grow5
        ModelModule::set_scale(module_accessor, RAY_BALL_SCALES[clamp_index(state.age, RAY_BALL_SCALES.len())]);
    } else if state.age == RAY_BEAM_FRAME {
        // beam and its hit
        ModelModule::set_scale(module_accessor, 1.0);
        set_ray_meshes(module_accessor, true, true);
        let mut hit_data =
            Hit::base(26.0, 50, 80, 85, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_ENERGY).lag(1.5).sound_extra_large();
        hit_data.attribute = "collision_attr_magic";
        hit_data.dmg *= crate::ronald::systems::pinch::mul(owner);
        let agent: &mut L2CAgentBase = weapon;
        atk(agent, 0, "top", hit_data, RAY_BEAM_RADIUS, [0.0, 0.0, 0.0], Some([0.0, 0.0, RAY_BEAM_LENGTH]));
    } else if state.age == RAY_LIFETIME_FRAMES - 3 {
        // only the beam
        AttackModule::clear_all(module_accessor);
        set_ray_meshes(module_accessor, false, true);
    }
    0.into()
}

fn clamp_index(index: i32, len: usize) -> usize {
    index.clamp(0, len as i32 - 1) as usize
}