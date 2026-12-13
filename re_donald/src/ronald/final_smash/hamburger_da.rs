use super::*;


// jump and dive
pub unsafe fn run_air_jump(module_accessor: Boma, entry_id: usize) -> bool {
    let motion_frame = MotionModule::frame(module_accessor);
    let state = &mut FINAL_SMASH_STATES[entry_id];
    if motion_frame < AIR_LEAP_FRAME {
        return false;
    }

    if state.vel_x == 0.0 {
        set_hand_moved_air(module_accessor);
        state.start_x = PostureModule::pos_x(module_accessor);
        state.start_y = PostureModule::pos_y(module_accessor);
        state.phase_frame = 0;
        state.vel_x = 1.0;
    }

    // rise
    let progress = (state.phase_frame as f32 / AIR_RISE_FRAMES as f32).min(1.0);
    let eased_progress = 1.0 - (1.0 - progress) * (1.0 - progress);
    set_position(
        module_accessor,
        state.start_x + state.lr * AIR_RISE_FORWARD * eased_progress,
        state.start_y + state.rise_height * eased_progress,
    );
    if progress >= 1.0 {
        // dive start
        state.phase = PHASE_AIR_FALL;
        state.phase_frame = -1;
        state.vel_y = 0.5;
        state.vel_x = DIVE_VEL_X;
        state.start_y = PostureModule::pos_y(module_accessor);
        play_final_motion(module_accessor, "final_air_ride_l", 0.0, 1.0);
        play_voice_line(module_accessor, entry_id, SOUND_CALL_AIR);

        // burguer builder
        let (x, y) = (PostureModule::pos_x(module_accessor), PostureModule::pos_y(module_accessor));
        let burger_x = x + state.lr * DIVE_BURGER_AHEAD;
        let bottom = y - BIG_BURGER_HEIGHT;
        state.burger_x = burger_x;
        for (part_index, height) in BIG_PART_HEIGHTS.iter().enumerate() {
            add_burger_part(module_accessor, state, part_index, burger_x, bottom + height);
        }

        // fake floor
        if find_floor_at(module_accessor, burger_x, bottom, DIVE_FLOOR_REACH).is_none() {
            trace!("p{} FINAL: no floor under the dive", entry_id);
            start_burst(module_accessor, entry_id);
            start_air_hop(module_accessor, entry_id);
        }
    }
    false
}

pub unsafe fn run_air_fall(module_accessor: Boma, entry_id: usize) -> bool {
    if MotionModule::frame(module_accessor) >= DIVE_HOLD_FRAME {
        MotionModule::set_rate(module_accessor, 0.0);
    }

    let state = &mut FINAL_SMASH_STATES[entry_id];
    state.vel_y = (state.vel_y + DIVE_GRAVITY).min(DIVE_MAX_VEL_Y);
    let fall_step = state.vel_y;
    let (x, y) = (PostureModule::pos_x(module_accessor), PostureModule::pos_y(module_accessor));
    let bottom = y - BIG_BURGER_HEIGHT;

    // catch
    catch_victims_in_box(
        module_accessor,
        entry_id,
        state.burger_x - DIVE_PIN_RANGE,
        state.burger_x + DIVE_PIN_RANGE,
        bottom - fall_step - 4.0,
        y,
    );

    let state = &mut FINAL_SMASH_STATES[entry_id];
    let floor_hit = find_floor_at(module_accessor, state.burger_x, bottom + 2.0, fall_step + 2.0);
    let step_x = state.lr * state.vel_x;
    let new_y = match floor_hit {
        Some(floor_y) => floor_y + BIG_BURGER_HEIGHT,
        None => y - fall_step,
    };
    set_position(module_accessor, x + step_x, new_y);

    state.burger_x += step_x;
    let new_bottom = new_y - BIG_BURGER_HEIGHT;
    for (part_index, height) in BIG_PART_HEIGHTS.iter().enumerate() {
        state.parts[part_index].x = state.burger_x;
        state.parts[part_index].y = new_bottom + height;
    }
    for (victim_x, victim_y) in state.victim_positions[..state.victim_count].iter_mut() {
        *victim_x += step_x;
        *victim_y = victim_y.min(new_bottom);
    }
    if let Some(floor_y) = floor_hit {
        // land catch
        state.floor_y = floor_y;
        let burger_x = state.burger_x;
        catch_victims_in_box(
            module_accessor,
            entry_id,
            burger_x - DIVE_PIN_RANGE - 2.0,
            burger_x + DIVE_PIN_RANGE + 2.0,
            floor_y - 4.0,
            floor_y + 25.0,
        );
        let state = &mut FINAL_SMASH_STATES[entry_id];

        for victim_index in 0..state.victim_count {
            let offset_x = state.victim_positions[victim_index].0 - burger_x;
            let side = if offset_x.abs() > 1.0 {
                offset_x.signum()
            } else if victim_index % 2 == 0 {
                state.lr
            } else {
                -state.lr
            };
            state.victim_positions[victim_index] = (burger_x + side * (BIG_BUN_RADIUS - 3.0), floor_y);
        }

        CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_L);
        play_effect_at(module_accessor, "sys_erace_smoke", burger_x, floor_y, 2.0);
        play_effect_at(module_accessor, "sys_dash_smoke", burger_x - BIG_BUN_RADIUS, floor_y, 1.5);
        play_effect_at(module_accessor, "sys_dash_smoke", burger_x + BIG_BUN_RADIUS, floor_y, 1.5);
        play_victim_motion(module_accessor, entry_id, "down_wait_d");
        if state.victim_count == 0 {
            trace!("p{} FINAL: the burger pinned nobody", entry_id);
            start_burst(module_accessor, entry_id);
            start_air_hop(module_accessor, entry_id);
        } else {
            trace!("p{} FINAL: the burger pinned {} at {:.1}", entry_id, state.victim_count, burger_x);
            play_sound_on_accessor(module_accessor, SOUND_HIT);
            state.phase = PHASE_AIR_LAND;
            state.phase_frame = -1;
            play_final_motion(module_accessor, "final_air_ride_l", DIVE_LAND_FRAME, 1.0);
        }
        return false;
    }

    // fake floor
    if state.start_y - new_y > DIVE_MAX_DISTANCE {
        trace!("p{} FINAL: no floor under the burger", entry_id);
        start_burst(module_accessor, entry_id);
        start_air_hop(module_accessor, entry_id);
    }
    false
}


// on the burger
pub unsafe fn run_air_ride(module_accessor: Boma, entry_id: usize) -> bool {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    let top = state.floor_y + BIG_BURGER_HEIGHT;
    set_position(module_accessor, state.burger_x, top);
    let phase_frame = state.phase_frame;
    match state.phase {
        PHASE_AIR_LAND => {
            if MotionModule::is_end(module_accessor) {
                state.phase = PHASE_AIR_ARMS_UP;
                state.phase_frame = -1;
                play_final_motion_blend(
                    module_accessor,
                    "entry_r",
                    DRAGON_INSTALL_POSE_FRAME,
                    DRAGON_INSTALL_POSE_RATE,
                    MOTION_BLEND_FRAMES,
                );
                play_voice_line(module_accessor, entry_id, SOUND_ARMS_UP_SHOUT);
            }
        }
        PHASE_AIR_ARMS_UP => {
            if MotionModule::frame(module_accessor) >= DRAGON_INSTALL_POSE_END_FRAME
                || MotionModule::is_end(module_accessor)
            {
                MotionModule::set_rate(module_accessor, 0.0);
            }
            if phase_frame >= ARMS_UP_FRAMES {
                state.phase = PHASE_AIR_PUNCH;
                state.phase_frame = -1;
                play_final_motion_blend(module_accessor, "final_air_ride_r", 0.0, 1.0, MOTION_BLEND_FRAMES);
                play_voice_line(module_accessor, entry_id, SOUND_PUNCHES_START);
            }
        }
        _ => {
            // punch loop
            if MotionModule::is_end(module_accessor) {
                play_final_motion(module_accessor, "final_air_ride_r", 0.0, 1.0);
            }
            let punch_frame = phase_frame - PUNCH_FIRST_FRAME;
            if punch_frame >= 0 && punch_frame % PUNCH_INTERVAL_FRAMES == 0 && phase_frame < PUNCH_FRAMES {
                let punch_index = punch_frame / PUNCH_INTERVAL_FRAMES;
                let side = if punch_index % 2 == 0 { -1.0 } else { 1.0 };
                let x = state.burger_x + side * 4.0 * BIG_PART_SCALE;
                play_effect_at(module_accessor, "sys_bomb_a", x, top + 1.0, 0.5);
                if punch_index % 2 == 0 {
                    play_sound_on_accessor(module_accessor, SOUND_PUNCH);
                }
                hurt_victims(module_accessor, entry_id, PUNCH_DAMAGE);
                if punch_index % 8 == 0 {
                    CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_S);
                }
            }

            // last punch
            if phase_frame >= PUNCH_FRAMES {
                play_voice_line(module_accessor, entry_id, SOUND_LAST_PUNCH);
                start_burst(module_accessor, entry_id);
                start_air_hop(module_accessor, entry_id);
            }
        }
    }
    false
}


// hop off
pub unsafe fn start_air_hop(module_accessor: Boma, entry_id: usize) {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    state.phase = PHASE_AIR_HOP;
    state.phase_frame = -1;
    state.vel_y = HOP_VEL_Y;
    state.has_landed = false;
    play_final_motion(module_accessor, "final_air_end", 0.0, 1.0);
}

pub unsafe fn run_air_hop(module_accessor: Boma, entry_id: usize) -> bool {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    if state.has_landed {
        MotionModule::set_rate(module_accessor, 1.0);
        return MotionModule::is_end(module_accessor);
    }

    state.vel_y = (state.vel_y - HOP_GRAVITY).max(HOP_MIN_VEL_Y);
    let (x, y) = (PostureModule::pos_x(module_accessor), PostureModule::pos_y(module_accessor));
    let new_x = x + state.lr * HOP_VEL_X;
    let drop_distance = (-state.vel_y).max(0.0);
    let floor_hit = if state.vel_y <= 0.0 {
        find_floor_at(module_accessor, new_x, y + 1.0, drop_distance + 1.0)
    } else {
        None
    };

    if let Some(floor_y) = floor_hit {
        // touchdown
        set_position(module_accessor, new_x, floor_y);
        state.has_landed = true;
        set_ground_stop(module_accessor);
        if state.victim_count > 0 {
            play_voice_line(module_accessor, entry_id, SOUND_FINISH);
        }

        if MotionModule::frame(module_accessor) < HOP_LAND_FRAME {
            MotionModule::set_frame(module_accessor, HOP_LAND_FRAME, true);
        }
    } else {
        set_position(module_accessor, new_x, y + state.vel_y);

        if MotionModule::frame(module_accessor) >= HOP_AIR_HOLD_FRAME {
            MotionModule::set_rate(module_accessor, 0.0);
        }
    }
    state.phase_frame > HOP_MAX_AIR_FRAMES
}