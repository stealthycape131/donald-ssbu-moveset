use super::*;


// intro and rush
pub unsafe fn run_ground_intro(module_accessor: Boma, entry_id: usize) -> bool {
    if MotionModule::frame(module_accessor) >= DRAGON_INSTALL_GO_FRAME || MotionModule::is_end(module_accessor) {
        play_final_motion_blend(module_accessor, "final_start", 0.0, 1.0, MOTION_BLEND_FRAMES);
        FINAL_SMASH_STATES[entry_id].phase = PHASE_GROUND_RUSH;
        trace!("p{} FINAL: intro done, GO", entry_id);
    }
    false
}

pub unsafe fn run_ground_rush(module_accessor: Boma, entry_id: usize) -> bool {
    let motion_frame = MotionModule::frame(module_accessor);
    let (x, y, lr) = (
        PostureModule::pos_x(module_accessor),
        PostureModule::pos_y(module_accessor),
        PostureModule::lr(module_accessor),
    );

    // catch window
    if motion_frame >= RUSH_CATCH_FRAMES.0 && motion_frame <= RUSH_CATCH_FRAMES.1 {
        catch_victims_in_box(
            module_accessor,
            entry_id,
            x + RUSH_CATCH_RANGE_Z.0 * lr,
            x + RUSH_CATCH_RANGE_Z.1 * lr,
            y + RUSH_CATCH_RANGE_Y.0,
            y + RUSH_CATCH_RANGE_Y.1,
        );
    }

    // victims pushed ahead of his fist
    let state = &mut FINAL_SMASH_STATES[entry_id];
    if !state.has_landed {
        for (victim_x, _) in state.victim_positions[..state.victim_count].iter_mut() {
            let ahead = (*victim_x - x) * lr;
            if ahead < RUSH_PUSH_AHEAD {
                *victim_x = x + RUSH_PUSH_AHEAD * lr;
            }
        }
    }

    // hit 1
    if (motion_frame - RUSH_BLOW_FRAME).abs() < 0.5 {
        for victim in get_held_victims(module_accessor, entry_id) {
            DamageModule::add_damage(victim, RUSH_BLOW_DAMAGE * pinch::mul(module_accessor), 0);
            play_effect_at(
                module_accessor,
                "sys_bomb_a",
                PostureModule::pos_x(victim),
                PostureModule::pos_y(victim) + 6.0,
                0.8,
            );
        }
        if state.victim_count > 0 {
            play_sound_on_accessor(module_accessor, SOUND_HIT);
            CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_S);
        }
    }

    // hit 2
    if (motion_frame - RUSH_UPPERCUT_FRAME).abs() < 0.5 && state.victim_count > 0 && !state.has_landed {
        for victim in get_held_victims(module_accessor, entry_id) {
            DamageModule::add_damage(victim, RUSH_UPPERCUT_DAMAGE * pinch::mul(module_accessor), 0);
            play_effect_at(
                module_accessor,
                "sys_bomb_b",
                PostureModule::pos_x(victim),
                PostureModule::pos_y(victim) + 8.0,
                1.2,
            );
        }
        play_sound_on_accessor(module_accessor, SOUND_HIT);
        play_sound_on_accessor(module_accessor, SOUND_METEOR);
        CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_M);

        state.has_landed = true;
        state.flight_frame = 0;
        state.victim_start_positions = state.victim_positions;

        state.apex_height = LAUNCH_APEX_HEIGHT;
        let top = TOP_BLAST_ZONES[entry_id];
        if top > state.floor_y + 40.0 {
            state.apex_height = state.apex_height.min(top - LAUNCH_APEX_MARGIN - y).max(40.0);
        }
        play_victim_motion(module_accessor, entry_id, "damage_fly_top");
        trace!("p{} FINAL: GO hit 2, {} launched up {:.0}", entry_id, state.victim_count, state.apex_height);
    }

    if motion_frame > RUSH_CATCH_FRAMES.1 && state.victim_count == 0 {
        trace!("p{} FINAL: the rush caught nobody", entry_id);
        state.phase = PHASE_GROUND_MISS;
        return false;
    }
    if state.has_landed && motion_frame >= RUSH_HOLD_FRAME {
        MotionModule::set_rate(module_accessor, 0.0);
        set_ground_stop(module_accessor);
        state.floor_y = PostureModule::pos_y(module_accessor);

        // bun spot
        let mut burger_x = x + ASSEMBLY_BUN_AHEAD * lr;
        for _ in 0..BUN_SEARCH_TRIES {
            if let Some(floor_y) = find_floor_at(module_accessor, burger_x, state.floor_y + 10.0, 25.0) {
                state.floor_y = floor_y;
                break;
            }
            burger_x -= BUN_SEARCH_STEP * lr;
        }
        state.burger_x = burger_x;
        state.phase = PHASE_GROUND_ASSEMBLE;
        state.phase_frame = 0;

        // bottom bun and patty
        let floor_y = state.floor_y;
        let bun_start_x = burger_x + lr * PUSH_DISTANCE;
        add_burger_part(module_accessor, state, PART_BOTTOM_BUN, bun_start_x, floor_y);
        add_burger_part(module_accessor, state, PART_PATTY, bun_start_x, floor_y + BIG_PART_HEIGHTS[PART_PATTY]);
        crate::props::GIRL_PUSH_POSITIONS[entry_id] = Some((bun_start_x + lr * PUSH_GIRL_BEHIND, floor_y));
        let is_girl_summoned = crate::props::summon_girl_push(module_accessor);
        trace!(
            "p{} FINAL: {} caught, bun to {:.1} (girl {})",
            entry_id,
            state.victim_count,
            burger_x,
            is_girl_summoned
        );
    }
    false
}


// victims
pub fn get_drop_height(rest_height: f32, phase_frame: i32, drop_frame: i32) -> f32 {
    let progress = ((phase_frame - drop_frame) as f32 / DROP_FRAMES as f32).clamp(0.0, 1.0);
    rest_height + DROP_HEIGHT * (1.0 - progress * progress)
}

pub fn get_lie_spot(state: &FinalSmashState, victim_index: usize) -> (f32, f32) {
    let column_count = state.victim_count.min(VICTIM_LIE_COLUMNS) as f32;
    let column = (victim_index % VICTIM_LIE_COLUMNS) as f32;
    let row = (victim_index / VICTIM_LIE_COLUMNS) as f32;
    (
        state.burger_x + state.lr * (column - (column_count - 1.0) / 2.0) * VICTIM_LIE_SPACING,
        state.floor_y + VICTIM_LIE_HEIGHT + row * 3.0,
    )
}

pub unsafe fn move_launched_victims(module_accessor: Boma, entry_id: usize) {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    if !state.has_landed {
        return;
    }
    let flight_frame = state.flight_frame;
    state.flight_frame += 1;

    let fall_frame = match state.phase {
        PHASE_GROUND_ASSEMBLE => state.phase_frame - ASSEMBLY_VICTIM_FALL_FRAME,
        PHASE_GROUND_POINT => 9999,
        _ => -1,
    };
    for victim_index in 0..state.victim_count {
        let (origin_x, origin_y) = state.victim_start_positions[victim_index];
        let (lie_x, lie_y) = if state.phase == PHASE_GROUND_ASSEMBLE || state.phase == PHASE_GROUND_POINT {
            get_lie_spot(state, victim_index)
        } else {
            (origin_x, origin_y)
        };
        let top = origin_y + state.apex_height;
        if fall_frame < 0 {
            let progress = ease_in_out(flight_frame as f32 / LAUNCH_RISE_FRAMES as f32);
            let eased_progress = 1.0 - (1.0 - progress) * (1.0 - progress);
            state.victim_positions[victim_index] =
                (origin_x + (lie_x - origin_x) * progress, origin_y + (top - origin_y) * eased_progress);
        } else {
            // heavy fall here
            let progress = (fall_frame as f32 / VICTIM_FALL_FRAMES as f32).min(1.0);
            state.victim_positions[victim_index] = (lie_x, top + (lie_y - top) * progress * progress);
        }
    }

    // landing here
    if fall_frame == VICTIM_FALL_FRAMES {
        CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_L);
        play_effect_at(module_accessor, "sys_erace_smoke", state.burger_x, state.floor_y + VICTIM_LIE_HEIGHT, 2.4);
        play_effect_at(module_accessor, "sys_crown", state.burger_x, state.floor_y + VICTIM_LIE_HEIGHT, 1.6);
        play_sound_on_accessor(module_accessor, SOUND_THUD);
        play_sound_on_accessor(module_accessor, SOUND_HEAVY_THUD);
        play_victim_motion(module_accessor, entry_id, "down_bound_u");
        hurt_victims(module_accessor, entry_id, VICTIM_LAND_DAMAGE);
        trace!("p{} FINAL: they land on the burger", entry_id);
    }

    if fall_frame == VICTIM_FALL_FRAMES + VICTIM_BOUNCE_FRAMES {
        play_victim_motion(module_accessor, entry_id, "down_wait_u");
    }
}


// burger assembly
pub unsafe fn run_ground_assemble(module_accessor: Boma, entry_id: usize) -> bool {
    let state = &mut FINAL_SMASH_STATES[entry_id];
    let phase_frame = state.phase_frame;
    let (lr, burger_x, floor_y) = (state.lr, state.burger_x, state.floor_y);

    // bun and patty
    if phase_frame <= PUSH_FRAMES {
        let progress = ease_in_out(phase_frame as f32 / PUSH_FRAMES as f32);
        let x = burger_x + lr * PUSH_DISTANCE * (1.0 - progress);
        state.parts[PART_BOTTOM_BUN].x = x;
        state.parts[PART_PATTY].x = x;
        crate::props::GIRL_PUSH_POSITIONS[entry_id] = Some((x + lr * PUSH_GIRL_BEHIND, floor_y));
        if phase_frame % 10 == 0 {
            play_effect_at(module_accessor, "sys_dash_smoke", x + lr * BIG_BUN_RADIUS * 0.8, floor_y, 0.8);
        }
    }
    if phase_frame == PUSH_FRAMES {
        crate::props::GIRL_PUSH_POSITIONS[entry_id] = None;
    }

    // shake and frys drop
    let fries_drop_frame = ASSEMBLY_MEAL_FRAME + MEAL_DROP_GAP_FRAMES;
    if phase_frame == ASSEMBLY_MEAL_FRAME {
        let meal_y = floor_y + MEAL_HEIGHT + DROP_HEIGHT;
        add_burger_part(module_accessor, state, PART_SHAKE, burger_x - lr * MEAL_SPACING, meal_y);
        add_burger_part(module_accessor, state, PART_FRIES, burger_x + lr * MEAL_SPACING, meal_y);
    }
    if phase_frame >= ASSEMBLY_MEAL_FRAME {
        state.parts[PART_SHAKE].y = get_drop_height(floor_y + MEAL_HEIGHT, phase_frame, ASSEMBLY_MEAL_FRAME);
        state.parts[PART_FRIES].y = get_drop_height(floor_y + MEAL_HEIGHT, phase_frame, fries_drop_frame);
        if phase_frame == ASSEMBLY_MEAL_FRAME + DROP_FRAMES || phase_frame == fries_drop_frame + DROP_FRAMES {
            CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_S);
        }
    }
    if phase_frame == ASSEMBLY_JINGLE_FRAME {
        play_voice_line(module_accessor, entry_id, SOUND_MEAL_JINGLE);
    }

    // dragon install pose
    if phase_frame == ASSEMBLY_POSE_FRAME {
        play_final_motion_blend(
            module_accessor,
            "entry_r",
            DRAGON_INSTALL_POSE_FRAME,
            DRAGON_INSTALL_POSE_RATE,
            MOTION_BLEND_FRAMES,
        );
        play_voice_line(module_accessor, entry_id, SOUND_ARMS_UP_SHOUT);
    }

    if phase_frame > ASSEMBLY_POSE_FRAME && MotionModule::frame(module_accessor) >= DRAGON_INSTALL_POSE_END_FRAME {
        MotionModule::set_rate(module_accessor, 0.0);
    }

    // lettuce and top bun
    if phase_frame == ASSEMBLY_LETTUCE_FRAME {
        add_burger_part(module_accessor, state, PART_LETTUCE, burger_x, floor_y + LETTUCE_HEIGHT + DROP_HEIGHT);
    }
    if phase_frame >= ASSEMBLY_LETTUCE_FRAME {
        state.parts[PART_LETTUCE].y = get_drop_height(floor_y + LETTUCE_HEIGHT, phase_frame, ASSEMBLY_LETTUCE_FRAME);
    }
    if phase_frame == ASSEMBLY_TOP_BUN_FRAME {
        add_burger_part(module_accessor, state, PART_TOP_BUN, burger_x, floor_y + TOP_BUN_HEIGHT + DROP_HEIGHT);
    }
    if phase_frame >= ASSEMBLY_TOP_BUN_FRAME {
        state.parts[PART_TOP_BUN].y = get_drop_height(floor_y + TOP_BUN_HEIGHT, phase_frame, ASSEMBLY_TOP_BUN_FRAME);
    }
    if phase_frame == ASSEMBLY_LETTUCE_FRAME + DROP_FRAMES {
        CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_S);
    }

    // crush
    if phase_frame == ASSEMBLY_TOP_BUN_FRAME + DROP_FRAMES {
        CameraModule::req_quake(module_accessor, *CAMERA_QUAKE_KIND_M);
        play_sound_on_accessor(module_accessor, SOUND_TOP_BUN);
        play_sound_on_accessor(module_accessor, SOUND_THUD);
        play_effect_at(module_accessor, "sys_erace_smoke", burger_x, floor_y + TOP_BUN_HEIGHT, 1.8);
        play_victim_motion(module_accessor, entry_id, "down_damage_u");
        hurt_victims(module_accessor, entry_id, CRUSH_DAMAGE);
    }

    if phase_frame >= ASSEMBLY_POINT_FRAME {
        state.phase = PHASE_GROUND_POINT;
        state.phase_frame = -1;
        play_final_motion_blend(module_accessor, "final_ride_r", 0.0, POINT_RATES[0], MOTION_BLEND_FRAMES);
        play_voice_line(module_accessor, entry_id, SOUND_POINT);
    }
    false
}


// time stop pose
pub unsafe fn run_ground_point(module_accessor: Boma, entry_id: usize) -> bool {
    let motion_frame = MotionModule::frame(module_accessor);
    let rate = if motion_frame < POINT_TURN_FRAME {
        POINT_RATES[0]
    } else if motion_frame < POINT_HOLD_FRAME {
        POINT_RATES[1]
    } else {
        POINT_RATES[2]
    };
    if MotionModule::is_end(module_accessor) {
        MotionModule::set_rate(module_accessor, 0.0);
    } else {
        MotionModule::set_rate(module_accessor, rate);
    }
    if motion_frame >= POINT_HOLD_FRAME && FINAL_SMASH_STATES[entry_id].burst < 0 {
        start_burst(module_accessor, entry_id);
    }
    FINAL_SMASH_STATES[entry_id].burst >= POINT_AURA_FRAMES
}