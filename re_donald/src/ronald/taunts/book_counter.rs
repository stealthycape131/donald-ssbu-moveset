use {
    smash::{
        app::{self, lua_bind::*},
        lib::lua_const::*,
        lua2cpp::L2CFighterCommon,
        phx::{Vector2f, Vector3f},
    },
};
use crate::util::*;


// counter window
const BOOK_COUNTER_WINDOW_FRAMES: (f32, f32) = (4.0, 70.0);
const BOOK_COUNTER_MAX_REACH: f32 = 45.0;
const BOOK_COUNTER_MIN_DAMAGE: f32 = 0.05;

// tp
const BOOK_COUNTER_BEHIND_DISTANCE: f32 = 12.0;
const BOOK_COUNTER_HOLD_FRAMES: i32 = 10;

static mut BOOK_COUNTER_ARMED: [bool; MAX_PLAYERS] = [false; MAX_PLAYERS];
static mut BOOK_COUNTER_LAST_DAMAGES: [f32; MAX_PLAYERS] = [0.0; MAX_PLAYERS];
static mut BOOK_COUNTER_LOG_CHECKS: [(i32, f32, f32); MAX_PLAYERS] = [(0, 0.0, 0.0); MAX_PLAYERS];
static mut BOOK_COUNTER_HOLDS: [(i32, f32, f32, bool); MAX_PLAYERS] = [(0, 0.0, 0.0, false); MAX_PLAYERS];


// =============================================================================================================

// down taunt behaviopr
unsafe fn is_in_down_taunt(module_accessor: Boma) -> bool {
    let motion_kind = MotionModule::motion_kind(module_accessor);
    crate::props::MAGAZINE_MOTIONS.iter().any(|name| motion_kind == get_hash40(name))
}

pub unsafe fn update_book_counter(fighter: &mut L2CFighterCommon) -> bool {
    let module_accessor = fighter.module_accessor;
    let entry_id = entry(module_accessor);

    // after
    if BOOK_COUNTER_HOLDS[entry_id].0 > 0 {
        BOOK_COUNTER_HOLDS[entry_id].0 -= 1;
        let (_, hold_x, hold_y, is_on_ground) = BOOK_COUNTER_HOLDS[entry_id];
        KineticModule::clear_speed_energy_id(module_accessor, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);
        KineticModule::clear_speed_all(module_accessor);
        let y = if is_on_ground { hold_y } else { PostureModule::pos_y(module_accessor) };
        PostureModule::set_pos(module_accessor, &Vector3f { x: hold_x, y, z: PostureModule::pos_z(module_accessor) });
    }

    // test log
    if BOOK_COUNTER_LOG_CHECKS[entry_id].0 > 0 {
        BOOK_COUNTER_LOG_CHECKS[entry_id].0 -= 1;
        if BOOK_COUNTER_LOG_CHECKS[entry_id].0 == 0 {
            trace!(
                "p{} book counter: held, 5 frames on at {:.1},{:.1} (put at {:.1},{:.1}) status {}",
                entry_id,
                PostureModule::pos_x(module_accessor),
                PostureModule::pos_y(module_accessor),
                BOOK_COUNTER_LOG_CHECKS[entry_id].1,
                BOOK_COUNTER_LOG_CHECKS[entry_id].2,
                StatusModule::status_kind(module_accessor)
            );
        }
    }

    // damage recovery
    let damage = get_damage_percent(module_accessor);
    let was_armed = BOOK_COUNTER_ARMED[entry_id];
    let damage_taken = damage - BOOK_COUNTER_LAST_DAMAGES[entry_id];
    BOOK_COUNTER_LAST_DAMAGES[entry_id] = damage;
    let motion_frame = MotionModule::frame(module_accessor);
    BOOK_COUNTER_ARMED[entry_id] = is_in_down_taunt(module_accessor)
        && motion_frame >= BOOK_COUNTER_WINDOW_FRAMES.0
        && motion_frame <= BOOK_COUNTER_WINDOW_FRAMES.1;
    if !was_armed || damage_taken <= BOOK_COUNTER_MIN_DAMAGE {
        return false;
    }

    // hit cause
    let (own_x, own_y) = (PostureModule::pos_x(module_accessor), PostureModule::pos_y(module_accessor));
    let mut attacker: Option<(Boma, f32)> = None;
    crate::ronald::systems::pinch::for_each_opponent(module_accessor, |opponent, distance| {
        let is_hitting = AttackModule::is_infliction(opponent, *COLLISION_KIND_MASK_HIT)
            || AttackModule::is_infliction_status(opponent, *COLLISION_KIND_MASK_HIT);
        if is_hitting
            && distance <= BOOK_COUNTER_MAX_REACH
            && attacker.map_or(true, |(_, best_distance)| distance < best_distance)
        {
            attacker = Some((opponent, distance));
        }
    });

    let Some((opponent, _)) = attacker else {
        trace!(
            "p{} book counter: hit by {:.1}% with no fighter attack landing (projectile?), no counter",
            entry_id,
            damage_taken
        );
        return false;
    };
    trace!("p{} book counter! {:.1}% undone", entry_id, damage_taken);

    // counter
    SoundModule::stop_se(module_accessor, get_sound_hash(crate::hooks::SOUND_BOOK), 0);
    play_sound_on_accessor(module_accessor, crate::hooks::SOUND_COUNTER);
    DamageModule::add_damage(module_accessor, -damage_taken, 0);
    BOOK_COUNTER_LAST_DAMAGES[entry_id] = get_damage_percent(module_accessor);
    BOOK_COUNTER_ARMED[entry_id] = false;

    // book drop
    let position = get_joint_position(module_accessor, "haver");
    crate::props::drop_magazine(module_accessor, position.x, position.y);
    spawn_effect(module_accessor, "sys_erace_smoke", [0.0, 8.0, 0.0], 1.0);

    // tp behavior reuse on bison
    let (opponent_x, opponent_y) = (PostureModule::pos_x(opponent), PostureModule::pos_y(opponent));
    let side = if opponent_x >= own_x { 1.0 } else { -1.0 };
    let x = opponent_x + side * BOOK_COUNTER_BEHIND_DISTANCE;
    let lr_to_opponent = -side;

    let floor_hit = if is_grounded(opponent) {
        ray_hit(module_accessor, Vector2f { x, y: opponent_y + 6.0 }, Vector2f { x: 0.0, y: -12.0 })
    } else {
        None
    };
    let has_floor = floor_hit.is_some();
    let y = floor_hit.map_or(opponent_y, |position| position.y);

    KineticModule::clear_speed_all(module_accessor);
    StopModule::cancel_hit_stop(module_accessor);
    let destination = Vector3f { x, y, z: PostureModule::pos_z(module_accessor) };
    PostureModule::set_pos(module_accessor, &destination);
    PostureModule::init_pos(module_accessor, &destination, true, true);
    trace!(
        "p{} book counter: from {:.1},{:.1} to {:.1},{:.1} (opponent at {:.1},{:.1}, floor {})",
        entry_id,
        own_x,
        own_y,
        x,
        y,
        opponent_x,
        opponent_y,
        has_floor
    );
    BOOK_COUNTER_LOG_CHECKS[entry_id] = (BOOK_COUNTER_HOLD_FRAMES + 5, x, y);
    BOOK_COUNTER_HOLDS[entry_id] = (BOOK_COUNTER_HOLD_FRAMES, x, y, has_floor);
    KineticModule::clear_speed_energy_id(module_accessor, *FIGHTER_KINETIC_ENERGY_ID_DAMAGE);

    PostureModule::set_lr(module_accessor, lr_to_opponent);
    PostureModule::update_rot_y_lr(module_accessor);

    if has_floor {
        StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_GROUND), true);
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND));
        fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
    } else {
        StatusModule::set_situation_kind(module_accessor, app::SituationKind(*SITUATION_KIND_AIR), true);
        GroundModule::correct(module_accessor, app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
    }
    spawn_effect(module_accessor, "sys_erace_smoke", [0.0, 8.0, 0.0], 1.0);
    true
}

pub unsafe fn reset_book_counter(entry_id: usize) {
    BOOK_COUNTER_ARMED[entry_id] = false;
    BOOK_COUNTER_LAST_DAMAGES[entry_id] = 0.0;
    BOOK_COUNTER_LOG_CHECKS[entry_id] = (0, 0.0, 0.0);
    BOOK_COUNTER_HOLDS[entry_id] = (0, 0.0, 0.0, false);
}