pub mod systems;
pub mod normals;
pub mod taunts;
pub mod specials;
pub mod final_smash;

pub fn install() {
    systems::install();
    normals::install();
    specials::install();
    final_smash::install_final_smash();
}
