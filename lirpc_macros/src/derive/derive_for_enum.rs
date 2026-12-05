use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::ItemEnum;

use crate::derive::util::{
    CategorizedFields, field_set_to_named_or_unnamed, generics_with_where_clauses, get_type_of_type,
};

pub fn derive_translatable_for_enum(item: ItemEnum) -> TokenStream {
    let name = item.ident.clone();
    let name_string = name.to_string();

    let gs = &item.generics;
    let gs_with_clauses = generics_with_where_clauses(&item.generics);

    let generic_names = item
        .generics
        .params
        .iter()
        .filter_map(|g| match g {
            syn::GenericParam::Type(g) => Some(g.ident.to_string()),
            _ => None,
        })
        .collect::<Vec<String>>();

    let generics = generic_names.iter().map(|g| quote! { #g.to_string() });

    let variant_tuples = item.variants.iter().map(|var| {
        let var_ident_string = var.ident.to_string();

        let fields = if var.fields.iter().any(|f| f.ident.is_some()) {
            let fs = var.fields.iter().map(|f| {
                let field_name = f
                    .ident
                    .as_ref()
                    .expect("field name should be guaranteed at this point")
                    .to_string();

                let get_type = get_type_of_type(&generic_names, &f.ty);

                quote! {
                    (#field_name.to_string(), #get_type)
                }
            });

            quote! {
                lirpc::type_definition::EnumVariantFields::Named(
                    std::vec![
                        #(#fs),*
                    ]
                )
            }
        } else {
            let fs = var
                .fields
                .iter()
                .map(|f| get_type_of_type(&generic_names, &f.ty));

            quote! {
                lirpc::type_definition::EnumVariantFields::Unnamed(
                    std::vec![
                        #(#fs),*
                    ]
                )
            }
        };

        quote! {
            lirpc::type_definition::EnumVariant {
                ident: #var_ident_string.to_string(),
                fields: #fields,
            }
        }
    });

    let serialize_variants = item.variants.iter().enumerate().map(|(idx, variant)| {
        let variant_ident = &variant.ident;

        let cat_fields = field_set_to_named_or_unnamed(&variant.fields);

        let field_unpacking = match &cat_fields {
            CategorizedFields::NamedFields(items) => {
                let identifiers = items.iter().map(|(ident, _ty)| ident);

                quote! { { #(#identifiers),* } }
            }
            CategorizedFields::UnnamedFields(items) => {
                let identifiers = items
                    .iter()
                    .enumerate()
                    .map(|(idx, _)| format_ident!("a{idx}"));

                quote! { ( #(#identifiers),* ) }
            }
        };

        let field_serializations = match &cat_fields {
            CategorizedFields::NamedFields(items) => items
                .iter()
                .map(|(ident, _ty)| {
                    quote! {
                        wrote += #ident.serialize_to_buffer(buffer)
                    }
                })
                .collect::<Vec<proc_macro2::TokenStream>>(),
            CategorizedFields::UnnamedFields(items) => items
                .iter()
                .enumerate()
                .map(|(idx, _)| {
                    let ident = format_ident!("a{idx}");
                    quote! {
                        wrote += #ident.serialize_to_buffer(buffer)
                    }
                })
                .collect::<Vec<proc_macro2::TokenStream>>(),
        };

        quote! {
            Self::#variant_ident #field_unpacking => {
                let mut wrote = #idx.serialize_to_buffer(buffer);

                #(#field_serializations;)*

                wrote
            }
        }
    });

    let deserialize_variants = item.variants.iter().enumerate().map(|(idx, variant)| {
        let idx: u64 = idx as u64;
        let variant_ident = &variant.ident;

        let cat_fields = field_set_to_named_or_unnamed(&variant.fields);

        let field_deserializations = match cat_fields {
            CategorizedFields::NamedFields(items) => {
                let per_field = items.iter().map(|(ident, ty)| {
                    quote! { #ident: {
                        let (read, value) =  #ty::deserialize_from_buffer(buffer)?;
                        buffer = lirpc::transportable::forward_buffer(buffer, read)?;

                        value
                    } }
                });

                quote! { { #(#per_field),* } }
            }
            CategorizedFields::UnnamedFields(items) => {
                let per_field = items.iter().map(|ty| {
                    quote! { {
                         let (read, value) =  #ty::deserialize_from_buffer(buffer)?;
                         buffer = lirpc::transportable::forward_buffer(buffer, read)?;

                         value
                    } }
                });

                quote! { ( #(#per_field),* ) }
            }
        };

        quote! {
            #idx => {
                let mut read = 0;

                let me = Self::#variant_ident #field_deserializations;

                Ok((read, me))
            }
        }
    });

    TokenStream::from(quote! {
        impl #gs_with_clauses lirpc::lirpc_type::LiRpcType for #name #gs {
            fn translate() -> lirpc::type_definition::TypeDefinition {
                lirpc::type_definition::TypeDefinition::Enum(std::boxed::Box::new(
                    lirpc::type_definition::EnumDefinition {
                        ident: #name_string.to_string(),
                        variants: std::vec![#(#variant_tuples),*],
                        generics: std::vec![#(#generics),*],
                    }
                ))
            }
        }

        impl #gs_with_clauses lirpc::translatable::Translatable for #name #gs {
            fn get_type() -> lirpc::translatable::Type {
                lirpc::translatable::Type::TypeRef(#name_string.to_string())
            }
        }

        impl #gs_with_clauses lirpc::transportable::Transportable for #name #gs {
            fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
                match self {
                    #(#serialize_variants),*
                }
            }

            fn deserialize_from_buffer(
                mut buffer: &[u8],
            ) -> Result<(usize, Self), lirpc::transportable::DeserializationError> {
                let (read, variant_idx) = u64::deserialize_from_buffer(buffer)?;
                buffer = lirpc::transportable::forward_buffer(buffer, read)?;

                match variant_idx {
                    #(#deserialize_variants),*
                    _ => Err(lirpc::transportable::DeserializationError::InvalidEnumVariant),
                }
            }

            fn serialize_to_json_value(&self) -> Result<lirpc::reexports::serde_json::Value, lirpc::transportable::SerializationError> {
                todo!()
            }

            fn deserialize_from_json_value(value: lirpc::reexports::serde_json::Value) -> Result<Self, lirpc::transportable::DeserializationError> {
                todo!()
            }
        }
    })
}
