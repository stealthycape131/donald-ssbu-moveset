// giant burger
pub const BIG_PART_SCALE: f32 = 1.4;
pub const BIG_PART_HEIGHTS: [f32; 4] = [0.0, 8.4 * BIG_PART_SCALE, 15.6 * BIG_PART_SCALE, 17.0 * BIG_PART_SCALE];
pub const BIG_BURGER_HEIGHT: f32 = 38.0 * BIG_PART_SCALE;
pub const BIG_BUN_RADIUS: f32 = 23.5 * BIG_PART_SCALE;

// happy set rush
pub const RUSH_CATCH_FRAMES: (f32, f32) = (3.0, 15.0);
pub const RUSH_BLOW_FRAME: f32 = 9.0;
pub const RUSH_CATCH_RANGE_Z: (f32, f32) = (-4.0, 24.0);
pub const RUSH_CATCH_RANGE_Y: (f32, f32) = (-8.0, 26.0);
pub const RUSH_PUSH_AHEAD: f32 = 9.0;
pub const RUSH_BLOW_DAMAGE: f32 = 5.0;
pub const RUSH_UPPERCUT_FRAME: f32 = 16.0;
pub const RUSH_HOLD_FRAME: f32 = 18.0;
pub const RUSH_UPPERCUT_DAMAGE: f32 = 8.0;

// victims launch
pub const LAUNCH_APEX_HEIGHT: f32 = 110.0;
pub const LAUNCH_APEX_MARGIN: f32 = 45.0;
pub const LAUNCH_RISE_FRAMES: i32 = 36;

// burger build sim
pub const ASSEMBLY_BUN_AHEAD: f32 = BIG_BUN_RADIUS + 8.5;
pub const BUN_SEARCH_TRIES: i32 = 8;
pub const BUN_SEARCH_STEP: f32 = 4.0;
pub const VICTIM_LIE_HEIGHT: f32 = 15.6 * BIG_PART_SCALE + 10.0;
pub const VICTIM_LIE_SPACING: f32 = 12.0;
pub const VICTIM_LIE_COLUMNS: usize = 4;
pub const MEAL_HEIGHT: f32 = 15.6 * BIG_PART_SCALE;
pub const MEAL_SPACING: f32 = 4.0;
pub const MEAL_DROP_GAP_FRAMES: i32 = 3;
pub const LETTUCE_HEIGHT: f32 = VICTIM_LIE_HEIGHT + 4.0;
pub const TOP_BUN_HEIGHT: f32 = LETTUCE_HEIGHT + 1.4 * BIG_PART_SCALE;
pub const DROP_HEIGHT: f32 = 80.0;
pub const DROP_FRAMES: i32 = 18;
pub const PUSH_FRAMES: i32 = 50;
pub const PUSH_DISTANCE: f32 = 50.0;
pub const PUSH_GIRL_BEHIND: f32 = BIG_BUN_RADIUS + 6.0;
pub const VICTIM_FALL_FRAMES: i32 = 9;
pub const VICTIM_BOUNCE_FRAMES: i32 = 24;
pub const VICTIM_LAND_DAMAGE: f32 = 4.0;
pub const CRUSH_DAMAGE: f32 = 4.0;

pub const ASSEMBLY_MEAL_FRAME: i32 = 50;
pub const ASSEMBLY_JINGLE_FRAME: i32 = 80;
pub const ASSEMBLY_POSE_FRAME: i32 = 72;
pub const ASSEMBLY_VICTIM_FALL_FRAME: i32 = 84;
pub const ASSEMBLY_LETTUCE_FRAME: i32 = 104;
pub const ASSEMBLY_TOP_BUN_FRAME: i32 = 114;
pub const ASSEMBLY_POINT_FRAME: i32 = 140;

// dragon install 
pub const DRAGON_INSTALL_START_FRAME: f32 = 10.0;
pub const DRAGON_INSTALL_START_RATE: f32 = 2.0;
pub const DRAGON_INSTALL_GO_FRAME: f32 = 100.0;
pub const MOTION_BLEND_FRAMES: f32 = 5.0;
pub const DRAGON_INSTALL_POSE_FRAME: f32 = 50.0;
pub const DRAGON_INSTALL_POSE_RATE: f32 = 1.2;
pub const DRAGON_INSTALL_POSE_END_FRAME: f32 = 112.0;

// time stop 
pub const POINT_TURN_FRAME: f32 = 14.0;
pub const POINT_HOLD_FRAME: f32 = 28.0;
pub const POINT_RATES: [f32; 3] = [0.6, 1.3, 0.5];
pub const POINT_AURA_FRAMES: i32 = 170;
pub const UNHAPPY_SET_BURST_HIT: (f32, u64, i32, i32) = (30.0, 80, 95, 90);

// hamburger da rise
pub const AIR_LEAP_FRAME: f32 = 36.0;
pub const AIR_RISE_HEIGHT: f32 = 70.0;
pub const AIR_RISE_FRAMES: i32 = 34;
pub const AIR_RISE_TOP_MARGIN: f32 = 50.0;
pub const AIR_RISE_FORWARD: f32 = 6.0;

// dive
pub const DIVE_HOLD_FRAME: f32 = 60.0;
pub const DIVE_LAND_FRAME: f32 = 72.0;
pub const DIVE_GRAVITY: f32 = 0.2;
pub const DIVE_MAX_VEL_Y: f32 = 5.0;
pub const DIVE_VEL_X: f32 = 0.45;
pub const DIVE_MAX_DISTANCE: f32 = 220.0;
pub const DIVE_FLOOR_REACH: f32 = 160.0;
pub const DIVE_BURGER_AHEAD: f32 = 4.0;
pub const DIVE_PIN_RANGE: f32 = BIG_BUN_RADIUS + 3.0;

// punches
pub const ARMS_UP_FRAMES: i32 = 80;
pub const PUNCH_FRAMES: i32 = 120;
pub const PUNCH_INTERVAL_FRAMES: i32 = 3;
pub const PUNCH_FIRST_FRAME: i32 = 1;
pub const PUNCH_DAMAGE: f32 = 0.6;
pub const HAMBURGER_DA_BURST_HIT: (f32, u64, i32, i32) = (18.0, 80, 90, 85);

// hop off
pub const HOP_VEL_Y: f32 = 1.4;
pub const HOP_VEL_X: f32 = -0.7;
pub const HOP_GRAVITY: f32 = 0.12;
pub const HOP_MIN_VEL_Y: f32 = -2.4;
pub const HOP_MAX_AIR_FRAMES: i32 = 70;
pub const HOP_AIR_HOLD_FRAME: f32 = 20.0;
pub const HOP_LAND_FRAME: f32 = 21.0;

// burst
pub const BURST_PIECE_FRAMES: i32 = 50;
pub const BURST_PIECE_GRAVITY: f32 = 0.14;
pub const BURST_HITBOX_FRAMES: i32 = 5;

// sounds
pub const SOUND_FLASH: &str = "se_captain_final_jingle";
pub const SOUND_CALL_GROUND: &str = "vc_captain_appeal03";
pub const SOUND_CALL_AIR: &str = "vc_captain_appeal02";
pub const SOUND_ARMS_UP_SHOUT: &str = "vc_captain_appeal01";
pub const SOUND_HIT: &str = "se_captain_special_N04_win01";
pub const SOUND_MEAL_JINGLE: &str = "se_captain_landing02_win02";
pub const SOUND_TOP_BUN: &str = "se_captain_final09";
pub const SOUND_POINT: &str = "se_captain_appear01";
pub const SOUND_PUNCHES_START: &str = "se_captain_appear02";
pub const SOUND_PUNCH: &str = "se_captain_final06";
pub const SOUND_LAST_PUNCH: &str = "se_captain_appear03";
pub const SOUND_FINISH: &str = "se_captain_appear04";
pub const SOUND_BURST: &str = "se_captain_final07";
pub const SOUND_METEOR: &str = "se_common_blowaway_meteor";
pub const SOUND_THUD: &str = "se_common_down_soil_l";
pub const SOUND_HEAVY_THUD: &str = "se_common_heavy_hit_l";