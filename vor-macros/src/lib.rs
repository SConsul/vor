use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemFn, parse_macro_input};

/// `#[profile]` — tag a function as a profiling scope.
///
/// The expanded function opens both a `puffin` scope (named after
/// the function) for the in-app flame chart and a `tracing` span
/// for `vor`'s configured sink (Chrome-trace file on native,
/// DevTools timeline on web).
#[proc_macro_attribute]
pub fn profile(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemFn);
    let name = input.sig.ident.to_string();
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
    } = input;
    quote! {
        #(#attrs)*
        #vis #sig {
            ::vor::__priv_puffin::profile_scope!(#name);
            let __vor_span =
                ::vor::__priv_tracing::trace_span!(#name).entered();
            #block
        }
    }
    .into()
}
