use proc_macro::TokenStream;
use syn::DeriveInput;
use quote::{format_ident, quote};

#[proc_macro_attribute]
pub fn poni_fn(_attr: TokenStream, _input: TokenStream) -> TokenStream {
    todo!()
}

fn attributes_includes_opaque(attrs: &Vec<syn::Attribute>) -> bool {
    for attr in attrs {
        if attr.path().is_ident("opaque") {
            return true;
        }
    }

    false
}

#[proc_macro_derive(Trace, attributes(opaque))]
pub fn derive_trace(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);

    let mut trace_calls = vec![];

    match input.data {
        syn::Data::Struct(data_struct) => {
            for (idx, field) in data_struct.fields.iter().enumerate() {
                // For any field that the user declares opaque, skip it.
                if attributes_includes_opaque(&field.attrs) { continue; }

                let ty = &field.ty;
                let ident = match field.ident.as_ref() {
                    Some(ident) => ident,
                    None => &format_ident!("{idx}")
                };
                trace_calls.push(quote! { <#ty as poni_rt2::gc::Trace>::visit(&self.#ident, collector); });
            }
        },
        syn::Data::Enum(data_enum) => {
            return syn::Error::new_spanned(data_enum.enum_token,
                "Cannot currently Trace an enum due to concurrency concerns.")
                .to_compile_error()
                .into();
        },
        syn::Data::Union(data_union) => {
            return syn::Error::new_spanned(data_union.union_token,
                "Cannot Trace a union.")
                .to_compile_error()
                .into();
        },
    }

    let type_name = input.ident;

    quote! {
        impl poni_rt2::gc::Trace for #type_name {
            fn visit(&self, collector: &mut poni_rt2::gc::Collector) {
                #(#trace_calls)*
            }
        }
    }.into()
}