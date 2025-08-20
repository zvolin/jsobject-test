use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Ident, Type};
use convert_case::{Case, Casing};

#[proc_macro_derive(JsObject)]
pub fn jsobject_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let name_str = name.to_string();
    let js_name = Ident::new(&format!("Js{name}"), input.ident.span());

    match input.data {
        Data::Struct(s) => {
            let Fields::Named(fields) = s.fields else {
                todo!()
            };
            let field_name: Vec<_> = fields
                .named
                .iter()
                .map(|f| f.ident.clone().unwrap())
                .collect();
            let js_field_name: Vec<_> = field_name.iter().map(|f| {
                    f.to_string().to_case(Case::Camel)
                })
                .collect();
            let field_type: Vec<_> = fields.named.iter().map(|f| f.ty.clone()).collect();

            let mut d_ts = "/**\n".to_string();
            d_ts.push_str(&format!(" * {name}\n"));
            d_ts.push_str(" */\n");
            d_ts.push_str(&format!("export interface {name} {{\n"));
            for (name, ty) in js_field_name.iter().zip(field_type.iter()) {
                let Type::Path(path) = ty else { todo!() };
                let ty = rust_to_ts_type(&path.path.get_ident().unwrap().to_string());
                d_ts.push_str(&format!("  {name}: {ty},\n"));
            }
            d_ts.push_str("}\n");

            quote! {
                #[wasm_bindgen::prelude::wasm_bindgen(typescript_custom_section)]
                const _: &str = #d_ts;

                #[wasm_bindgen::prelude::wasm_bindgen]
                extern "C" {
                    #[wasm_bindgen::prelude::wasm_bindgen(typescript_type = #name_str)]
                    pub type #js_name;


                    #(
                        #[wasm_bindgen(method, getter, js_name = #js_field_name)]
                        pub fn #field_name(this: &#js_name) -> #field_type;
                    )*
                }

                impl From<#name> for #js_name {
                    fn from(value: #name) -> #js_name {
                        let object = js_sys::Object::new();
                        #(
                            js_sys::Reflect::set(
                                &object,
                                &stringify!(#js_field_name).into(),
                                &value.#field_name.into(),
                            )
                            .expect("setting field on new object");
                        )*
                        wasm_bindgen::JsCast::unchecked_into(object)
                    }
                }

                impl TryFrom<#js_name> for #name {
                    type Error = &'static str;

                    fn try_from(value: #js_name) -> ::std::result::Result<Self, Self::Error> {
                        Ok(#name {
                        #(
                            #field_name: value.#field_name(),
                        )*
                        })
                    }
                }

                impl TryFrom<wasm_bindgen::JsValue> for #name {
                    type Error = &'static str;

                    fn try_from(value: wasm_bindgen::JsValue) -> ::std::result::Result<Self, Self::Error> {
                        let js: #js_name = wasm_bindgen::JsCast::dyn_into(value).map_err(|_| "invalid type")?;
                        js.try_into()
                    }
                }
            }
        }
        Data::Enum(_e) => todo!(),
        Data::Union(_u) => todo!(),
    }
    .into()
}

fn rust_to_ts_type(ty: &str) -> &'static str {
    match ty {
        "u8" | "u16" | "u32" | "i8" | "i16" | "i32" => "number",
        "u64" | "u128" | "i64" | "i128" => "bigint",
        "String" | "&str" | "Box<str>" | "Arc<str>" => "string",
        _ => todo!(),
    }
}
