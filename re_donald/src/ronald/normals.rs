use {
    smash::{
        app::lua_bind::*,
        lib::lua_const::*,
        lua2cpp::L2CAgentBase,
        phx::Hash40,
    },
    smash_script::*,
    smashline::*,
};
use crate::util::*;


// fry trail textures
pub const FRY_TRAIL_TEXTURES: (&str, &str) = ("tex_ronald_fry_trail_1", "tex_ronald_fry_trail_2");

pub const FRY_TRAIL_FIRST_COSTUME: i32 = COSTUME_FIRST_SLOT + 1;
pub const FRY_TRAIL_COSTUME_TEXTURES: [(&str, &str); 7] = [
    ("tex_ronald_trail_c89_1", "tex_ronald_trail_c89_2"),
    ("tex_ronald_trail_c90_1", "tex_ronald_trail_c90_2"),
    ("tex_ronald_trail_c91_1", "tex_ronald_trail_c91_2"),
    ("tex_ronald_trail_c92_1", "tex_ronald_trail_c92_2"),
    ("tex_ronald_trail_c93_1", "tex_ronald_trail_c93_2"),
    ("tex_ronald_trail_c94_1", "tex_ronald_trail_c94_2"),
    ("tex_ronald_trail_c95_1", "tex_ronald_trail_c95_2"),
];

// fry trail shape
pub const FRY_TRAIL_NEAR_POINT: [f32; 3] = [0.35, 1.5, 0.05];
pub const FRY_TRAIL_FAR_POINT: [f32; 3] = [0.35, 16.8, 0.05];
pub const FRY_TRAIL_WIDTH: f32 = 1.4;

pub const FRY_TRAIL_WINDOWS: [(&str, f32, f32); 4] = [
    ("attack_s4_s", 17.0, 23.0),
    ("attack_s4_hi", 17.0, 23.0),
    ("attack_s4_lw", 17.0, 23.0),
    ("attack_air_f", 4.0, 14.0),
];

// fry trail state
pub const FRY_TRAIL_MIN_STATUS_FRAMES: i32 = 2;
pub static mut FRY_TRAIL_STATUS_AGE: [(i32, i32); MAX_PLAYERS] = [(-1, 0); MAX_PLAYERS];
pub static mut FRY_TRAIL_MOTION: [u64; MAX_PLAYERS] = [0; MAX_PLAYERS];
pub static mut FRY_TRAIL_STATUS: [i32; MAX_PLAYERS] = [0; MAX_PLAYERS];

// throw release frames
pub const THROW_F_RELEASE_FRAME: f32 = 25.0;
pub const THROW_B_RELEASE_FRAME: f32 = 43.0;
pub const THROW_HI_RELEASE_FRAME: f32 = 23.0;
pub const THROW_LW_RELEASE_FRAME: f32 = 30.0;

// ======================================================================================================

pub fn install() {
    use Priority::Low as LowPriority;
    let mut agent = Agent::new("captain");
    agent.set_costume(costumes());

    let move_scripts: &[(&str, AcmdFunction, AcmdFunction)] = &[
        ("attack11", game_attack11, sound_attack11),
        ("attack12", game_attack12, sound_attack12),
        ("attack13", game_attack13, sound_attack13),
        ("attackdash", game_attackdash, sound_attackdash),
        ("attacks3", game_attacks3, sound_attacks3),
        ("attacks3hi", game_attacks3, sound_attacks3),
        ("attacks3lw", game_attacks3, sound_attacks3),
        ("attacklw3", game_attacklw3, sound_attacklw3),
        ("attacks4", game_attacks4, sound_attacks4),
        ("attacks4hi", game_attacks4, sound_attacks4),
        ("attacks4lw", game_attacks4, sound_attacks4),
        ("attackhi4", game_attackhi4, sound_attackhi4),
        ("attacklw4", game_attacklw4, sound_attacklw4),
        ("attackairn", game_attackairn, sound_attackairn),
        ("attackairf", game_attackairf, sound_attackairf),
        ("attackairlw", game_attackairlw, sound_attackairlw),
        ("attackairb", game_attackairb, sound_attackairb),
        ("throwf", game_throwf, sound_throwf),
        ("throwb", game_throwb, sound_throwb),
        ("throwhi", game_throwhi, sound_throwhi),
        ("throwlw", game_throwlw, sound_throwlw),
    ];
    for (script_name, game_script, sound_script) in move_scripts {
        let effect_script: AcmdFunction = if script_name.starts_with("attacks4") { effect_attacks4 } else { script_blank };
        agent
            .game_acmd(format!("game_{}", script_name).as_str(), *game_script, LowPriority)
            .sound_acmd(format!("sound_{}", script_name).as_str(), *sound_script, LowPriority)
            .effect_acmd(format!("effect_{}", script_name).as_str(), effect_script, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }

    // run dust effect
    agent.effect_acmd("effect_run", effect_run, LowPriority);

    for script_name in ["entryr", "entryl"] {
        agent
            .game_acmd(format!("game_{}", script_name).as_str(), crate::ronald::final_smash::entry_game, LowPriority)
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .sound_acmd(format!("sound_{}", script_name).as_str(), sound_entry, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }

    // taunts
    agent
        .game_acmd("game_appeallwl", game_appeallw, LowPriority)
        .game_acmd("game_appeallwr", game_appeallw, LowPriority);

    for script_name in ["appealhil", "appealhir", "appealsl", "appealsr"] {
        let taunt_sound_script: AcmdFunction = if script_name.starts_with("appeals") { sound_appeals } else { script_blank };
        agent
            .game_acmd(format!("game_{}", script_name).as_str(), script_blank, LowPriority)
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .sound_acmd(format!("sound_{}", script_name).as_str(), taunt_sound_script, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }

    for script_name in ["appeallwl", "appeallwr"] {
        agent
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .sound_acmd(format!("sound_{}", script_name).as_str(), sound_appeallw, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }

    // parry perfect shield
    agent.sound_acmd("sound_justshieldoff", sound_justshieldoff, LowPriority);

    // win screen poses
    for script_name in ["win1", "win2", "win3"] {
        agent.sound_acmd(format!("sound_{}", script_name).as_str(), script_blank, LowPriority);
    }

    for script_name in ["win1", "win1wait", "win2", "win2wait"] {
        agent
            .game_acmd(format!("game_{}", script_name).as_str(), script_blank, LowPriority)
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }

    // smash attacks
    for script_name in ["attacks4charge", "attackhi4charge", "attacklw4charge"] {
        agent
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .sound_acmd(format!("sound_{}", script_name).as_str(), script_blank, LowPriority);
    }

    // win 3 final
    agent.game_acmd("game_win3", script_blank, LowPriority).game_acmd("game_win3wait", script_blank, LowPriority);
    for script_name in ["win3", "win3wait"] {
        agent
            .effect_acmd(format!("effect_{}", script_name).as_str(), script_blank, LowPriority)
            .expression_acmd(format!("expression_{}", script_name).as_str(), script_blank, LowPriority);
    }
    agent.install();
}


// jabs
pub unsafe extern "C" fn game_attack11(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 5.0) {
        set_capsule_hitbox(agent, 0, Hit::punch(2.5, 361, 100, 0).link().lag(1.0), 8.6, 11.9, 12.2, 11.9, 2.8);
    }
    if wait_frame(agent, 7.0) {
        clear_hitboxes(agent);
    }

    if wait_frame(agent, 8.0) {
        set_capsule_hitbox(agent, 0, Hit::punch(3.0, 361, 100, 0).link().lag(1.2), 8.6, 11.9, 12.6, 11.9, 3.0);
    }

    // allow jab 2
    if wait_frame(agent, 10.0) {
        clear_hitboxes(agent);
        set_flag_on(agent, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_COMBO);
    }
}

pub unsafe extern "C" fn game_attack12(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 4.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(2.5, 361, 100, 0).link().lag(1.0).sound_small(), 3.6, 9.2, 10.7, 9.2, 2.6);
    }
    if wait_frame(agent, 5.0) {
        clear_hitboxes(agent);
    }
    if wait_frame(agent, 6.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(2.5, 361, 100, 0).link().lag(1.2).sound_small(), 3.6, 9.2, 11.0, 9.2, 2.8);
    }
    if wait_frame(agent, 8.0) {
        clear_hitboxes(agent);
        set_flag_on(agent, *FIGHTER_STATUS_ATTACK_FLAG_ENABLE_COMBO);
    }
}

pub unsafe extern "C" fn game_attack13(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 5.0) {
        set_capsule_hitbox(agent, 0, Hit::punch(6.5, 270, 85, 70).lag(1.6).sound_extra_large(), 8.1, 1.9, 8.1, 12.0, 3.4);
    }
    if wait_frame(agent, 8.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attack11(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 4.0) {
        play_sound(agent, "se_captain_swing_ll");
        play_sound(agent, "vc_captain_attack01");
    }
}

pub unsafe extern "C" fn sound_attack12(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 3.0) {
        play_sound(agent, "se_captain_swing_s");
        play_sound(agent, "vc_captain_attack02");
    }
}

pub unsafe extern "C" fn sound_attack13(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 3.0) {
        play_sound(agent, "se_captain_swing_m");
        play_sound(agent, "vc_captain_attack03");
    }
}


// dash attack
pub unsafe extern "C" fn game_attackdash(agent: &mut L2CAgentBase) {
    for hit_frame in [8.0f32, 10.0] {
        if wait_frame(agent, hit_frame) {
            set_capsule_hitbox(agent, 0, Hit::punch(3.5, 361, 100, 0).link().lag(1.0), 6.0, 2.4, 9.5, 11.0, 3.8);
        }
        if wait_frame(agent, hit_frame + 1.0) {
            clear_hitboxes(agent);
        }
    }

    // launcher
    if wait_frame(agent, 12.0) {
        set_capsule_hitbox(agent, 0, Hit::punch(9.5, 40, 80, 75).lag(1.7).sound_extra_large(), 6.0, 2.4, 10.0, 11.0, 4.0);
    }
    if wait_frame(agent, 15.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attackdash(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 7.0) {
        play_sound(agent, "se_captain_swing_m");
        play_sound(agent, "vc_captain_attack04");
    }
}


// tilts
pub unsafe extern "C" fn game_attacks3(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        crate::props::set_fries_box_held(agent.module_accessor);
        crate::props::drop_old_fries(agent.module_accessor);
    }

    // clumps fix
    for clump_index in 0..crate::props::FRIES_CLUMP_COUNT {
        if wait_frame(agent, 22.0 + clump_index as f32) {
            crate::props::spawn_fries(agent.module_accessor, clump_index);
        }
    }
}

pub unsafe extern "C" fn sound_attacks3(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, "vc_captain_001");
    }
    if wait_frame(agent, 20.0) {
        play_sound(agent, "se_captain_special_N04");
    }
}

pub unsafe extern "C" fn game_attacklw3(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 15.0) {
        set_capsule_hitbox(agent, 0, Hit::punch(3.5, 361, 100, 0).link().lag(1.0).hit_downed(), 5.0, 2.5, 12.0, 2.0, 3.2);
    }
    if wait_frame(agent, 16.0) {
        clear_hitboxes(agent);
    }

    // launcher and cheese
    if wait_frame(agent, 17.0) {
        set_capsule_hitbox(agent, 0, Hit::punch(7.0, 85, 70, 70).sound_large().hit_downed(), 5.0, 2.5, 12.5, 2.0, 3.4);
        crate::props::spawn_cheese(agent.module_accessor);
    }
    if wait_frame(agent, 20.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attacklw3(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, crate::hooks::SOUND_DOWN_TILT);
    }
    if wait_frame(agent, 14.0) {
        play_sound(agent, "se_captain_swing_m");
    }
}

pub unsafe extern "C" fn game_attackhi4(agent: &mut L2CAgentBase) {
    let carry_hit = Hit::kick(3.5, 361, 100, 0).carry().lag(1.0);
    if wait_frame(agent, 11.0) {
        set_capsule_hitbox(agent, 0, carry_hit, 5.0, 1.7, 7.2, 12.0, 3.4);
        carry(agent, 0, 7.0, 14.0, 3);
    }
    if wait_frame(agent, 12.0) {
        clear_hitboxes(agent);
    }

    if wait_frame(agent, 13.0) {
        set_capsule_hitbox(agent, 0, carry_hit, 6.0, 6.0, 7.2, 17.3, 3.4);
        carry(agent, 0, 7.0, 18.0, 3);
    }
    if wait_frame(agent, 14.0) {
        clear_hitboxes(agent);
    }

    // launcher
    if wait_frame(agent, 15.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(10.0, 88, 85, 60).lag(1.6).sound_extra_large(), 6.0, 8.0, 7.2, 20.0, 3.8);
    }
    if wait_frame(agent, 18.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attackhi4(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 10.0) {
        play_sound(agent, "se_captain_swing_l");
        play_sound(agent, "vc_captain_attack03");
    }
}


// smash attacks
pub unsafe extern "C" fn game_attacks4(agent: &mut L2CAgentBase) {
    let carry_hit = Hit::cut(3.0, 361, 100, 0).carry().lag(1.0).hit_downed();
    if wait_frame(agent, 16.0) {
        crate::props::set_fry_held(agent.module_accessor);
    }

    // carry hits
    if wait_frame(agent, 17.0) {
        set_capsule_hitbox(agent, 0, carry_hit, 5.0, 17.0, 11.0, 21.0, 4.0);
        carry(agent, 0, 15.0, 12.0, 1);
    }

    if wait_frame(agent, 18.0) {
        clear_hitboxes(agent);
        set_capsule_hitbox(agent, 0, carry_hit, 12.0, 11.0, 18.0, 16.0, 4.6);
        carry(agent, 0, 15.5, 6.0, 1);
    }

    if wait_frame(agent, 19.0) {
        clear_hitboxes(agent);
        set_capsule_hitbox(agent, 0, carry_hit, 12.0, 4.0, 17.0, 9.0, 5.1);
        carry(agent, 0, 16.6, 2.0, 1);
    }

    // ground finisher
    if wait_frame(agent, 20.0) {
        clear_hitboxes(agent);
        set_capsule_hitbox(agent, 0, Hit::cut(10.0, 361, 85, 70).lag(2.0).hit_downed(), 15.0, 2.8, 18.5, 2.8, 5.0);
    }
    if wait_frame(agent, 23.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attacks4(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 16.0) {
        play_sound(agent, "se_captain_swing_m");
        play_sound(agent, "vc_captain_002");
    }
}

pub unsafe extern "C" fn effect_attacks4(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 19.0) {
        macros::LANDING_EFFECT(
            agent,
            Hash40::new("sys_atk_smoke"),
            Hash40::new("top"),
            0,
            0,
            16,
            0,
            0,
            0,
            0.8,
            0,
            0,
            0,
            0,
            0,
            0,
            false,
        );
    }
}

pub unsafe extern "C" fn game_attacklw4(agent: &mut L2CAgentBase) {
    // back to front
    if wait_frame(agent, 6.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(3.5, 361, 100, 0).carry().lag(1.0), -11.0, 5.0, -4.0, 5.0, 3.0);
        carry(agent, 0, 10.0, 5.0, 2);
    }
    if wait_frame(agent, 7.0) {
        clear_hitboxes(agent);
    }

    if wait_frame(agent, 8.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(3.5, 361, 100, 0).link().lag(1.0), 4.0, 6.0, 14.5, 7.0, 2.8);
    }
    if wait_frame(agent, 9.0) {
        clear_hitboxes(agent);
    }

    // launcher
    if wait_frame(agent, 11.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(9.0, 35, 85, 65).lag(1.4).sound_large(), 5.0, 5.5, 16.5, 5.5, 3.2);
    }
    if wait_frame(agent, 14.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attacklw4(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 6.0) {
        play_sound(agent, "se_captain_swing_s");
        play_sound(agent, "vc_captain_attack05");
    }
}


// aerials
pub unsafe extern "C" fn game_attackairn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 4.0) {
        set_flag_on(agent, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }

    let link_hit = Hit::kick(2.5, 361, 100, 0).link().lag(1.0);
    for hit_frame in [6.0f32, 8.0] {
        if wait_frame(agent, hit_frame) {
            set_capsule_hitbox(agent, 0, link_hit, 0.0, 9.0, 10.0, 9.0, 3.2);
            set_capsule_hitbox(agent, 1, link_hit, 0.0, 9.0, -13.0, 9.2, 3.2);
        }
        if wait_frame(agent, hit_frame + 1.0) {
            clear_hitboxes(agent);
        }
    }

    // finisher
    if wait_frame(agent, 10.0) {
        let hit_data = Hit::kick(6.0, 50, 85, 55).lag(1.3);
        let mut back_hit = hit_data;
        back_hit.lr = *ATTACK_LR_CHECK_B;
        set_capsule_hitbox(agent, 0, hit_data, 0.0, 9.0, 10.5, 9.0, 3.4);
        set_capsule_hitbox(agent, 1, back_hit, 0.0, 9.0, -13.5, 9.2, 3.4);
    }
    if wait_frame(agent, 14.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn game_attackairf(agent: &mut L2CAgentBase) {
    let carry_hit = Hit::kick(3.0, 361, 100, 0).carry().lag(1.0);
    if wait_frame(agent, 1.0) {
        crate::props::set_fry_held(agent.module_accessor);
    }
    if wait_frame(agent, 3.0) {
        set_flag_on(agent, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }

    // behind
    if wait_frame(agent, 5.0) {
        set_capsule_hitbox(agent, 0, carry_hit, -8.7, 5.1, 1.3, 5.1, 5.9);
        carry(agent, 0, 3.0, 4.0, 3);
    }
    if wait_frame(agent, 7.0) {
        clear_hitboxes(agent);
    }

    // in front
    if wait_frame(agent, 8.0) {
        set_capsule_hitbox(agent, 0, carry_hit, 1.3, 5.1, 11.3, 5.1, 5.9);
        carry(agent, 0, 8.0, 3.0, 2);
    }
    if wait_frame(agent, 9.0) {
        clear_hitboxes(agent);
    }

    // launcher
    if wait_frame(agent, 10.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(9.0, 30, 85, 60).lag(1.4).sound_extra_large(), 1.3, 5.1, 12.0, 5.1, 6.2);
    }
    if wait_frame(agent, 13.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn game_attackairlw(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 4.0) {
        set_flag_on(agent, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
    for hit_frame in [7.0f32, 9.0] {
        if wait_frame(agent, hit_frame) {
            set_capsule_hitbox(agent, 0, Hit::kick(3.0, 361, 100, 0).link().lag(1.0), 6.0, 10.0, 8.5, 14.7, 4.2);
        }
        if wait_frame(agent, hit_frame + 1.0) {
            clear_hitboxes(agent);
        }
    }

    // spike
    if wait_frame(agent, 11.0) {
        set_capsule_hitbox(agent, 0, Hit::kick(8.0, 288, 70, 55).lag(1.4).sound_large(), 6.0, 10.0, 8.5, 14.7, 4.7);
    }
    if wait_frame(agent, 14.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn game_attackairb(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 4.0) {
        set_flag_on(agent, *FIGHTER_STATUS_ATTACK_AIR_FLAG_ENABLE_LANDING);
    }
    for hit_frame in [7.0f32, 9.0] {
        if wait_frame(agent, hit_frame) {
            set_capsule_hitbox(agent, 0, Hit::kick(3.0, 361, 100, 0).link().lag(1.0), -2.0, 10.0, -10.5, 11.5, 4.0);
        }
        if wait_frame(agent, hit_frame + 1.0) {
            clear_hitboxes(agent);
        }
    }

    // finisher
    if wait_frame(agent, 11.0) {
        let mut hit_data = Hit::kick(8.0, 361, 95, 45).lag(1.4).sound_large();
        hit_data.lr = *ATTACK_LR_CHECK_B;
        set_capsule_hitbox(agent, 0, hit_data, -2.0, 10.0, -11.5, 11.5, 4.4);
    }
    if wait_frame(agent, 15.0) {
        clear_hitboxes(agent);
    }
}

pub unsafe extern "C" fn sound_attackairn(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 5.0) {
        play_sound(agent, "se_captain_swing_m");
        play_sound(agent, "vc_captain_attack01");
    }
}

pub unsafe extern "C" fn sound_attackairf(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 4.0) {
        play_sound(agent, "se_captain_swing_m");
        play_sound(agent, "vc_captain_attack04");
    }
}

pub unsafe extern "C" fn sound_attackairlw(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 6.0) {
        play_sound(agent, "se_captain_swing_s");
        play_sound(agent, "vc_captain_attack03");
    }
}

pub unsafe extern "C" fn sound_attackairb(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 6.0) {
        play_sound(agent, "se_captain_swing_m");
        play_sound(agent, "vc_captain_attack02");
    }
}


// throw helpers
pub unsafe fn set_throw_attack(
    agent: &mut L2CAgentBase,
    damage: f32,
    angle: u64,
    knockback_growth: i32,
    base_knockback: i32,
) {
    if macros::is_excute(agent) {
        macros::ATTACK_ABS(
            agent,
            *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW,
            0,
            damage,
            angle,
            knockback_growth,
            0,
            base_knockback,
            0.0,
            1.0,
            *ATTACK_LR_CHECK_F,
            0.0,
            true,
            Hash40::new("collision_attr_normal"),
            *ATTACK_SOUND_LEVEL_S,
            *COLLISION_SOUND_ATTR_NONE,
            *ATTACK_REGION_THROW,
        );
        macros::ATTACK_ABS(
            agent,
            *FIGHTER_ATTACK_ABSOLUTE_KIND_CATCH,
            0,
            3.0,
            361,
            100,
            0,
            60,
            0.0,
            1.0,
            *ATTACK_LR_CHECK_F,
            0.0,
            true,
            Hash40::new("collision_attr_normal"),
            *ATTACK_SOUND_LEVEL_S,
            *COLLISION_SOUND_ATTR_NONE,
            *ATTACK_REGION_THROW,
        );
    }
}

pub unsafe fn release_throw(agent: &mut L2CAgentBase) {
    let module_accessor = agent.module_accessor;
    let target = WorkModule::get_int64(module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT);
    let hit_group = WorkModule::get_int64(module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_GROUP);
    let hit_number = WorkModule::get_int64(module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_HIT_NO);
    macros::ATK_HIT_ABS(
        agent,
        *FIGHTER_ATTACK_ABSOLUTE_KIND_THROW,
        Hash40::new("throw"),
        target,
        hit_group,
        hit_number,
    );
}

pub unsafe fn hit_thrown_opponent(agent: &mut L2CAgentBase, damage: f32) {
    if !macros::is_excute(agent) {
        return;
    }
    let module_accessor = agent.module_accessor;
    let battle_object_id = WorkModule::get_int64(module_accessor, *FIGHTER_STATUS_THROW_WORK_INT_TARGET_OBJECT) as u32;
    if battle_object_id == 0 || !smash::app::sv_battle_object::is_active(battle_object_id) {
        return;
    }
    let victim = smash::app::sv_battle_object::module_accessor(battle_object_id);
    DamageModule::add_damage(victim, damage * crate::ronald::systems::pinch::mul(module_accessor), 0);
    spawn_effect(victim, "sys_hit_normal", [0.0, 10.0, 0.0], 0.8);
    play_sound(agent, "se_common_kick_hit_m");
}


// throws
pub unsafe extern "C" fn game_throwf(agent: &mut L2CAgentBase) {
    set_throw_attack(agent, 7.0, 45, 75, 65);
    if wait_frame(agent, 6.0) {
        hit_thrown_opponent(agent, 3.0);
    }
    if wait_frame(agent, THROW_F_RELEASE_FRAME) {
        release_throw(agent);
    }
}

pub unsafe extern "C" fn game_throwb(agent: &mut L2CAgentBase) {
    set_throw_attack(agent, 12.0, 45, 75, 70);
    if wait_frame(agent, THROW_B_RELEASE_FRAME) {
        macros::REVERSE_LR(agent);
        release_throw(agent);
    }
}

pub unsafe extern "C" fn game_throwhi(agent: &mut L2CAgentBase) {
    set_throw_attack(agent, 9.0, 90, 75, 70);
    if wait_frame(agent, THROW_HI_RELEASE_FRAME) {
        release_throw(agent);
    }
}

pub unsafe extern "C" fn game_throwlw(agent: &mut L2CAgentBase) {
    set_throw_attack(agent, 8.0, 75, 40, 60);
    if wait_frame(agent, THROW_LW_RELEASE_FRAME) {
        release_throw(agent);
    }
}

pub unsafe fn play_throw_sound(agent: &mut L2CAgentBase, release_frame: f32) {
    if wait_frame(agent, 2.0) {
        play_sound(agent, "vc_captain_003");
    }
    if wait_frame(agent, release_frame) {
        play_sound(agent, "se_captain_attack100_01");
        play_sound(agent, "se_captain_attack100_02");
    }
}

pub unsafe extern "C" fn sound_throwf(agent: &mut L2CAgentBase) {
    play_throw_sound(agent, THROW_F_RELEASE_FRAME);
}

pub unsafe extern "C" fn sound_throwb(agent: &mut L2CAgentBase) {
    play_throw_sound(agent, THROW_B_RELEASE_FRAME);
}

pub unsafe extern "C" fn sound_throwhi(agent: &mut L2CAgentBase) {
    play_throw_sound(agent, THROW_HI_RELEASE_FRAME);
}

pub unsafe extern "C" fn sound_throwlw(agent: &mut L2CAgentBase) {
    play_throw_sound(agent, THROW_LW_RELEASE_FRAME);
}


// taunts
pub unsafe extern "C" fn game_appeallw(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        crate::props::set_book_held(agent.module_accessor);
    }
}

pub unsafe extern "C" fn sound_appeals(agent: &mut L2CAgentBase) {
    let pose_count = 6;
    for pose_index in 0..pose_count {
        if wait_frame(agent, 1.0 + 60.0 * pose_index as f32) {
            let sound = if pose_index == pose_count - 1 { crate::hooks::SOUND_POSE_LAST } else { crate::hooks::SOUND_POSE };
            play_sound(agent, sound);
        }
    }
}

pub unsafe extern "C" fn sound_appeallw(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 2.0) {
        play_sound(agent, crate::hooks::SOUND_BOOK);
    }
}


// fry trail
pub unsafe fn get_fry_trail_textures(module_accessor: Boma) -> (&'static str, &'static str) {
    let costume_id = WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR);
    let costume_index = costume_id - FRY_TRAIL_FIRST_COSTUME;
    if (0..FRY_TRAIL_COSTUME_TEXTURES.len() as i32).contains(&costume_index) {
        FRY_TRAIL_COSTUME_TEXTURES[costume_index as usize]
    } else {
        FRY_TRAIL_TEXTURES
    }
}

pub unsafe fn update_fry_trail(agent: &mut L2CAgentBase) {
    let module_accessor = agent.module_accessor;
    let entry_id = entry(module_accessor);
    let motion_kind = MotionModule::motion_kind(module_accessor);
    let current_frame = MotionModule::frame(module_accessor);

    let status_kind = StatusModule::status_kind(module_accessor);
    if FRY_TRAIL_STATUS_AGE[entry_id].0 != status_kind {
        FRY_TRAIL_STATUS_AGE[entry_id] = (status_kind, 0);
    } else {
        FRY_TRAIL_STATUS_AGE[entry_id].1 += 1;
    }
    let status_age = FRY_TRAIL_STATUS_AGE[entry_id].1;

    let is_in_window = FRY_TRAIL_WINDOWS.iter().any(|&(motion_name, start_frame, end_frame)| {
        motion_kind == get_hash40(motion_name) && (start_frame..end_frame).contains(&current_frame)
    });
    let wants_trail = is_in_window
        && status_kind != *FIGHTER_STATUS_KIND_ATTACK_S4_HOLD
        && status_age >= FRY_TRAIL_MIN_STATUS_FRAMES;

    // trail drop behavior
    let previous_status = FRY_TRAIL_STATUS[entry_id];
    if wants_trail && FRY_TRAIL_MOTION[entry_id] != 0 && previous_status != status_kind {
        FRY_TRAIL_MOTION[entry_id] = 0;
        trace!("p{} fry trail restart (status {} -> {})", entry_id, previous_status, status_kind);
    }
    if wants_trail && FRY_TRAIL_MOTION[entry_id] == 0 {
        let textures = get_fry_trail_textures(module_accessor);
        macros::AFTER_IMAGE4_ON_arg29(
            agent,
            Hash40::new(textures.0),
            Hash40::new(textures.1),
            6,
            Hash40::new("haver"),
            FRY_TRAIL_NEAR_POINT[0],
            FRY_TRAIL_NEAR_POINT[1],
            FRY_TRAIL_NEAR_POINT[2],
            Hash40::new("haver"),
            FRY_TRAIL_FAR_POINT[0],
            FRY_TRAIL_FAR_POINT[1],
            FRY_TRAIL_FAR_POINT[2],
            true,
            Hash40::new("null"),
            Hash40::new("haver"),
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0,
            *EFFECT_AXIS_X,
            0,
            *TRAIL_BLEND_ALPHA,
            101,
            *TRAIL_CULL_NONE,
            FRY_TRAIL_WIDTH,
            0.1,
        );
        FRY_TRAIL_MOTION[entry_id] = motion_kind;
        FRY_TRAIL_STATUS[entry_id] = status_kind;
        trace!(
            "p{} fry trail on (motion {:#x} f{:.0} status {}, {} frames in it) costume c{} tex {}",
            entry_id,
            motion_kind,
            current_frame,
            status_kind,
            status_age,
            WorkModule::get_int(module_accessor, *FIGHTER_INSTANCE_WORK_ID_INT_COLOR),
            textures.0
        );
    } else if !wants_trail && FRY_TRAIL_MOTION[entry_id] != 0 {
        let is_natural_end = motion_kind == FRY_TRAIL_MOTION[entry_id]
            || crate::props::FORWARD_SMASH_MOTIONS.iter().any(|name| motion_kind == get_hash40(name));
        macros::AFTER_IMAGE_OFF(agent, if is_natural_end { 3 } else { 0 });
        FRY_TRAIL_MOTION[entry_id] = 0;
        trace!("p{} fry trail off ({})", entry_id, if is_natural_end { "end" } else { "cut" });
    }
}


// misc scripts
pub unsafe extern "C" fn sound_justshieldoff(agent: &mut L2CAgentBase) {
    if wait_frame(agent, 1.0) {
        play_sound(agent, "se_captain_swing_l_win03");
    }
}

pub unsafe extern "C" fn effect_run(agent: &mut L2CAgentBase) {
    for step_frame in [1.0, 6.0] {
        if wait_frame(agent, step_frame) {
            macros::FOOT_EFFECT(
                agent,
                Hash40::new("sys_dash_smoke"),
                Hash40::new("top"),
                0,
                0,
                -4,
                0,
                0,
                0,
                0.6,
                0,
                0,
                0,
                0,
                0,
                0,
                false,
            );
        }
    }
}

pub unsafe extern "C" fn sound_entry(agent: &mut L2CAgentBase) {
    if StatusModule::status_kind(agent.module_accessor) == *FIGHTER_STATUS_KIND_FINAL {
        return;
    }
    if wait_frame(agent, 5.0) {
        let intro_count = crate::hooks::SOUND_INTROS.len() as i32;
        let intro_index = smash::app::sv_math::rand(get_hash40("fighter"), intro_count) as usize;
        play_sound(agent, crate::hooks::SOUND_INTROS[intro_index]);
    }
}