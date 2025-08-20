#![allow(unused)]

use facet::Facet;
use facet_pretty::FacetPretty;
use facet_reflect::{HasFields, Peek};
use wasm::prelude::*;
// use wasm::Data;

fn main() {
    let abc = wasm::Abc { abc: 1 };
    // let data = Data { x: 3 };
    // let it = Peek::new(&data).into_struct().unwrap();
    // for field in it.fields() {
    // println!("{:?}", field);
    // }
}
