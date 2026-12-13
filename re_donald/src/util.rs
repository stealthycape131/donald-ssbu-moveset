use {
    smash::{
        app::{self, lua_bind::*, BattleObjectModuleAccessor},
        lib::lua_const::*,
        lua2cpp::L2CAgentBase,
        phx::{Hash40, Vector2f, Vector3f},
    },
    smash_script::*,
};

pub type Boma = *mut BattleObjectModuleAccessor;

pub const MAX_PLAYERS: usize = 8;

pub const COSTUME_FIRST_SLOT: i32 = 88;
pub const COSTUME_COUNT: i32 = 8;
pub const COSTUME_SLOTS: core::ops::Range<i32> = COSTUME_FIRST_SLOT..COSTUME_FIRST_SLOT + COSTUME_COUNT;

pub const HIT_KNOCKBACK_MULTIPLIER: f32 = 0.88;
pub const ANGLE_LINK: u64 = 366;
pub const ANGLE_CARRY: u64 = 368;


// ============================================================================================================

pub fn costumes() -> Vec<usize> {
    COSTUME_SLOTS.map(|costume| costume as usize).collect()
}

pub unsafe fn is_ronald(module_accessor: Boma) -> bool {
    if module_accessor.is_null() {
        return false;
    }
    app::utility::get_category(&mut *module_accessor) == *BATTLE_OBJECT_CATEGORY_FIGHTER
        && app::utility::get_kind(&mut *module_accessor) == *FIGHTER_KIND_CAPTAIN
        && COSTUME_SLOTS.contains(&WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR))
}

pub unsafe fn entry(module_accessor: Boma) -> usize {
    WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID).clamp(0, MAX_PLAYERS as i32 - 1) as usize
}

pub unsafe fn get_motion_kind(module_accessor: Boma) -> u64 {
    MotionModule::motion_kind(module_accessor)
}

pub fn get_hash40(name: &str) -> u64 {
    smash::hash40(name)
}

pub unsafe fn is_grounded(module_accessor: Boma) -> bool {
    StatusModule::situation_kind(module_accessor) == *SITUATION_KIND_GROUND
}

pub unsafe fn get_damage_percent(module_accessor: Boma) -> f32 {
    DamageModule::damage(module_accessor, 0)
}

#[repr(C, align(16))]
struct AlignedVector {
    values: [f32; 4],
}

pub unsafe fn ray_hit(module_accessor: Boma, origin: Vector2f, direction: Vector2f) -> Option<Vector2f> {
    let mut result = AlignedVector { values: [0.0; 4] };
    let is_hit = GroundModule::ray_check_hit_pos(
        module_accessor,
        &origin,
        &direction,
        (&mut result as *mut AlignedVector).cast::<Vector2f>(),
        true,
    );
    if is_hit {
        Some(Vector2f { x: result.values[0], y: result.values[1] })
    } else {
        None
    }
}

pub unsafe fn get_joint_position(module_accessor: Boma, joint: &str) -> Vector3f {
    let mut result = AlignedVector { values: [0.0; 4] };
    ModelModule::joint_global_position(
        module_accessor,
        Hash40::new(joint),
        (&mut result as *mut AlignedVector).cast::<Vector3f>(),
        true,
    );
    Vector3f { x: result.values[0], y: result.values[1], z: result.values[2] }
}


// mugen based hitboxes
#[derive(Clone, Copy)]
pub struct Hit {
    pub dmg: f32,
    pub angle: u64,
    pub knockback_growth: i32,
    pub fixed_knockback: i32,
    pub base_knockback: i32,
    pub hitlag: f32,

    pub lr: i32,
    pub situation: i32,
    pub attribute: &'static str,
    pub sound_level: i32,
    pub sound_attribute: i32,
    pub region: i32,

    pub projectile: bool,
    pub rehit: i32,
}

impl Hit {
    pub unsafe fn base(
        dmg: f32,
        angle: u64,
        knockback_growth: i32,
        base_knockback: i32,
        sound_attribute: i32,
        region: i32,
    ) -> Self {
        Hit {
            dmg,
            angle,
            knockback_growth,
            fixed_knockback: 0,
            base_knockback,
            hitlag: 1.0,
            lr: *ATTACK_LR_CHECK_F,
            situation: *COLLISION_SITUATION_MASK_GA,
            attribute: "collision_attr_normal",
            sound_level: *ATTACK_SOUND_LEVEL_M,
            sound_attribute,
            region,
            projectile: false,
            rehit: 0,
        }
    }

    pub unsafe fn punch(dmg: f32, angle: u64, knockback_growth: i32, base_knockback: i32) -> Self {
        Self::base(dmg, angle, knockback_growth, base_knockback, *COLLISION_SOUND_ATTR_PUNCH, *ATTACK_REGION_PUNCH)
    }

    pub unsafe fn kick(dmg: f32, angle: u64, knockback_growth: i32, base_knockback: i32) -> Self {
        Self::base(dmg, angle, knockback_growth, base_knockback, *COLLISION_SOUND_ATTR_KICK, *ATTACK_REGION_KICK)
    }

    pub unsafe fn cut(dmg: f32, angle: u64, knockback_growth: i32, base_knockback: i32) -> Self {
        let mut hit_data = Self::base(
            dmg,
            angle,
            knockback_growth,
            base_knockback,
            *COLLISION_SOUND_ATTR_CUTUP,
            *ATTACK_REGION_SWORD,
        );
        hit_data.attribute = "collision_attr_cutup";
        hit_data.sound_level = *ATTACK_SOUND_LEVEL_L;
        hit_data
    }

    pub unsafe fn food(dmg: f32, angle: u64, knockback_growth: i32, base_knockback: i32) -> Self {
        let mut hit_data = Self::base(
            dmg,
            angle,
            knockback_growth,
            base_knockback,
            *COLLISION_SOUND_ATTR_PUNCH,
            *ATTACK_REGION_OBJECT,
        );
        hit_data.projectile = true;
        hit_data
    }

    pub unsafe fn link(mut self) -> Self {
        self.angle = ANGLE_LINK;
        self.fixed_knockback = 0;
        self.knockback_growth = 100;
        self.base_knockback = 30;
        self
    }

    pub unsafe fn carry(mut self) -> Self {
        self.angle = ANGLE_CARRY;
        self.fixed_knockback = 0;
        self.knockback_growth = 100;
        self.base_knockback = 30;
        self
    }

    pub fn rehit(mut self, frames: i32) -> Self {
        self.rehit = frames;
        self
    }

    pub fn lag(mut self, multiplier: f32) -> Self {
        self.hitlag = multiplier;
        self
    }

    pub fn fixed_knockback(mut self, knockback: i32) -> Self {
        self.fixed_knockback = knockback;
        self
    }

    pub unsafe fn lr_from_position(mut self) -> Self {
        self.lr = *ATTACK_LR_CHECK_POS;
        self
    }

    pub unsafe fn hit_downed(mut self) -> Self {
        self.situation = *COLLISION_SITUATION_MASK_GA_d;
        self
    }

    pub unsafe fn sound_small(mut self) -> Self {
        self.sound_level = *ATTACK_SOUND_LEVEL_S;
        self
    }

    pub unsafe fn sound_large(mut self) -> Self {
        self.sound_level = *ATTACK_SOUND_LEVEL_L;
        self
    }

    pub unsafe fn sound_extra_large(mut self) -> Self {
        self.sound_level = *ATTACK_SOUND_LEVEL_LL;
        self
    }
}

pub unsafe fn atk(
    agent: &mut L2CAgentBase,
    hitbox_id: u64,
    bone: &str,
    mut hit_data: Hit,
    size: f32,
    offset: [f32; 3],
    offset_end: Option<[f32; 3]>,
) {
    if !(ANGLE_LINK..=ANGLE_CARRY).contains(&hit_data.angle) && hit_data.fixed_knockback == 0 {
        hit_data.knockback_growth = (hit_data.knockback_growth as f32 * HIT_KNOCKBACK_MULTIPLIER).round() as i32;
        hit_data.base_knockback = (hit_data.base_knockback as f32 * HIT_KNOCKBACK_MULTIPLIER).round() as i32;
    }

    macros::ATTACK(
        agent,
        hitbox_id,
        0,
        Hash40::new(bone),
        hit_data.dmg,
        hit_data.angle,
        hit_data.knockback_growth,
        hit_data.fixed_knockback,
        hit_data.base_knockback,
        size,
        offset[0],
        offset[1],
        offset[2],
        offset_end.map(|end| end[0]),
        offset_end.map(|end| end[1]),
        offset_end.map(|end| end[2]),
        hit_data.hitlag,
        1.0,
        *ATTACK_SETOFF_KIND_ON,
        hit_data.lr,
        false,
        0.0,
        0.0,
        hit_data.rehit,
        hit_data.projectile,
        hit_data.projectile,
        false,
        false,
        !hit_data.projectile,
        hit_data.situation,
        *COLLISION_CATEGORY_MASK_ALL,
        *COLLISION_PART_MASK_ALL,
        false,
        Hash40::new(hit_data.attribute),
        hit_data.sound_level,
        hit_data.sound_attribute,
        hit_data.region,
    );
}

pub unsafe fn set_capsule_hitbox(
    agent: &mut L2CAgentBase,
    hitbox_id: u64,
    hit_data: Hit,
    start_x: f32,
    start_y: f32,
    end_x: f32,
    end_y: f32,
    radius: f32,
) {
    atk(agent, hitbox_id, "top", hit_data, radius, [0.0, start_y, start_x], Some([0.0, end_y, end_x]));
}

pub unsafe fn clear_hitboxes(agent: &mut L2CAgentBase) {
    AttackModule::clear_all(agent.module_accessor);
}

pub unsafe fn carry(agent: &mut L2CAgentBase, hitbox_id: u64, x: f32, y: f32, frames: u32) {
    if macros::is_excute(agent) {
        AttackModule::set_vec_target_pos(
            agent.module_accessor,
            hitbox_id as i32,
            Hash40::new("top"),
            &Vector2f { x, y },
            frames,
            false,
        );
    }
}


// script helpers
pub unsafe fn set_flag_on(agent: &mut L2CAgentBase, flag: i32) {
    if macros::is_excute(agent) {
        WorkModule::on_flag(agent.module_accessor, flag);
    }
}

pub unsafe fn wait_frame(agent: &mut L2CAgentBase, target_frame: f32) -> bool {
    app::sv_animcmd::frame(agent.lua_state_agent, target_frame);
    macros::is_excute(agent)
}

pub unsafe extern "C" fn script_blank(_agent: &mut L2CAgentBase) {}


// sounds and effects
pub fn get_sound_hash(name: &str) -> Hash40 {
    Hash40::new(&name.to_ascii_lowercase())
}

pub unsafe fn play_sound(agent: &mut L2CAgentBase, name: &str) {
    macros::PLAY_SE(agent, get_sound_hash(name));
}

pub unsafe fn play_sound_on_accessor(module_accessor: Boma, name: &str) {
    SoundModule::play_se(module_accessor, get_sound_hash(name), true, false, false, false, app::enSEType(0));
}

pub unsafe fn spawn_effect(module_accessor: Boma, name: &str, offset: [f32; 3], size: f32) {
    let position = Vector3f { x: offset[0], y: offset[1], z: offset[2] };
    let zero_vector = Vector3f { x: 0.0, y: 0.0, z: 0.0 };
    EffectModule::req_on_joint(
        module_accessor,
        Hash40::new(name),
        Hash40::new("top"),
        &position,
        &zero_vector,
        size,
        &zero_vector,
        &zero_vector,
        false,
        0,
        0,
        0,
    );
}


// test log
#[cfg(feature = "trace")]
mod trace_file {
    use std::io::Write;

    const TRACE_PATH: &str = "sd:/ronald_trace.txt";
    const TRACE_MAX_BYTES: u64 = 512 * 1024;

    pub fn start_trace() {
        let _ = std::fs::write(TRACE_PATH, "[ronald trace] plugin loaded\n");
    }

    pub fn trace(text: &str) {
        let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(TRACE_PATH) else {
            return;
        };
        if file.metadata().map(|metadata| metadata.len() > TRACE_MAX_BYTES).unwrap_or(false) {
            let _ = file.set_len(0);
            let _ = writeln!(file, "[ronald trace] restarted at 512 KB");
        }
        let _ = writeln!(file, "{}", text);
    }

    pub fn debug_print(text: &str) {
        let line = format!("{}\n", text);
        unsafe {
            core::arch::asm!("svc 0x27", inout("x0") line.as_ptr() as u64 => _, inout("x1") line.len() as u64 => _);
        }
    }
}

#[cfg(feature = "trace")]
pub use trace_file::*;

#[cfg(not(feature = "trace"))]
pub fn start_trace() {}

#[cfg(not(feature = "trace"))]
pub fn trace(_text: &str) {}

#[cfg(not(feature = "trace"))]
pub fn debug_print(_text: &str) {}