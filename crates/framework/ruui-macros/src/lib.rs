//! TODO make some sudo code for the layout and then start trying to make this work.
//! need to learn to a deeper level how the macros work properly rather than mashing together stuff
//! This project uses syn and quote to make the macros significantly more readable.
//! though by the looks of things this is basically the standard. If you are not familar with them,
//! https://docs.rs/syn/latest/syn/#example-of-a-derive-macro
//! https://docs.rs/quote/latest/quote/#example
//!
use proc_macro::{Span, TokenStream};
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{parse_macro_input, Error, ItemFn};

#[proc_macro_attribute]
pub fn component(attr: TokenStream, item: TokenStream) -> TokenStream {

    if !attr.is_empty() {
        return Error::new_spanned(TokenStream2::from(attr), "#[component] annotation doesnt accept arguments").to_compile_error().into();
    }

    let function = parse_macro_input!(item as ItemFn);

    if function.sig.asyncness.is_some() {
        return Error::new_spanned(&function.sig, "Async functions are not supported as components.\n\
        Please check the documentation on how to update the UI asynchronously.")
            .to_compile_error().into();
    }

    quote! {
        #[allow(non_snake_case)]
        #function
    }.into()
}