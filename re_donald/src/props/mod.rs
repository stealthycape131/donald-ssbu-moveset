use {
    smash::{
        lua2cpp::{L2CAgentBase, L2CWeaponCommon},
        phx::{Hash40, Vector2f, Vector3f},
        app::{self, lua_bind::*},
        lib::{lua_const::*, L2CValue},
    },
    smash_script::*,
    smashline::*,
};
use crate::util::*;
use crate::props::meshes::{PROP_MESHES, FRIES_GROUP_MESHES, FRIES_GROUP_OFS};


pub mod meshes;
mod spawn;
mod burger;
mod fries;
mod food;
mod book;
pub use {
    spawn::*,
    burger::*,
    fries::*,
    food::*,
    book::*,
};

// articles
pub static mut PROP_ARTICLE_ID: i32 = 0;
pub const PROP_MAX_COUNT: i32 = 20;
pub const PROP_STATUS_COUNT: i32 = 8;

// game
pub const WEAPON_REMOVE_SELF: u64 = 0x199c462b5d;

// propsss
pub const PROP_KIND_FRIES: i32 = 1;
pub const PROP_KIND_MAGAZINE: i32 = 3;
pub const PROP_KIND_BURGER: i32 = 4;
pub const PROP_KIND_CHEESE: i32 = 5;
pub const PROP_KIND_APPLE: i32 = 6;
pub const PROP_KIND_SHAKE: i32 = 7;

// smash burguer
pub const BIG_PART_NAMES: [&str; 6] = ["bigbun_bottom", "bigpatty", "biglettuce", "bigbun_top", "bigshake", "bigfries"];

pub const BURGER_MESH_NAMES: [&str; 9] = [
    "hamburgershape",
    "bigbun_bottomshape",
    "bigpattyshape",
    "biglettuceshape",
    "bigbun_topshape",
    "bigshakeshape",
    "bigfriesshape",
    "rayballshape",
    "raybeamshape",
];

pub static mut BIG_PART_IDS: [[u32; BIG_PART_NAMES.len()]; MAX_PLAYERS] = [[0; BIG_PART_NAMES.len()]; MAX_PLAYERS];

// burger modes
pub const BURGER_MODE_ARC: i32 = 0;
pub const BURGER_MODE_STRAIGHT: i32 = 1;
pub const BURGER_MODE_AIR: i32 = 2;
pub const BURGER_MODE_FAN: i32 = 3;
pub const BURGER_MODE_BIG: i32 = 5;
pub const BURGER_MODE_RAY: i32 = 6;

// burger tuning
pub const MK: f32 = 0.152;
pub const BURGER_FAN_VELOCITIES: [(f32, f32); 5] = [(13.0, 13.0), (10.0, 14.0), (7.0, 15.0), (4.0, 16.0), (1.0, 17.0)];
pub const BURGER_SCALE: f32 = 0.67;
pub const BURGER_STRAIGHT_HEIGHTS: [f32; 4] = [80.0, 40.0, 20.0, 60.0];
pub const BURGER_POP_FRAMES: i32 = 16;
pub const BURGER_MAX_HITS: i32 = 3;
pub const BURGER_REHIT_FRAMES: i32 = 6;

// hit timing
pub const MIN_AGE_FOR_HIT: i32 = 3;


// ===========================================================================================================

pub fn setup() {
    unsafe {
        PROP_ARTICLE_ID = *FIGHTER_CAPTAIN_GENERATE_ARTICLE_FALCONPUNCH;
        smashline::update_weapon_count(*FIGHTER_KIND_CAPTAIN, PROP_ARTICLE_ID, PROP_MAX_COUNT);

        for weapon_module in [
            WeaponModule::Attack,
            WeaponModule::Hit,
            WeaponModule::Ground,
            WeaponModule::Slow,
            WeaponModule::ColorBlend,
            WeaponModule::Reflect,
            WeaponModule::Shake,
        ] {
            smashline::enable_weapon_module(*WEAPON_KIND_CAPTAIN_FALCONPUNCH, weapon_module);
        }
        install_boomerang_hit_handlers();

        #[cfg(feature = "trace")]
        {
            let article_id = PROP_ARTICLE_ID;
            debug_print(&format!("[ronald] props on Falcon Punch article {} x {}", article_id, PROP_MAX_COUNT));
        }
    }
}


pub fn install() {
    let mut agent = Agent::new("captain_falconpunch");
    agent.set_costume(costumes());

    for status_kind in 0..PROP_STATUS_COUNT {
        agent
            .status(Pre, status_kind, prop_status_pre)
            .status(Init, status_kind, prop_status_init)
            .status(Main, status_kind, prop_status_main)
            .status(Exec, status_kind, status_blank)
            .status(End, status_kind, status_blank)
            .status(Exit, status_kind, status_blank)
            .status(ExecStop, status_kind, status_blank)
            .status(Post, status_kind, status_blank)
            .status(MapCorrection, status_kind, status_blank)
            .status(FixCamera, status_kind, status_blank)
            .status(FixPosSlow, status_kind, status_blank)
            .status(CalcParam, status_kind, status_blank)
            .status(CheckAttack, status_kind, line_blank_two_args)
            .status(CheckDamage, status_kind, line_blank_one_arg)
            .status(OnChangeLr, status_kind, line_blank_two_args)
            .status(LeaveStop, status_kind, line_blank_two_args)
            .status(NotifyEventGimmick, status_kind, line_blank_one_arg);
    }
    agent.install();
}


// status scripts
pub unsafe extern "C" fn prop_status_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor,
        app::SituationKind(*SITUATION_KIND_AIR),
        *WEAPON_KINETIC_TYPE_NONE,
        *GROUND_CORRECT_KIND_NONE as u32,
        app::GroundCliffCheckKind(0),
        false,
        0,
        0,
        0,
        0,
    );
    0.into()
}

pub unsafe extern "C" fn prop_status_init(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;

    let owner = get_owner(module_accessor);
    let prop_kind = if owner.is_null() { -1 } else { SPAWN[entry(owner)].0 };
    let battle_object_id = (*module_accessor).battle_object_id;
    KIND[kind_slot(battle_object_id)] = (battle_object_id, prop_kind);
    trace!("prop init {:#x} kind {}", battle_object_id, prop_kind);
    if !(0..PROP_MESHES.len() as i32).contains(&prop_kind) {
        return 0.into();
    }

    // reset model
    LinkModule::remove_model_constraint(module_accessor, true);
    LinkModule::unlink_all(module_accessor);
    ModelModule::set_scale(module_accessor, 1.0);

    let zero_rotation = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    ModelModule::set_joint_rotate(
        module_accessor,
        Hash40::new("all"),
        &zero_rotation,
        app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 },
        app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 },
    );
    {
        let agent: &mut L2CAgentBase = weapon;
        smash_script::macros::COL_NORMAL(agent);
    }
    AttackModule::clear_all(module_accessor);
    AttackModule::clear_inflict_kind_status(module_accessor);

    ModelModule::set_visibility(module_accessor, true);
    for (mesh_kind, mesh_names) in PROP_MESHES.iter().enumerate() {
        for mesh_name in mesh_names.iter() {
            ModelModule::set_mesh_visibility(module_accessor, Hash40::new(mesh_name), mesh_kind as i32 == prop_kind);
        }
    }

    match prop_kind {
        PROP_KIND_FRIES => fries_init(weapon),
        PROP_KIND_MAGAZINE => magazine_init(weapon),
        PROP_KIND_BURGER => burger_init(weapon),
        PROP_KIND_CHEESE => cheese_init(weapon),
        PROP_KIND_APPLE | PROP_KIND_SHAKE => food_init(weapon),
        _ => 0.into(),
    }
}

pub unsafe extern "C" fn prop_status_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    LinkModule::remove_model_constraint(weapon.module_accessor, true);
    LinkModule::unlink_all(weapon.module_accessor);

    match kind_of(weapon.module_accessor) {
        PROP_KIND_FRIES => fries_main(weapon),
        PROP_KIND_MAGAZINE => magazine_main(weapon),
        PROP_KIND_BURGER => burger_main(weapon),
        PROP_KIND_CHEESE => cheese_main(weapon),
        PROP_KIND_APPLE | PROP_KIND_SHAKE => food_main(weapon),
        _ => remove_prop(weapon),
    }
}

// blank status scripts
pub unsafe extern "C" fn status_blank(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

pub unsafe extern "C" fn line_blank_one_arg(_weapon: &mut L2CWeaponCommon, _arg: &L2CValue) -> L2CValue {
    0.into()
}

pub unsafe extern "C" fn line_blank_two_args(
    _weapon: &mut L2CWeaponCommon,
    _arg1: &L2CValue,
    _arg2: &L2CValue,
) -> L2CValue {
    0.into()
}


// per weapon state
#[derive(Clone, Copy)]
pub struct PropState {
    pub battle_object_id: u32,
    pub generation: u32,

    pub vel_x: f32,
    pub vel_y: f32,
    pub gravity: f32,
    pub bounce_count: i32,

    pub age: i32,
    pub lifetime: i32,
    pub boom_timer: i32,
    pub settled_at: i32,

    pub hit_count: i32,
    pub was_hitting: bool,

    pub mode: i32,
    pub k: i32,
}

pub const EMPTY_PROP_STATE: PropState = PropState {
    battle_object_id: 0,
    generation: 0,

    vel_x: 0.0,
    vel_y: 0.0,
    gravity: 0.0,
    bounce_count: 0,

    age: 0,
    lifetime: 0,
    boom_timer: -1,
    settled_at: 0,

    hit_count: 0,
    was_hitting: false,

    mode: 0,
    k: 0,
};

pub const PROP_STATE_SLOTS: usize = 256;
pub static mut PROP_STATES: [PropState; PROP_STATE_SLOTS] = [EMPTY_PROP_STATE; PROP_STATE_SLOTS];

pub unsafe fn get_prop_state(module_accessor: Boma) -> &'static mut PropState {
    let battle_object_id = (*module_accessor).battle_object_id;
    let slot = kind_slot(battle_object_id);
    let state = &mut PROP_STATES[slot];
    if state.battle_object_id != battle_object_id {
        if state.battle_object_id != 0 {
            trace!(
                "prop state slot {} taken from {:#x} by {:#x}",
                slot,
                state.battle_object_id,
                battle_object_id
            );
        }
        *state = PropState { battle_object_id, ..EMPTY_PROP_STATE };
    }
    state
}

pub unsafe fn reset_prop_state(module_accessor: Boma) -> &'static mut PropState {
    let state = get_prop_state(module_accessor);
    *state = PropState { battle_object_id: state.battle_object_id, ..EMPTY_PROP_STATE };
    state
}


// helpers
pub unsafe fn get_owner(module_accessor: Boma) -> Boma {
    let id = WorkModule::get_int(module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    app::sv_battle_object::module_accessor(id)
}

pub unsafe fn remove_prop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let module_accessor = weapon.module_accessor;
    let id = (*module_accessor).battle_object_id;
    let slot = kind_slot(id);
    trace!("remove weapon {:#x} kind {}", id, app::utility::get_kind(&mut *module_accessor));

    quick_cooldown_on_gone(module_accessor);
    AttackModule::clear_all(module_accessor);
    get_prop_state(module_accessor).battle_object_id = 0;
    if KIND[slot].0 == id {
        KIND[slot].1 = -1;
    }

    notify_event_msc_cmd!(weapon, Hash40::new_raw(WEAPON_REMOVE_SELF));
    1.into()
}

pub unsafe fn place_at_owner(module_accessor: Boma, ofs_x: f32, ofs_y: f32) {
    let owner = get_owner(module_accessor);
    if owner.is_null() {
        return;
    }
    let lr = PostureModule::lr(owner);
    let x = PostureModule::pos_x(owner) + ofs_x * lr;
    let y = PostureModule::pos_y(owner) + ofs_y;
    let z = PostureModule::pos_z(owner);

    PostureModule::set_lr(module_accessor, lr);
    PostureModule::update_rot_y_lr(module_accessor);
    PostureModule::set_pos(module_accessor, &Vector3f { x, y, z });
}

pub unsafe fn get_raycast_accessor(module_accessor: Boma) -> Boma {
    if app::utility::get_category(&mut *module_accessor) == *BATTLE_OBJECT_CATEGORY_WEAPON {
        let owner = get_owner(module_accessor);
        if !owner.is_null() {
            return owner;
        }
    }
    module_accessor
}

pub unsafe fn move_with_collision(module_accessor: Boma, vel_x: f32, vel_y: f32) -> Option<(f32, f32)> {
    if vel_x == 0.0 && vel_y == 0.0 {
        return None;
    }
    let x = PostureModule::pos_x(module_accessor);
    let y = PostureModule::pos_y(module_accessor);
    let z = PostureModule::pos_z(module_accessor);

    let dir = Vector2f { x: vel_x, y: vel_y };
    if let Some(hit) = ray_hit(get_raycast_accessor(module_accessor), Vector2f { x, y }, dir) {
        PostureModule::set_pos(module_accessor, &Vector3f { x: hit.x, y: hit.y, z });
        return Some((hit.x, hit.y));
    }

    PostureModule::set_pos(module_accessor, &Vector3f { x: x + vel_x, y: y + vel_y, z });
    None
}

pub unsafe fn find_floor_below(module_accessor: Boma, x: f32, y: f32, depth: f32) -> Option<f32> {
    ray_hit(get_raycast_accessor(module_accessor), Vector2f { x, y }, Vector2f { x: 0.0, y: -depth }).map(|p| p.y)
}

pub unsafe fn get_spawn_info(module_accessor: Boma) -> (i32, i32) {
    let owner = get_owner(module_accessor);
    if owner.is_null() {
        return (0, 0);
    }
    let spawn = SPAWN[entry(owner)];
    (spawn.1, spawn.2)
}


// hitboxes
pub unsafe fn set_prop_hitbox(weapon: &mut L2CWeaponCommon, hit_data: Hit, size: f32, offset_y: f32) {
    let agent: &mut L2CAgentBase = weapon;
    set_prop_hitbox_at(agent, 0, hit_data, size, offset_y, 0.0);
}

pub unsafe fn set_prop_hitbox_at(
    agent: &mut L2CAgentBase,
    hitbox_id: u64,
    mut hit_data: Hit,
    size: f32,
    offset_y: f32,
    offset_z: f32,
) {
    let owner = get_owner(agent.module_accessor);
    if !owner.is_null() {
        hit_data.dmg *= crate::ronald::systems::pinch::mul(owner);
    }
    atk(agent, hitbox_id, "top", hit_data, size, [0.0, offset_y, offset_z], None);
}

// hit checks
pub fn can_hit(state: &PropState) -> bool {
    state.age >= MIN_AGE_FOR_HIT
}

pub unsafe fn check_new_hit(module_accessor: Boma, state: &mut PropState) -> bool {
    let is_hitting = can_hit(state) && AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT);
    let is_new_hit = is_hitting && !state.was_hitting;
    state.was_hitting = is_hitting;
    if is_new_hit {
        state.hit_count += 1;
    }
    is_new_hit
}

pub unsafe fn did_hit_shield(module_accessor: Boma, state: &PropState) -> bool {
    can_hit(state) && AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_SHIELD)
}

pub unsafe fn did_hit_anything(module_accessor: Boma, state: &PropState) -> bool {
    can_hit(state)
        && AttackModule::is_infliction_status(module_accessor, *COLLISION_KIND_MASK_HIT | *COLLISION_KIND_MASK_SHIELD)
}


// vtable
pub static mut BOOMERANG_HANDLERS_INSTALLED: bool = false;

pub unsafe fn install_boomerang_hit_handlers() {
    if BOOMERANG_HANDLERS_INSTALLED {
        return;
    }
    let falcon_punch_kind = *WEAPON_KIND_CAPTAIN_FALCONPUNCH;

    if smashline::get_original_weapon_vtable(falcon_punch_kind, WeaponVtableSlot::OnWeaponRemove) == 0 {
        return;
    }
    BOOMERANG_HANDLERS_INSTALLED = true;

    // link boomerang handlers
    for vtable_slot in [WeaponVtableSlot::WeaponOnAttackLog, WeaponVtableSlot::WeaponOnAttackMask] {
        let slot_index = vtable_slot as usize;
        let make_slot = || core::mem::transmute::<usize, WeaponVtableSlot>(slot_index);

        let boomerang_handler = smashline::get_original_weapon_vtable(*WEAPON_KIND_LINK_BOOMERANG, make_slot());
        if boomerang_handler != 0
            && boomerang_handler != smashline::get_original_weapon_vtable(falcon_punch_kind, make_slot())
        {
            smashline::replace_weapon_vtable(falcon_punch_kind, make_slot(), boomerang_handler);
            trace!("bird hit handler {} = the boomerang's", slot_index);
        }
    }
}