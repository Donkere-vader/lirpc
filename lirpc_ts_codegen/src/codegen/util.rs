use lirpc::{
    translatable::Type,
    type_definition::{EnumVariant, EnumVariantFields},
};
use ts_codegen::ast::{Generic, r#type::Type as TsType};

pub fn rust_type_to_ts_type(rust_type: &Type) -> TsType {
    match rust_type {
        Type::I8
        | Type::I16
        | Type::I32
        | Type::I64
        | Type::I128
        | Type::U8
        | Type::U16
        | Type::U32
        | Type::U64
        | Type::U128 => TsType::Number,
        Type::String => TsType::String,
        Type::Bool => TsType::Boolean,
        Type::Generic(g) => TsType::Generic(Generic(g.to_string())),
        Type::TypeRef(ident, generics) => TsType::TypeRef(
            ident.to_string(),
            generics.iter().map(rust_type_to_ts_type).collect(),
        ),
        Type::Vec(ty) => TsType::Array(Box::new(rust_type_to_ts_type(ty))),
        Type::Box(inner) => rust_type_to_ts_type(inner),
        Type::Option(inner) => TsType::Union(
            Box::new(TsType::Object(vec![
                (
                    "type".to_string(),
                    true,
                    TsType::SpecificString("Some".to_string()),
                ),
                (
                    "inner".to_string(),
                    true,
                    TsType::Tuple(vec![rust_type_to_ts_type(inner)]),
                ),
            ])),
            vec![TsType::Object(vec![
                (
                    "type".to_string(),
                    true,
                    TsType::SpecificString("None".to_string()),
                ),
                ("inner".to_string(), true, TsType::Tuple(vec![])),
            ])],
        ),
        Type::Result(ok, err) => TsType::Union(
            Box::new(TsType::Object(vec![
                (
                    "type".to_string(),
                    true,
                    TsType::SpecificString("Ok".to_string()),
                ),
                (
                    "inner".to_string(),
                    true,
                    TsType::Tuple(vec![rust_type_to_ts_type(ok)]),
                ),
            ])),
            vec![TsType::Object(vec![
                (
                    "type".to_string(),
                    true,
                    TsType::SpecificString("Err".to_string()),
                ),
                (
                    "inner".to_string(),
                    true,
                    TsType::Tuple(vec![rust_type_to_ts_type(err)]),
                ),
            ])],
        ),
        Type::HashMap(t1, t2) | Type::BTreeMap(t1, t2) => TsType::Class(
            "Map".to_string(),
            vec![rust_type_to_ts_type(t1), rust_type_to_ts_type(t2)],
        ),
        lirpc::translatable::Type::Unit => TsType::Tuple(Vec::new()),
    }
}

pub fn variant_to_inner_type(EnumVariant { ident: _, fields }: &EnumVariant) -> TsType {
    match fields {
        EnumVariantFields::Unnamed(rust_types) => {
            TsType::Tuple(rust_types.iter().map(rust_type_to_ts_type).collect())
        }
        EnumVariantFields::Named(btree_map) => TsType::Object(
            btree_map
                .iter()
                .map(|(name, rust_type)| (name.to_string(), true, rust_type_to_ts_type(rust_type)))
                .collect(),
        ),
    }
}
