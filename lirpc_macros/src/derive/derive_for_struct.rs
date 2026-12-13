use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{Index, ItemStruct};

use crate::derive::util::{
    field_set_to_named_or_unnamed, generics_with_where_clauses, get_type_of_type,
};

use super::util::CategorizedFields;

pub fn derive_translatable_for_struct(item: ItemStruct) -> TokenStream {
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

    let generic_strings = generic_names.iter().map(|g| quote! { #g.to_string() });

    let generic_types = item.generics.params.iter().map(|g| match g {
        syn::GenericParam::Type(g) => {
            let ident = &g.ident;
            quote! { #ident::get_type() }
        }
        g => panic!("Unsupported generic type {:?}", g.to_token_stream()),
    });

    let fields = if item.fields.iter().any(|f| f.ident.is_some()) {
        let fs = item.fields.iter().map(|f| {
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
            lirpc::type_definition::StructFields::Named(
                std::vec![
                    #(#fs),*
                ]
            )
        }
    } else {
        let fs = item
            .fields
            .iter()
            .map(|f| get_type_of_type(&generic_names, &f.ty));

        quote! {
            lirpc::type_definition::StructFields::Unnamed(
                std::vec![
                    #(#fs),*
                ]
            )
        }
    };

    let field_serialization_to_bytes =
        item.fields
            .iter()
            .enumerate()
            .map(|(idx, f)| match &f.ident {
                Some(ident) => quote! { self.#ident.serialize_to_buffer(buffer); },
                None => {
                    let index = Index::from(idx);
                    quote! {self.#index.serialize_to_buffer(buffer);}
                }
            });

    let cat_fields = field_set_to_named_or_unnamed(&item.fields);

    let field_deserialization_from_bytes = match &cat_fields {
        CategorizedFields::Union => {
            quote! {}
        }
        CategorizedFields::NamedFields(items) => {
            let fs = items
                .iter()
                .map(|(ident, ty)| {
                    quote! {
                        #ident: {
                            let (extra_read, val) = <#ty as lirpc::transportable::Transportable>::deserialize_from_buffer(buffer.get(read..).ok_or(lirpc::transportable::DeserializationError::UnexpectedEndOfBytes)?)?;
                            read += extra_read;
                            val
                        }
                    }
                });

            quote! { { #(#fs),* } }
        }
        CategorizedFields::UnnamedFields(items) => {
            let fs = items
                .iter()
                .map(|ty| {
                    quote! {
                        {
                            let (extra_read, val) = <#ty as lirpc::transportable::Transportable>::deserialize_from_buffer(buffer.get(read..).ok_or(lirpc::transportable::DeserializationError::UnexpectedEndOfBytes)?)?;
                            read += extra_read;
                            val
                        }
                    }
                });

            quote! { ( #(#fs),* ) }
        }
    };

    let field_serialization_to_json = match &cat_fields {
        CategorizedFields::Union => {
            quote! { lirpc::reexports::serde_json::json!([]) }
        }
        CategorizedFields::NamedFields(items) => {
            let fields = items.iter().map(
                |(ident, ty)| quote! { stringify!(#ident): <#ty as lirpc::transportable::Transportable>::serialize_to_json_value(&self.#ident)? },
            );

            quote! { lirpc::reexports::serde_json::json!({ #(#fields),* }) }
        }
        CategorizedFields::UnnamedFields(items) => {
            let fields = items.iter().enumerate().map(|(idx, ty)| {
                let index = Index::from(idx);
                quote! { <#ty as lirpc::transportable::Transportable>::serialize_to_json_value(&self.#index)? }
            });

            quote! { lirpc::reexports::serde_json::json!([ #(#fields),* ]) }
        }
    };

    let field_deserialization_to_json = match &cat_fields {
        CategorizedFields::Union => {
            quote! { Ok(Self) }
        }
        CategorizedFields::NamedFields(items) => {
            let fields = items.iter().map(
                |(ident, ty)| quote! { #ident: <#ty as lirpc::transportable::Transportable>::deserialize_from_json_value(
                    map.remove(stringify!(#ident))
                        .ok_or(lirpc::transportable::DeserializationError::MissingField(stringify!(#ident).to_string()))?
                )? },
            );

            quote! {
                let mut map = match value {
                    lirpc::reexports::serde_json::Value::Object(map) => map,
                    v => return Err(lirpc::transportable::DeserializationError::UnexpectedValueFound("Object".to_string(), v)),
                };

                Ok(Self { #(#fields),* })
            }
        }
        CategorizedFields::UnnamedFields(items) => {
            let fields = items.iter().enumerate().map(|(idx, ty)| {
                quote! {
                    <#ty as lirpc::transportable::Transportable>::deserialize_from_json_value(array.pop()
                        .ok_or(lirpc::transportable::DeserializationError::MissingField(stringify!(#idx).to_string()))?)?
                }
            });

            quote! {
                let mut array = match value {
                    lirpc::reexports::serde_json::Value::Array(a) => a,
                    v => return Err(lirpc::transportable::DeserializationError::UnexpectedValueFound("Array".to_string(), v)),
                };

                Ok(Self( #(#fields),* ))
            }
        }
    };

    TokenStream::from(quote! {
        impl #gs_with_clauses lirpc::lirpc_type::LiRpcType for #name #gs {
            fn translate() -> lirpc::type_definition::TypeDefinition {
                lirpc::type_definition::TypeDefinition::Struct(std::boxed::Box::new(
                    lirpc::type_definition::StructDefinition {
                        ident: #name_string.to_string(),
                        fields: #fields,
                        generics: std::vec![#(#generic_strings),*],
                    }
                ))
            }
        }

        impl #gs_with_clauses lirpc::translatable::Translatable for #name #gs {
            fn get_type() -> lirpc::translatable::Type {
                lirpc::translatable::Type::TypeRef(#name_string.to_string(), vec![#(#generic_types),*])
            }
        }

        impl #gs_with_clauses lirpc::transportable::Transportable for #name #gs {
            fn serialize_to_buffer(&self, buffer: &mut Vec<u8>) -> usize {
                let mut wrote = 0;

                #(#field_serialization_to_bytes;)*

                wrote
            }

            fn deserialize_from_buffer(
                buffer: &[u8],
            ) -> Result<(usize, Self), lirpc::transportable::DeserializationError> {
                let mut read = 0;

                let me = Self #field_deserialization_from_bytes;

                Ok((read, me))
            }

            fn serialize_to_json_value(&self) -> Result<lirpc::reexports::serde_json::Value, lirpc::transportable::SerializationError> {
                Ok(#field_serialization_to_json)
            }

            fn deserialize_from_json_value(value: lirpc::reexports::serde_json::Value) -> Result<Self, lirpc::transportable::DeserializationError> {
                #field_deserialization_to_json
            }
        }
    })
}
