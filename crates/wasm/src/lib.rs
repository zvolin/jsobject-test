pub mod prelude {
    pub use wasm_macros::JsObject;

    pub use js_sys;
    pub use wasm_bindgen;
}

// use facet::Facet;
// #[cfg(target_arch = "wasm32")]
// use wasm_bindgen::prelude::*;

// #[derive(Facet)]
// pub struct Data {
//     #[facet(js_name = "jsx")]
//     pub x: i32,
// }

use prelude::*;

#[derive(Debug, JsObject)]
pub struct Abc {
    pub abc_def: u64,
}

#[wasm_bindgen::prelude::wasm_bindgen]
pub fn print_abc(abc: JsAbc) {
    let abc: Abc = abc.try_into().unwrap();
    web_sys::console::log_2(&"DUPAAAA".into(), &format!("{abc:#?}").into());
}

// #[cfg(target_arch = "wasm32")]
// #[wasm_bindgen]
// pub fn foo() -> String {
//     "Hello, world!".into()
// }

// /// Create a new javascript `Object` with given properties
// #[macro_export]
// macro_rules! make_object {
//     ($( $prop:expr => $val:expr ),+) => {{
//         let object = ::js_sys::Object::new();
//         $(
//             ::js_sys::Reflect::set(
//                 &object,
//                 &$prop.into(),
//                 &$val,
//             )
//             .expect("setting field on new object");
//         )+
//         object
//     }};
// }
