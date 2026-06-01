use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{ImplItem, ImplItemFn, ItemFn, ItemImpl, Path, Type, parse_macro_input, parse_quote};

/// `#[profile]` — tag a function or method as a profiling scope.
///
/// The body is wrapped in a `puffin` scope (in-app flame chart) and
/// a `tracing` span (vor's configured sink), both named after
/// the function. `const fn`s are left untouched. For a whole `impl`
/// at once, use [`macro@all_functions`].
#[proc_macro_attribute]
pub fn profile(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let as_impl_fn = item.clone();
    if let Ok(mut function) = syn::parse::<ItemFn>(item) {
        if function.sig.constness.is_some() {
            return quote!(#function).into();
        }
        let prelude = scope_prelude(&function.sig.ident.to_string());
        let body = &function.block;
        *function.block = parse_quote!({ #prelude #body });
        return quote!(#function).into();
    }
    if let Ok(mut method) = syn::parse::<ImplItemFn>(as_impl_fn) {
        if method.sig.constness.is_some() {
            return quote!(#method).into();
        }
        let prelude = scope_prelude(&method.sig.ident.to_string());
        let body = &method.block;
        method.block = parse_quote!({ #prelude #body });
        return quote!(#method).into();
    }
    quote!(compile_error!("vor::profile expects a function or method");).into()
}

/// `#[all_functions]` — profile every method in an `impl` block.
///
/// Each scope is named `Type::method` (or `<Type as Trait>::method`
/// for a trait impl). `const fn`s and methods tagged
/// [`macro@skip`] are left untouched.
#[proc_macro_attribute]
pub fn all_functions(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut block = parse_macro_input!(item as ItemImpl);
    let self_name = short_type_name(&block.self_ty);
    let trait_name = block
        .trait_
        .as_ref()
        .map(|(_, path, _)| short_path_name(path));

    for item in &mut block.items {
        let ImplItem::Fn(method) = item else {
            continue;
        };
        if method.sig.constness.is_some() || is_skipped(method) {
            continue;
        }
        let label = match &trait_name {
            Some(trait_name) => format!("<{self_name} as {trait_name}>::{}", method.sig.ident),
            None => format!("{self_name}::{}", method.sig.ident),
        };
        let prelude = scope_prelude(&label);
        let body = &method.block;
        method.block = parse_quote!({ #prelude #body });
    }
    quote!(#block).into()
}

/// `#[skip]` — exclude a method from an enclosing [`macro@all_functions`].
///
/// A no-op on its own; [`macro@all_functions`] reads the marker and
/// then consumes the attribute.
#[proc_macro_attribute]
pub fn skip(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

/// The puffin + tracing (+ NVTX under `cuda`) scope openers shared
/// by every macro.
fn scope_prelude(name: &str) -> proc_macro2::TokenStream {
    quote! {
        ::vor::__priv_puffin::profile_scope!(#name);
        let __vor_span = ::vor::__priv_tracing::trace_span!(#name).entered();
        let __vor_nvtx = ::vor::__nvtx_range(#name);
    }
}

fn short_type_name(ty: &Type) -> String {
    match ty {
        Type::Path(path) => short_path_name(&path.path),
        other => other.to_token_stream().to_string(),
    }
}

fn short_path_name(path: &Path) -> String {
    path.segments.last().unwrap().ident.to_string()
}

fn is_skipped(method: &ImplItemFn) -> bool {
    method
        .attrs
        .iter()
        .filter_map(|attr| attr.path().segments.last())
        .any(|segment| segment.ident == "skip")
}
