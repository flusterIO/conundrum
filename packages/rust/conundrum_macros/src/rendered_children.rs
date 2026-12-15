use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Type};

fn is_children(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.path.segments.last().is_some_and(|s| s.ident == "Children"))
}

pub fn derive(input: DeriveInput) -> TokenStream {
    let name = &input.ident;
    let fields = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(named) => &named.named,
            _ => return error(&input, "RenderedChildren needs named fields."),
        },
        _ => return error(&input, "RenderedChildren only works on structs."),
    };
    let rendered = format_ident!("{}Rendered", name);
    let vis = &input.vis;
    let template_attrs = input
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("doc") || a.path().is_ident("template"));

    let declarations = fields.iter().map(|f| {
        let field = &f.ident;
        let ty = &f.ty;
        if is_children(ty) {
            quote!(pub #field: String)
        } else {
            quote!(pub #field: #ty)
        }
    });
    let values = fields.iter().map(|f| {
        let field = &f.ident;
        if is_children(&f.ty) {
            quote!(#field: self.#field.render(std::sync::Arc::clone(&state))?)
        } else {
            quote!(#field: self.#field.clone())
        }
    });

    quote! {
        #[derive(Debug, Clone, askama::Template)]
        #(#template_attrs)*
        #vis struct #rendered {
            #(#declarations),*
        }

        impl #name {
            /// This value with its children rendered, ready to fill the template.
            pub fn to_rendered(
                &self,
                state: crate::lang::runtime::traits::conundrum_input::ArcState,
            ) -> crate::lang::runtime::state::conundrum_error_variant::ConundrumModalResult<#rendered> {
                Ok(#rendered {
                    #(#values),*
                })
            }
        }
    }
}

fn error(input: &DeriveInput, message: &str) -> TokenStream {
    syn::Error::new_spanned(&input.ident, message).to_compile_error()
}
