use proc_macro2::TokenStream;
use quote::quote;
use syn::{Fields, Generics, Ident, Type};

// TODO: come up with better name.
pub fn generics_with_where_clauses(generics: &Generics) -> TokenStream {
    let gs = generics
        .params
        .iter()
        .map(|g| quote! {#g: lirpc::translatable::Translatable});

    quote! { <#(#gs),*> }
}

// TODO: come up with better name.
pub fn get_type_of_type(generic_names: &[String], ty: &syn::Type) -> TokenStream {
    match ty {
        syn::Type::Path(path) => {
            if let Some(ident) = path.path.get_ident()
                && generic_names.contains(&ident.to_string())
            {
                let name = ident.to_string();
                quote! { lirpc::translatable::Type::Generic(#name.to_string()) }
            } else {
                quote! {
                    <#ty as lirpc::translatable::Translatable>::get_type()
                }
            }
        }
        ty => quote! {
            <#ty as lirpc::translatable::Translatable>::get_type()
        },
    }
}

pub enum CategorizedFields<'a> {
    Union,
    NamedFields(Vec<(&'a Ident, &'a Type)>),
    UnnamedFields(Vec<&'a Type>),
}

pub fn field_set_to_named_or_unnamed<'a>(fields: &'a Fields) -> CategorizedFields<'a> {
    let fields = fields
        .iter()
        .map(|f| (&f.ident, &f.ty))
        .collect::<Vec<(&Option<Ident>, &Type)>>();

    if fields.is_empty() {
        return CategorizedFields::Union;
    }

    match fields.iter().any(|(ident, _)| ident.is_some()) {
        true => CategorizedFields::NamedFields(
            fields
                .into_iter()
                .map(|(ident, ty)| {
                    (
                        ident
                            .as_ref()
                            .expect("named and unnamed fields cannot be mixed"),
                        ty,
                    )
                })
                .collect(),
        ),
        false => CategorizedFields::UnnamedFields(fields.into_iter().map(|(_, ty)| ty).collect()),
    }
}
