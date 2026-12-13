use {
    smash::app::BattleObjectModuleAccessor,
    the_csk_collection_api::{self as csk, BoolType, Hash40Type, SignedByteType, StringType, UnsignedByteType},
};
use std::collections::HashMap;
use crate::util::{get_hash40, is_ronald, COSTUME_COUNT, COSTUME_FIRST_SLOT};


const DATABASE_HASH_NONE: u64 = 0x2302D482A;
const COLOR_START_INDEX_HASH: u64 = 0x11895f00fc;
const ORIGINAL_UI_CHARA_HASH: u64 = 0x160ab9eb98;

pub const SOUND_RAY: &str = "vc_captain_ronald_ray";
pub const SOUND_BOOK: &str = "se_captain_ronald_book";
pub const SOUND_COUNTER: &str = "se_captain_ronald_counter";
pub const SOUND_POSE: &str = "se_captain_ronald_pose";
pub const SOUND_POSE_LAST: &str = "se_captain_ronald_pose_last";
pub const SOUND_UP_POSES: [&str; 2] = ["se_captain_ronald_up_pose_a", "se_captain_ronald_up_pose_b"];

pub const SOUND_INTROS: [&str; 4] =
    ["se_captain_ronald_intro", "se_captain_ronald_intro2", "se_captain_ronald_intro3", "se_captain_ronald_intro4"];

pub const SOUND_GO_EX: &str = "se_captain_ronald_go_ex";
pub const SOUND_CHEESE: &str = "se_captain_ronald_cheese";
pub const SOUND_DOWN_TILT: &str = "se_captain_ronald_dtilt";
pub const SOUND_PARTY: &str = "se_captain_ronald_party";
pub const SOUND_GIRL_RUSH: &str = "se_captain_ronald_girl_rush";
pub const SOUND_GIRL_FINISH: &str = "se_captain_ronald_girl_finish";

const SOUND_ENTRIES: &[(&str, u32, u32)] = &[
    (SOUND_RAY, 4010, 34),
    (SOUND_INTROS[0], 2012, 54),
    (SOUND_GO_EX, 2012, 55),
    (SOUND_CHEESE, 2012, 56),
    (SOUND_DOWN_TILT, 2012, 57),
    (SOUND_PARTY, 2012, 58),
    (SOUND_GIRL_RUSH, 2012, 60),
    (SOUND_GIRL_FINISH, 2012, 61),
    (SOUND_INTROS[1], 2012, 62),
    (SOUND_INTROS[2], 2012, 63),
    (SOUND_INTROS[3], 2012, 64),
    (SOUND_BOOK, 2012, 65),
    (SOUND_COUNTER, 2012, 66),
    (SOUND_POSE, 2012, 67),
    (SOUND_POSE_LAST, 2012, 68),
    (SOUND_UP_POSES[0], 2012, 70),
    (SOUND_UP_POSES[1], 2012, 71),
];

const PARAM_FLOAT_GETTER_OFFSET: usize = 0x4e53e0;
const PARAM_GETTER_ORIGINAL_BYTES: [u8; 8] = [0x00, 0x1c, 0x40, 0xf9, 0x08, 0x00, 0x40, 0xf9];
const PARAM_GETTER_SKYLINE_STUB_BYTES: [u8; 8] = [0x51, 0x00, 0x00, 0x58, 0x20, 0x02, 0x1f, 0xd6];

pub const SET_BGM_VOLUME_OFFSET: usize = 0x1647180;

pub const GAME_VERSION_BYTES_1304: [u8; 48] = [
    0x01, 0x00, 0x23, 0x1e, 0x48, 0x71, 0x01, 0xd0, 0x02, 0x0d, 0x4e, 0xbd, 0x48, 0x71, 0x01, 0xd0, 0x21, 0x18, 0x22,
    0x1e, 0x02, 0x99, 0x45, 0xbd, 0x08, 0xe7, 0x01, 0xb0, 0x00, 0x9d, 0x47, 0xf9, 0x21, 0x08, 0x22, 0x1e, 0x22, 0x00,
    0x39, 0x1e, 0xe1, 0x03, 0x00, 0x32, 0x19, 0x9d, 0x36, 0x14,
];

pub const GAME_VERSION_BYTES_1305: [u8; 48] = [
    0x01, 0x00, 0x23, 0x1e, 0x48, 0x71, 0x01, 0xf0, 0x02, 0x0d, 0x4e, 0xbd, 0x48, 0x71, 0x01, 0xf0, 0x21, 0x18, 0x22,
    0x1e, 0x02, 0x99, 0x45, 0xbd, 0x08, 0xe7, 0x01, 0xd0, 0x00, 0x9d, 0x47, 0xf9, 0x21, 0x08, 0x22, 0x1e, 0x22, 0x00,
    0x39, 0x1e, 0xe1, 0x03, 0x00, 0x32, 0x2d, 0x9e, 0x36, 0x14,
];

static mut GAME_VERSION_CHECKED: bool = false;
static mut GAME_VERSION: Option<GameVersion> = None;


// ==================================================================================================

pub fn install() {
    install_csk();
    install_sound();
    install_params();
}


// character select
pub fn install_csk() {
    let ronald_chara_id = get_hash40("ui_chara_ronald");
    let captain_chara_id = get_hash40("ui_chara_captain");
    let captain_kind = get_hash40("fighter_kind_captain");
    let narration = "vc_narration_characall_ronald";
    let series_id = get_hash40("ui_series_mc");

    csk::add_series_db_entry_info(csk::SeriesDatabaseEntry {
        ui_series_id: series_id,
        clone_from_ui_series_id: Some(get_hash40("ui_series_fzero")),
        name_id: StringType::Overwrite(csk::CStrCSK::new("mc")),
        disp_order: SignedByteType::Overwrite(42),
        disp_order_sound: SignedByteType::Overwrite(42),
        save_no: SignedByteType::Overwrite(57),
        shown_as_series_in_directory: BoolType::Overwrite(true),
        is_dlc: BoolType::Overwrite(false),
        is_patch: BoolType::Overwrite(false),
        dlc_chara_id: Hash40Type::Overwrite(ronald_chara_id),
        is_use_amiibo_bg: BoolType::Overwrite(false),
    });

    let mut index_map: HashMap<u64, UnsignedByteType> = HashMap::new();
    for color in 0..COSTUME_COUNT {
        index_map.insert(get_hash40(&format!("c{:02}_index", color)), UnsignedByteType::Overwrite(0));
        index_map.insert(get_hash40(&format!("n{:02}_index", color)), UnsignedByteType::Overwrite(0));
        index_map.insert(get_hash40(&format!("c{:02}_group", color)), UnsignedByteType::Overwrite(0));
    }
    index_map.insert(COLOR_START_INDEX_HASH, UnsignedByteType::Overwrite(COSTUME_FIRST_SLOT as u8));

    let mut hash_map: HashMap<u64, Hash40Type> = HashMap::new();
    for color in 0..COSTUME_COUNT {
        hash_map.insert(
            get_hash40(&format!("characall_label_c{:02}", color)),
            Hash40Type::Overwrite(if color == 0 { get_hash40(narration) } else { DATABASE_HASH_NONE }),
        );
        hash_map.insert(
            get_hash40(&format!("characall_label_article_c{:02}", color)),
            Hash40Type::Overwrite(DATABASE_HASH_NONE),
        );
    }
    hash_map.insert(ORIGINAL_UI_CHARA_HASH, Hash40Type::Overwrite(captain_chara_id));

    csk::add_chara_db_entry_info(csk::CharacterDatabaseEntry {
        ui_chara_id: ronald_chara_id,
        clone_from_ui_chara_id: Some(captain_chara_id),
        name_id: StringType::Overwrite(csk::CStrCSK::new("ronald")),
        fighter_kind: Hash40Type::Overwrite(captain_kind),
        fighter_kind_corps: Hash40Type::Overwrite(captain_kind),
        ui_series_id: Hash40Type::Overwrite(series_id),
        fighter_type: Hash40Type::Overwrite(get_hash40("fighter_type_normal")),
        alt_chara_id: Hash40Type::Overwrite(DATABASE_HASH_NONE),
        shop_item_tag: Hash40Type::Overwrite(DATABASE_HASH_NONE),
        exhibit_year: csk::ShortType::Overwrite(1963),
        exhibit_day_order: csk::IntType::Overwrite(63100),
        ext_skill_page_num: SignedByteType::Overwrite(1),
        is_img_ext_skill_page0: BoolType::Overwrite(false),
        is_img_ext_skill_page1: BoolType::Overwrite(false),
        is_img_ext_skill_page2: BoolType::Overwrite(false),
        skill_list_order: SignedByteType::Overwrite(96),
        disp_order: SignedByteType::Optional(Some(95)),
        save_no: SignedByteType::Overwrite(11),
        chara_count: SignedByteType::Overwrite(1),
        can_select: BoolType::Overwrite(true),
        is_usable_soundtest: BoolType::Overwrite(false),
        is_called_pokemon: BoolType::Overwrite(false),
        is_mii: BoolType::Overwrite(false),
        is_boss: BoolType::Overwrite(false),
        is_hidden_boss: BoolType::Overwrite(false),
        is_dlc: BoolType::Overwrite(false),
        is_patch: BoolType::Overwrite(false),
        is_plural_message: BoolType::Overwrite(false),
        is_plural_narration: BoolType::Overwrite(false),
        is_article: BoolType::Overwrite(false),
        extra_flags: csk::IntType::Overwrite(0),
        has_multiple_face: BoolType::Overwrite(false),
        result_pf0: BoolType::Overwrite(true),
        result_pf1: BoolType::Overwrite(true),
        result_pf2: BoolType::Overwrite(true),
        color_num: UnsignedByteType::Overwrite(COSTUME_COUNT as u8),
        extra_index_maps: csk::UnsignedByteMap::Overwrite(index_map),
        extra_hash_maps: csk::Hash40Map::Overwrite(hash_map),
    });

    // css layout
    csk::add_chara_layout_db_entry_info(csk::CharacterLayoutDatabaseEntry {
        ui_layout_id: get_hash40("ui_chara_ronald_00"),
        clone_from_ui_layout_id: Some(get_hash40("ui_chara_captain_00")),
        ui_chara_id: Hash40Type::Overwrite(ronald_chara_id),
        chara_color: UnsignedByteType::Overwrite(0),
        ..Default::default()
    });

    csk::allow_ui_chara_hash_online(ronald_chara_id);
    csk::add_narration_characall_entry(narration);
    install_victory_jingle(ronald_chara_id);
}

fn install_victory_jingle(ronald_chara_id: u64) {
    const JINGLE_TONE: &str = "zz_ronald_victory";
    let stream_set_id = get_hash40("set_zz_ronald_victory");
    let info_id = get_hash40("info_zz_ronald_victory");
    let stream_id = get_hash40("stream_zz_ronald_victory");

    csk::add_bgm_db_entry_info(&csk::BgmDatabaseRootEntry {
        ui_bgm_id: get_hash40("ui_bgm_zz_ronald_victory"),
        clone_from_ui_bgm_id: Some(get_hash40("ui_bgm_zz01_f_dolly")),
        stream_set_id: Hash40Type::Overwrite(stream_set_id),
        ..Default::default()
    });

    csk::add_stream_set_entry_info(&csk::StreamSetEntry {
        stream_set_id,
        info0: Hash40Type::Overwrite(info_id),
        ..Default::default()
    });

    csk::add_assigned_info_entry_info(&csk::AssignedInfoEntry {
        info_id,
        stream_id: Hash40Type::Overwrite(stream_id),
        condition: Hash40Type::Overwrite(get_hash40("sound_condition_none")),
        condition_process: Hash40Type::Overwrite(get_hash40("sound_condition_process_add")),
        change_fadeout_frame: csk::IntType::Overwrite(60),
        menu_change_fadeout_frame: csk::IntType::Overwrite(60),
        ..Default::default()
    });

    csk::add_stream_property_entry_info(&csk::StreamPropertyEntry {
        stream_id,
        data_name0: StringType::Overwrite(csk::CStrCSK::new(JINGLE_TONE)),
        ..Default::default()
    });

    csk::add_new_bgm_property_entry(&smash_bgm_property::BgmPropertyEntry {
        stream_name: hash40::Hash40::new(JINGLE_TONE),
        loop_start_ms: 0,
        loop_start_sample: 0,
        loop_end_ms: 0,
        loop_end_sample: 0,
        duration_ms: 10036,
        duration_sample: 481755,
    });

    csk::set_fighter_jingle(ronald_chara_id, JINGLE_TONE);
}

pub fn install_sound() {
    for &(name, nus3bank_id, tone_id) in SOUND_ENTRIES {
        the_csk_collection_api::add_new_sli_entry(&smash_sli::SliEntry {
            tone_name: hash40::Hash40::new(name),
            nus3bank_id,
            tone_id,
        });
    }
}


// movement params
pub fn get_param_override(param_type: u64) -> Option<f32> {
    let value = match param_type {
        // walk
        hash if hash == get_hash40("walk_speed_max") => 0.80,

        // dash and run
        hash if hash == get_hash40("dash_speed") => 3.15,
        hash if hash == get_hash40("run_speed_max") => 3.15,
        hash if hash == get_hash40("run_accel_mul") => 3.15,
        hash if hash == get_hash40("run_accel_add") => 3.15,

        // jumps
        hash if hash == get_hash40("jump_y") => 40.0,
        hash if hash == get_hash40("mini_jump_y") => 19.3,
        hash if hash == get_hash40("jump_aerial_y") => 31.2,

        // falling
        hash if hash == get_hash40("air_accel_y") => 0.10,
        hash if hash == get_hash40("air_speed_y_stable") => 1.60,
        hash if hash == get_hash40("dive_speed_y") => 2.56,

        // air drift
        hash if hash == get_hash40("air_speed_x_stable") => 1.27,
        hash if hash == get_hash40("jump_speed_x") => 1.27,
        hash if hash == get_hash40("jump_speed_x_max") => 3.30,

        // weight and landing
        hash if hash == get_hash40("weight") => 140.0,
        hash if hash == get_hash40("landing_attack_air_frame_n") => 3.0,
        hash if hash == get_hash40("landing_attack_air_frame_f") => 3.0,
        hash if hash == get_hash40("landing_attack_air_frame_lw") => 3.0,
        hash if hash == get_hash40("landing_attack_air_frame_b") => 3.0,
        _ => return None,
    };
    Some(value)
}

unsafe fn get_fighter_accessor(param_object: u64) -> *mut BattleObjectModuleAccessor {
    if param_object == 0 {
        return core::ptr::null_mut();
    }
    *((param_object as *const u64).add(1)) as *mut BattleObjectModuleAccessor
}

#[skyline::hook(offset = PARAM_FLOAT_GETTER_OFFSET)]
unsafe fn get_param_float_impl(param_object: u64, param_type: u64, param_hash: u64) -> f32 {
    if param_hash == 0 {
        if let Some(value) = get_param_override(param_type) {
            if is_ronald(get_fighter_accessor(param_object)) {
                return value;
            }
        }
    }
    original!()(param_object, param_type, param_hash)
}

fn is_hook_site_valid(text_address: usize, offset: usize) -> bool {
    let byte_count = PARAM_GETTER_ORIGINAL_BYTES.len();
    let bytes = unsafe { core::slice::from_raw_parts((text_address + offset) as *const u8, byte_count) };
    bytes == PARAM_GETTER_ORIGINAL_BYTES || bytes == PARAM_GETTER_SKYLINE_STUB_BYTES
}

pub fn install_params() {
    let Some((text_address, _game_version)) = get_current_game() else {
        crate::util::debug_print("[ronald] params: unknown game version, movement hook off (Falcon movement)");
        return;
    };
    let is_valid = is_hook_site_valid(text_address, PARAM_FLOAT_GETTER_OFFSET);
    #[cfg(feature = "trace")]
    crate::util::debug_print(&format!("[ronald] params: game {:?} float hook {}", _game_version, is_valid));
    if is_valid {
        skyline::install_hooks!(get_param_float_impl);
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameVersion {
    V1304,
    V1305,
}

pub fn get_game_version(bytes: &[u8]) -> Option<GameVersion> {
    if bytes == GAME_VERSION_BYTES_1304 {
        Some(GameVersion::V1304)
    } else if bytes == GAME_VERSION_BYTES_1305 {
        Some(GameVersion::V1305)
    } else {
        None
    }
}

pub fn get_current_game() -> Option<(usize, GameVersion)> {
    let text_address = unsafe { skyline::hooks::getRegionAddress(skyline::hooks::Region::Text) } as usize;
    if text_address == 0 {
        return None;
    }
    unsafe {
        if !GAME_VERSION_CHECKED {
            let bytes = core::slice::from_raw_parts(
                (text_address + SET_BGM_VOLUME_OFFSET) as *const u8,
                GAME_VERSION_BYTES_1304.len(),
            );
            GAME_VERSION = get_game_version(bytes);
            GAME_VERSION_CHECKED = true;
        }
        GAME_VERSION.map(|game_version| (text_address, game_version))
    }
}