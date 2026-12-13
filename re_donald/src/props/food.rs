use super::*;
use crate::ronald::systems::pinch;


// cheese
pub const CHEESE_LIFETIME_FRAMES: i32 = 600;
pub const CHEESE_TRIP_RADIUS: f32 = 5.0;
pub const CHEESE_TRIP_HEIGHT: f32 = 3.0;
pub const CHEESE_TRIP_DAMAGE: f32 = 2.0;
pub const CHEESE_ARM_FRAMES: i32 = 6;
pub const CHEESE_SCALE: f32 = 1.3;
pub const CHEESE_GROW_FRAMES: f32 = 6.0;
pub const CHEESE_SHRINK_FRAMES: f32 = 20.0;

// food explsion timer
pub const FOOD_FUSE_FRAMES: i32 = 200;
pub const FOOD_WARNING_FRAMES: i32 = 50;
pub const FOOD_TICK_SOUND: &str = "se_captain_step_left_m_win03";
pub const FOOD_WARNING_SOUND: &str = "se_captain_swing_l_win02";
pub const FOOD_TICK_LOOP_FRAMES: i32 = 120;
pub const FOOD_FLASH_FRAMES: i32 = 10;
pub const APPLE_POP_FRAMES: [i32; 2] = [0, 3];
pub const APPLE_LAUNCH_FRAME: i32 = 6;
pub const APPLE_HIT_END_FRAME: i32 = 9;
pub const APPLE_REMOVE_FRAME: i32 = 12;

// shake pillar 
pub const PILLAR_HEIGHT: f32 = 70.0;
pub const PILLAR_RISE_FRAMES: i32 = 16;
pub const PILLAR_STEP_COUNT: i32 = 16;
pub const PILLAR_COLOR: (f32, f32, f32) = (0.75, 0.25, 1.0);

pub const SELF_DAMAGE_MULTIPLIER: f32 = 0.4;
pub const SHAKE_TICK_DAMAGE: f32 = 1.0;
pub const SHAKE_LAUNCH_DAMAGE: f32 = 6.0;
pub const SHAKE_TICK_FRAMES: i32 = 5;
pub const SHAKE_LAUNCH_FRAME: i32 = 24;
pub const SHAKE_LAUNCH_END_FRAME: i32 = 28;
pub const SHAKE_REMOVE_FRAME: i32 = 40;

pub const FLOAT_FRAMES: i32 = 150;
pub const FLOAT_MAX_FALL_SPEED: f32 = 0.55;
pub static mut FLOATING_FIGHTERS: [(u32, i32); MAX_PLAYERS] = [(0, 0); MAX_PLAYERS];

// down b cooldowns
pub const QUICK_BLAST_MAX_AGE: i32 = 45;
pub const QUICK_BLAST_COOLDOWN_FRAMES: i32 = 150;
pub static mut QUICK_BLAST_IDS: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub const TAP_COOLDOWN_FRAMES: i32 = 30;
pub static mut TAP_ITEM_IDS: [u32; MAX_PLAYERS] = [0; MAX_PLAYERS];

// ===========================================================================================================

// cheese status scripts
pub unsafe extern "C" fn cheese_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let battle_object_id = (*module_accessor).battle_object_id;
    trace!("init cheese {:#x} status {}", battle_object_id, StatusModule::status_kind(module_accessor));

    // floor spawn rules
    place_at_owner(module_accessor, CHEESE_AHEAD_DISTANCE, 0.0);
    let x = PostureModule::pos_x(module_accessor);
    let y = PostureModule::pos_y(module_accessor);
    let z = PostureModule::pos_z(module_accessor);
    if let Some(floor_y) = find_cheese_floor(module_accessor, x, y) {
        PostureModule::set_pos(module_accessor, &Vector3f { x, y: floor_y + 0.2, z });
    }
    let state = reset_prop_state(module_accessor);
    state.lifetime = CHEESE_LIFETIME_FRAMES;

    let owner = get_owner(module_accessor);
    let entry_id = entry(owner);
    if CHEESE_EXPIRING_IDS[entry_id] == battle_object_id {
        CHEESE_EXPIRING_IDS[entry_id] = 0;
    }
    remove_cheese_from_queue(entry_id, battle_object_id);
    let queue = &mut CHEESE_QUEUES[entry_id];
    if let Some(free_slot) = queue.iter().position(|&queued_id| queued_id == 0) {
        queue[free_slot] = battle_object_id;
    }
    ModelModule::set_visibility(module_accessor, true);
    0.into()
}

pub unsafe extern "C" fn cheese_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    weapon.fastshift(L2CValue::Ptr(cheese_status_loop as *const () as _))
}

pub unsafe extern "C" fn cheese_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.age += 1;
    let owner = get_owner(module_accessor);
    let has_owner = !owner.is_null();
    let is_armed = has_owner && state.age > CHEESE_ARM_FRAMES;
    let cheese_x = PostureModule::pos_x(module_accessor);
    let cheese_y = PostureModule::pos_y(module_accessor);
    let is_near_cheese = |opponent: Boma| {
        (PostureModule::pos_x(opponent) - cheese_x).abs() < CHEESE_TRIP_RADIUS
            && (PostureModule::pos_y(opponent) - cheese_y).abs() < CHEESE_TRIP_HEIGHT
    };
    let mut has_tripped = false;

    // trip the other char 
    if is_armed {
        pinch::for_each_opponent(owner, |opponent, _| {
            if has_tripped {
                return;
            }

            let opponent_status = StatusModule::status_kind(opponent);
            let is_busy = [
                *FIGHTER_STATUS_KIND_SLIP,
                *FIGHTER_STATUS_KIND_SLIP_DAMAGE,
                *FIGHTER_STATUS_KIND_SLIP_WAIT,
                *FIGHTER_STATUS_KIND_DOWN,
                *FIGHTER_STATUS_KIND_ESCAPE,
                *FIGHTER_STATUS_KIND_ESCAPE_F,
                *FIGHTER_STATUS_KIND_ESCAPE_B,
            ]
            .contains(&opponent_status);

            let is_open = HitModule::get_total_status(opponent, 0) == *HIT_STATUS_NORMAL as u64;

            let is_on_cheese = is_open && is_grounded(opponent) && is_near_cheese(opponent);
            if is_on_cheese && !is_busy {
                DamageModule::add_damage(opponent, CHEESE_TRIP_DAMAGE, 0);
                StatusModule::change_status_request_from_script(opponent, *FIGHTER_STATUS_KIND_SLIP, false);
                has_tripped = true;
            }
        });
    }

    // hit a lying char
    if is_armed && !has_tripped {
        let mut is_lying = false;
        pinch::for_each_opponent(owner, |opponent, _| {
            let opponent_status = StatusModule::status_kind(opponent);
            let is_down = [
                *FIGHTER_STATUS_KIND_DOWN_WAIT,
                *FIGHTER_STATUS_KIND_DOWN_WAIT_CONTINUE,
                *FIGHTER_STATUS_KIND_SLIP_WAIT,
                *FIGHTER_STATUS_KIND_DOWN_DAMAGE,
            ]
            .contains(&opponent_status);
            if is_down && is_near_cheese(opponent) {
                is_lying = true;
            }
        });

        if is_lying && state.hit_count == 0 {
            state.hit_count = 1;
            let mut hit_data = Hit::food(2.0, 361, 50, 20).lag(0.8).sound_small();
            hit_data.projectile = false;
            hit_data.situation = *COLLISION_SITUATION_MASK_G_d;
            set_prop_hitbox(weapon, hit_data, CHEESE_TRIP_RADIUS, 0.5);
        } else if !is_lying && state.hit_count == 1 {
            state.hit_count = 0;
            AttackModule::clear_all(module_accessor);
        }
        if state.hit_count == 1 && AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT) {
            has_tripped = true;
        }
    }

    // cheese removal system
    let entry_id = if has_owner { entry(owner) } else { 0 };
    let battle_object_id = (*module_accessor).battle_object_id;
    let is_expired = has_owner && CHEESE_EXPIRING_IDS[entry_id] == battle_object_id;
    if state.age >= state.lifetime || has_tripped || is_expired {
        if is_expired {
            CHEESE_EXPIRING_IDS[entry_id] = 0;
        }
        if has_owner {
            remove_cheese_from_queue(entry_id, battle_object_id);
        }
        if has_tripped {
            play_sound_on_accessor(module_accessor, "se_common_slip_s");
            if has_owner {
                play_sound_on_accessor(owner, crate::ronald::systems::cancel::DOWN_TILT_CHEESE_SOUND);
            }
        }
        spawn_effect(module_accessor, "sys_erace_smoke", [0.0, 0.0, 0.0], 0.6);
        return remove_prop(weapon);
    }

    let fade_in = (state.age as f32 / CHEESE_GROW_FRAMES).min(1.0);
    let fade_out = ((state.lifetime - state.age) as f32 / CHEESE_SHRINK_FRAMES).max(0.0);
    ModelModule::set_scale(module_accessor, CHEESE_SCALE * (0.3 + 0.7 * fade_in.min(fade_out)));
    0.into()
}


// food status scripts
pub unsafe extern "C" fn food_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let battle_object_id = (*module_accessor).battle_object_id;
    trace!("init food {:#x} status {}", battle_object_id, StatusModule::status_kind(module_accessor));

    place_at_owner(module_accessor, 9.0, 9.0);
    let lr = PostureModule::lr(module_accessor);
    let (mode, pair_index) = get_spawn_info(module_accessor);
    let state = reset_prop_state(module_accessor);

    state.vel_x = (0.95 + 0.6 * pair_index as f32) * lr;
    state.vel_y = -0.5;
    state.gravity = 0.07;
    state.lifetime = FOOD_FUSE_FRAMES;
    state.mode = mode;
    if mode == FOOD_MODE_SHAKE {
        state.vel_x = (2.15 + 1.15 * pair_index as f32) * MK * lr;
        state.vel_y = 13.0 * MK;
        state.gravity = 0.6 * MK;
    }

    let owner = get_owner(module_accessor);
    let entry_id = entry(owner);
    remove_food_from_slots(battle_object_id);
    FOOD_SLOTS[entry_id][FOOD_PENDING_SLOTS[entry_id]] = battle_object_id;
    if FOOD_PENDING_SLOTS[entry_id] == 0 {
        TAP_ITEM_IDS[entry_id] = battle_object_id;
    }
    ModelModule::set_visibility(module_accessor, true);
    0.into()
}

pub unsafe extern "C" fn food_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    AttackModule::clear_inflict_kind_status(weapon.module_accessor);
    set_prop_hitbox(weapon, Hit::food(3.0, 361, 60, 30).lag(1.0).sound_small(), 2.2, 1.8);
    weapon.fastshift(L2CValue::Ptr(food_status_loop as *const () as _))
}

pub unsafe extern "C" fn food_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    state.age += 1;

    if state.boom_timer >= 0 {
        state.boom_timer += 1;
        return food_blast_status_loop(weapon);
    }

    if state.age >= state.lifetime
        || did_hit_anything(module_accessor, state)
        || (can_hit(state) && AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_ATTACK))
    {
        trace!("food {} blast at age {} of {}", state.mode, state.age, state.lifetime);
        check_quick_blast(module_accessor, state.age);

        state.boom_timer = 0;
        state.vel_x = 0.0;
        state.vel_y = 0.0;
        state.gravity = 0.0;
        AttackModule::clear_all(module_accessor);
        SoundModule::stop_se(module_accessor, get_sound_hash(FOOD_TICK_SOUND), 0);
        {
            let agent: &mut L2CAgentBase = weapon;
            smash_script::macros::COL_NORMAL(agent);
        }
        ModelModule::set_visibility(module_accessor, false);
        if state.mode == FOOD_MODE_SHAKE {
            play_pillar_effect(module_accessor, "sys_bomb_b", 2.0, 2.6);
        } else {
            spawn_effect(module_accessor, "sys_bomb_a", [0.0, 2.0, 0.0], 1.0);
        }
        play_sound_on_accessor(module_accessor, "se_captain_attack100_03");
        return food_blast_status_loop(weapon);
    }

    let warning_start = state.lifetime - FOOD_WARNING_FRAMES;

    // warning ticks
    if state.settled_at > 0
        && state.age < warning_start
        && (state.age - state.settled_at) % FOOD_TICK_LOOP_FRAMES == 0
    {
        play_sound_on_accessor(module_accessor, FOOD_TICK_SOUND);
    }
    if state.age == warning_start {
        SoundModule::stop_se(module_accessor, get_sound_hash(FOOD_TICK_SOUND), 0);
        play_sound_on_accessor(module_accessor, FOOD_WARNING_SOUND);
    }

    if state.age >= warning_start {
        let flash_frame = (state.age - warning_start) % FOOD_FLASH_FRAMES;
        let phase = flash_frame as f32 / FOOD_FLASH_FRAMES as f32 * core::f32::consts::TAU;
        let agent: &mut L2CAgentBase = weapon;
        smash_script::macros::FLASH(agent, 0.8, 0.2, 1.0, 0.15 + 0.07 * phase.sin());
    }
    if state.gravity == 0.0 {
        return 0.into();
    }

    // direction
    state.vel_y -= state.gravity;
    if move_with_collision(module_accessor, state.vel_x, state.vel_y).is_some() {
        if state.vel_y <= 0.0 {
            if state.mode == FOOD_MODE_SHAKE {
                state.vel_x = 0.0;
                state.vel_y = 0.0;
                state.gravity = 0.0;
                state.lifetime = state.age + 1;
                return 0.into();
            }

            if state.bounce_count == 0 {
                state.bounce_count = 1;
                state.vel_x = 0.22 * PostureModule::lr(module_accessor);
                state.vel_y = 1.1;
            } else {
                state.vel_x = 0.0;
                state.vel_y = 0.0;
                state.gravity = 0.0;
                state.settled_at = state.age;
            }
        } else {
            state.vel_x = 0.0;
        }
    }
    0.into()
}


// explosion
pub unsafe fn food_blast_status_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let state = get_prop_state(module_accessor);
    let blast_frame = state.boom_timer;
    let is_shake = state.mode == FOOD_MODE_SHAKE;

    let owner = get_owner(module_accessor);
    let damage_multiplier = if owner.is_null() { 1.0 } else { pinch::mul(owner) };
    let make_blast_hit = |damage: f32, angle: u64, knockback_growth: i32, base_knockback: i32| {
        let mut hit_data = Hit::base(
            damage,
            angle,
            knockback_growth,
            base_knockback,
            *COLLISION_SOUND_ATTR_BOMB,
            *ATTACK_REGION_BOMB,
        )
        .lag(0.8)
        .sound_extra_large();
        hit_data.attribute = "collision_attr_fire";
        hit_data.lr = *ATTACK_LR_CHECK_POS;
        hit_data.dmg *= damage_multiplier;
        hit_data
    };
    let agent: &mut L2CAgentBase = weapon;
    if is_shake {
        // pillar hits behavior
        let (tick_radius, launch_radius) = (7.0, 8.0);
        if blast_frame == 0 {
            let hit_data = make_blast_hit(SHAKE_TICK_DAMAGE, ANGLE_LINK, 100, 30).rehit(SHAKE_TICK_FRAMES);
            atk(agent, 0, "top", hit_data, tick_radius, [0.0, 0.0, 0.0], Some([0.0, PILLAR_HEIGHT, 0.0]));
            atk(agent, 1, "top", hit_data, 10.0, [0.0, 4.0, 0.0], None);
            trace!("shake pillar hitboxes, x{:.2}", damage_multiplier);
        }
        if blast_frame == SHAKE_LAUNCH_FRAME {
            AttackModule::clear_all(module_accessor);
            let mut hit_data = make_blast_hit(SHAKE_LAUNCH_DAMAGE, 90, 85, 75);
            hit_data.lr = *ATTACK_LR_CHECK_F;
            atk(agent, 0, "top", hit_data, launch_radius, [0.0, 0.0, 0.0], Some([0.0, PILLAR_HEIGHT, 0.0]));
            atk(agent, 1, "top", hit_data, 11.0, [0.0, 4.0, 0.0], None);
        }

        if blast_frame < SHAKE_LAUNCH_FRAME && blast_frame % SHAKE_TICK_FRAMES == 0 {
            check_self_hit(module_accessor, SHAKE_TICK_DAMAGE, true, tick_radius);
        }
        if blast_frame == SHAKE_LAUNCH_FRAME {
            check_self_hit(module_accessor, SHAKE_LAUNCH_DAMAGE, true, launch_radius);
        }

        if (SHAKE_LAUNCH_FRAME..=SHAKE_LAUNCH_END_FRAME).contains(&blast_frame) {
            start_shake_floats(module_accessor);
        }
        if blast_frame == SHAKE_LAUNCH_END_FRAME {
            AttackModule::clear_all(module_accessor);
        }

        // pillar effects
        let step_frames = (PILLAR_RISE_FRAMES / PILLAR_STEP_COUNT).max(1);
        if blast_frame > 0 && blast_frame <= PILLAR_RISE_FRAMES && blast_frame % step_frames == 0 {
            let y = PILLAR_HEIGHT * (blast_frame / step_frames) as f32 / PILLAR_STEP_COUNT as f32;
            play_pillar_effect(module_accessor, "sys_bomb_a", y, 0.85);
        }
        if blast_frame == SHAKE_LAUNCH_FRAME {
            for step_index in 1..=PILLAR_STEP_COUNT {
                play_pillar_effect(
                    module_accessor,
                    "sys_bomb_a",
                    PILLAR_HEIGHT * step_index as f32 / PILLAR_STEP_COUNT as f32,
                    0.8,
                );
            }
        }

        if blast_frame >= SHAKE_REMOVE_FRAME {
            remove_food_from_slots((*module_accessor).battle_object_id);
            return remove_prop(weapon);
        }
    } else {
        // apple bomb hits behavior
        if APPLE_POP_FRAMES.contains(&blast_frame) {
            let (damage, radius) = (3.0, 11.0);
            AttackModule::clear_all(module_accessor);
            let hit_data = make_blast_hit(damage, ANGLE_LINK, 100, 30);
            atk(agent, 0, "top", hit_data, radius, [0.0, 2.0, 0.0], None);
            check_self_hit(module_accessor, damage, false, radius);
        }
        if blast_frame == APPLE_LAUNCH_FRAME {
            let (damage, radius) = (14.0, 12.3);
            AttackModule::clear_all(module_accessor);
            let hit_data = make_blast_hit(damage, 90, 100, 30);
            atk(agent, 0, "top", hit_data, radius, [0.0, 2.0, 0.0], None);
            check_self_hit(module_accessor, damage, false, radius);
        }
        if blast_frame == APPLE_HIT_END_FRAME {
            AttackModule::clear_all(module_accessor);
        }
        if blast_frame >= APPLE_REMOVE_FRAME {
            remove_food_from_slots((*module_accessor).battle_object_id);
            return remove_prop(weapon);
        }
    }
    0.into()
}

pub unsafe fn play_pillar_effect(module_accessor: Boma, name: &str, y: f32, size: f32) {
    let zero_vector = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    let effect_handle = EffectModule::req_on_joint(
        module_accessor,
        Hash40::new(name),
        Hash40::new("top"),
        &Vector3f { x: 0.0, y, z: 0.0 },
        &zero_vector,
        size,
        &zero_vector,
        &zero_vector,
        false,
        0,
        0,
        0,
    );
    EffectModule::set_rgb(module_accessor, effect_handle as u32, PILLAR_COLOR.0, PILLAR_COLOR.1, PILLAR_COLOR.2);
}

pub unsafe fn check_self_hit(module_accessor: Boma, damage: f32, is_pillar: bool, radius: f32) {
    let owner = get_owner(module_accessor);
    if owner.is_null() {
        return;
    }

    let distance_x = PostureModule::pos_x(owner) - PostureModule::pos_x(module_accessor);
    let distance_y = PostureModule::pos_y(owner) + 8.0 - PostureModule::pos_y(module_accessor);
    let is_inside = if is_pillar {
        distance_x.abs() <= radius + 3.0 && distance_y >= -3.0 && distance_y <= PILLAR_HEIGHT + 3.0
    } else {
        (distance_x * distance_x + (distance_y - 2.0) * (distance_y - 2.0)).sqrt() <= radius + 4.0
    };
    if is_inside {
        DamageModule::add_damage(owner, damage * SELF_DAMAGE_MULTIPLIER, 0);
        trace!("own blast hits Ronald: {:.1}%", damage * SELF_DAMAGE_MULTIPLIER);
    }
}


pub unsafe fn start_float(battle_object_id: u32) {
    let slot = FLOATING_FIGHTERS
        .iter()
        .position(|floating| floating.0 == battle_object_id)
        .or_else(|| FLOATING_FIGHTERS.iter().position(|floating| floating.1 <= 0));
    if let Some(slot_index) = slot {
        FLOATING_FIGHTERS[slot_index] = (battle_object_id, FLOAT_FRAMES);
        trace!("shake launch floats {:#x}", battle_object_id);
    }
}

pub unsafe fn update_floating_fighters() {
    for (battle_object_id, frames_left) in FLOATING_FIGHTERS.iter_mut() {
        if *frames_left <= 0 {
            continue;
        }
        *frames_left -= 1;
        if !app::sv_battle_object::is_active(*battle_object_id) {
            *frames_left = 0;
            continue;
        }

        let victim = app::sv_battle_object::module_accessor(*battle_object_id);
        let victim_status = StatusModule::status_kind(victim);
        let is_hurt = [
            *FIGHTER_STATUS_KIND_DAMAGE_FLY,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
            *FIGHTER_STATUS_KIND_DAMAGE_FALL,
            *FIGHTER_STATUS_KIND_DAMAGE_AIR,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_U,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_REFLECT_LR,
        ]
        .contains(&victim_status);
        if !is_hurt || StatusModule::situation_kind(victim) == *SITUATION_KIND_GROUND {
            *frames_left = 0;
            continue;
        }
        let gravity_energy =
            KineticModule::get_energy(victim, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY) as *mut app::KineticEnergy;
        if gravity_energy.is_null() {
            continue;
        }

        let damage_energy =
            KineticModule::get_energy(victim, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE) as *mut app::KineticEnergy;
        let damage_vel_y =
            if damage_energy.is_null() { 0.0 } else { app::lua_bind::KineticEnergy::get_speed_y(damage_energy) };
        let vel_y = app::lua_bind::KineticEnergy::get_speed_y(gravity_energy);

        if vel_y + damage_vel_y < -FLOAT_MAX_FALL_SPEED {
            let vel_x = app::lua_bind::KineticEnergy::get_speed_x(gravity_energy);
            app::lua_bind::KineticEnergyNormal::set_speed(
                gravity_energy as *mut app::KineticEnergyNormal,
                &Vector2f { x: vel_x, y: -FLOAT_MAX_FALL_SPEED - damage_vel_y },
            );
        }
    }
}

pub unsafe fn start_shake_floats(module_accessor: Boma) {
    if !AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT) {
        return;
    }
    let owner = get_owner(module_accessor);
    if owner.is_null() {
        return;
    }
    let shake_x = PostureModule::pos_x(module_accessor);
    let shake_y = PostureModule::pos_y(module_accessor);
    pinch::for_each_opponent(owner, |opponent, _| {
        let distance_x = PostureModule::pos_x(opponent) - shake_x;
        let distance_y = PostureModule::pos_y(opponent) - shake_y;
        let opponent_status = StatusModule::status_kind(opponent);
        let is_hurt = [
            *FIGHTER_STATUS_KIND_DAMAGE_FLY,
            *FIGHTER_STATUS_KIND_DAMAGE_FLY_ROLL,
            *FIGHTER_STATUS_KIND_DAMAGE_AIR,
            *FIGHTER_STATUS_KIND_DAMAGE,
        ]
        .contains(&opponent_status);
        if is_hurt && distance_x.abs() <= 14.0 && distance_y >= -5.0 && distance_y <= PILLAR_HEIGHT + 10.0 {
            start_float((*opponent).battle_object_id);
        }
    });
}


// down b cooldowns
pub unsafe fn check_quick_blast(module_accessor: Boma, age: i32) {
    let owner = get_owner(module_accessor);
    if owner.is_null() || age >= QUICK_BLAST_MAX_AGE {
        return;
    }
    let entry_id = entry(owner);
    let battle_object_id = (*module_accessor).battle_object_id;
    if FOOD_SLOTS[entry_id][0] != battle_object_id {
        return;
    }
    QUICK_BLAST_IDS[entry_id] = battle_object_id;
    trace!("p{} tap item blew up at age {}: down B cooldown once it is gone", entry_id, age);
}

pub unsafe fn quick_cooldown_on_gone(module_accessor: Boma) {
    let battle_object_id = (*module_accessor).battle_object_id;
    if battle_object_id == 0 {
        return;
    }
    let owner = get_owner(module_accessor);
    let can_cooldown = !owner.is_null() && !pinch::is_in_pinch(owner);

    for entry_id in 0..MAX_PLAYERS {
        // tap cooldown
        if TAP_ITEM_IDS[entry_id] == battle_object_id {
            TAP_ITEM_IDS[entry_id] = 0;
            if can_cooldown {
                let cooldown = raise_down_b_cooldown(entry_id, TAP_COOLDOWN_FRAMES);
                trace!("p{} tap item gone: down B cooldown {}", entry_id, cooldown);
            }
        }

        // quick blast cooldown
        if QUICK_BLAST_IDS[entry_id] == battle_object_id {
            QUICK_BLAST_IDS[entry_id] = 0;
            if can_cooldown {
                let cooldown = raise_down_b_cooldown(entry_id, QUICK_BLAST_COOLDOWN_FRAMES);
                trace!("p{} quick tap item gone: down B cooldown {}", entry_id, cooldown);
            }
        }
    }
}

unsafe fn raise_down_b_cooldown(entry_id: usize, frames: i32) -> i32 {
    let cooldown = &mut pinch::SPECIAL_COOLDOWNS[entry_id][pinch::SPECIAL_SLOT_LW];
    *cooldown = (*cooldown).max(frames);
    *cooldown
}