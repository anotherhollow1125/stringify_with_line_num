use proc_macro::TokenStream;
use syn::{Ident, parse_macro_input};

mod impls;

#[proc_macro_attribute]
pub fn stringify_with_line_num(attr: TokenStream, item: TokenStream) -> TokenStream {
    let name = parse_macro_input!(attr as Ident);

    impls::stringify_with_line_num(name, item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
