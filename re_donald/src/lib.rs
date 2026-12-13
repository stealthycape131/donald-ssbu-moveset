#![allow(clippy::missing_safety_doc, static_mut_refs, non_snake_case)]

// test log
macro_rules! trace {
    ($($t:tt)*) => {{
        #[cfg(feature = "trace")]
        { crate::util::trace(&format!($($t)*)); }
        #[cfg(not(feature = "trace"))]
        { if false { ::core::mem::drop(format!($($t)*)); } }
    }};
}


mod util;
mod hooks;
mod ronald;
mod props;


#[skyline::main(name = "ronald")]
pub fn main() {
    util::debug_print("[ronald] plugin loaded, costumes c88-c95");
    util::start_trace();
    hooks::install();
    props::setup();
    props::install();
    ronald::install();
}
