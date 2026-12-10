use lirpc::{
    api_spec::LiRpcMethodSpec,
    translatable::Type,
    type_definition::{EnumDefinition, StructDefinition, StructFields, TypeDefinition},
};
use ts_codegen::ast::{
    Generic,
    assign_to::AssignTo,
    code_block::CodeBlock,
    statement::{
        Statement, export_statement::ExportStatement, expression_statement::ExpressionStatement,
        function_statement::FunctionStatement, return_statement::ReturnStatement,
        type_definition::TypeDefinitionStatement,
    },
    r#type::Type::{self as TsType},
};

use crate::codegen::util::{rust_type_to_ts_type, variant_to_inner_type};

mod util;

/// Convert a `TypeDefinition` to the contents
/// of a typescript file describing that type in TypeScript.
pub(crate) fn gen_ts_for_type_definition(type_definition: &TypeDefinition) -> Statement {
    match type_definition {
        TypeDefinition::Enum(enm) => gen_ts_for_enum(enm),
        TypeDefinition::Struct(strct) => gen_ts_for_struct(strct),
    }
}

/// Convert a `EnumDefinition` to the contents
/// of a typescript file describing that enum in TypeScript.
pub(crate) fn gen_ts_for_enum(enm: &EnumDefinition) -> Statement {
    let mut variants_as_object = enm
        .variants
        .iter()
        .map(|v| {
            TsType::Object(vec![
                (
                    "type".to_string(),
                    true,
                    TsType::SpecificString(v.ident.to_string()),
                ),
                ("inner".to_string(), true, variant_to_inner_type(v)),
            ])
        })
        .collect::<Vec<_>>();

    Statement::ExportStatement(ExportStatement {
        default: false,
        inner: Box::new(Statement::TypeDefinition(TypeDefinitionStatement {
            name: enm.ident.to_string(),
            r#type: match variants_as_object
                .pop()
                .map(|first| TsType::Union(Box::new(first), variants_as_object))
            {
                Some(union) => union,
                None => TsType::SpecificString(enm.ident.to_string()),
            },
            generics: enm.generics.iter().cloned().map(Generic).collect(),
        })),
    })
}

pub(crate) fn gen_ts_for_struct(strct: &StructDefinition) -> Statement {
    Statement::ExportStatement(ExportStatement {
        default: false,
        inner: Box::new(Statement::TypeDefinition(TypeDefinitionStatement {
            name: strct.ident.to_string(),
            r#type: match &strct.fields {
                StructFields::Named(items) => TsType::Object(
                    items
                        .iter()
                        .map(|(name, ty)| (name.to_string(), true, rust_type_to_ts_type(ty)))
                        .collect(),
                ),
                StructFields::Unnamed(items) => {
                    TsType::Tuple(items.iter().map(rust_type_to_ts_type).collect())
                }
            },
            generics: strct
                .generics
                .iter()
                .map(|g| Generic(g.to_string()))
                .collect(),
        })),
    })
}

pub fn gen_ts_for_method(name: &str, method: &LiRpcMethodSpec) -> Statement {
    let mut args = vec![(
        AssignTo::Ident("client".to_string()),
        TsType::Class(
            "LiRpcClient".to_string(),
            vec![TsType::Generic(Generic("F".to_string()))],
        ),
    )];

    let has_payload = match method.messages.as_slice() {
        [] => false,
        [message] => {
            args.push((
                AssignTo::Ident("payload".to_string()),
                rust_type_to_ts_type(message),
            ));
            true
        }
        messages => panic!(
            "method '{name}' has {} messages, but codegen only supports methods with 0 or 1 messages",
            messages.len()
        ),
    };

    Statement::ExportStatement(ExportStatement {
        default: false,
        inner: Box::new(Statement::FunctionStatement(FunctionStatement {
            r#async: true,
            name: name.to_string(),
            args,
            generics: vec![Generic("F".to_string())],
            body: CodeBlock(vec![Statement::ReturnStatement(ReturnStatement {
                value: ExpressionStatement::Await {
                    on: Box::new(ExpressionStatement::MemberInvocation {
                        name: "call".to_string(),
                        on: Box::new(ExpressionStatement::Object {
                            name: "client".to_string(),
                        }),
                        parameters: vec![
                            ExpressionStatement::ConstantString(name.to_string()),
                            if has_payload {
                                ExpressionStatement::Object {
                                    name: "payload".to_string(),
                                }
                            } else {
                                ExpressionStatement::NewArray { items: Vec::new() }
                            },
                        ],
                    }),
                },
            })]),
            returns: match &method.returns {
                Type::Unit => None,
                ty => Some(TsType::Class(
                    "Promise".to_string(),
                    vec![rust_type_to_ts_type(ty)],
                )),
            },
        })),
    })
}

#[cfg(test)]
mod tests {
    use lirpc::{
        translatable::Type,
        type_definition::{EnumDefinition, EnumVariant},
    };
    use pretty_assertions::assert_str_eq;
    use ts_codegen::to_ts::ToTS;

    use crate::codegen::gen_ts_for_enum;

    #[test]
    fn codegen_for_basic_enum() {
        let enm = EnumDefinition::new(
            "BasicEnum".to_string(),
            vec![
                EnumVariant::new_unit("A".to_string()),
                EnumVariant::new_unit("B".to_string()),
                EnumVariant::new_unit("C".to_string()),
            ],
            Vec::new(),
        );

        let actual = gen_ts_for_enum(&enm).to_typescript();

        assert_str_eq!(&actual, include_str!("test_results/basic_enum.ts").trim())
    }

    #[test]
    fn codegen_for_enum_with_tuple_variant() {
        let enm = EnumDefinition::new(
            "EnumWithTupleVariant".to_string(),
            vec![
                EnumVariant::new_tuple("A".to_string(), vec![Type::String, Type::U32]),
                EnumVariant::new_unit("B".to_string()),
            ],
            Vec::new(),
        );

        let actual = gen_ts_for_enum(&enm).to_typescript();

        assert_str_eq!(
            &actual,
            include_str!("test_results/enum_with_tuple_variant.ts").trim()
        )
    }

    #[test]
    fn codegen_for_enum_with_named_variant_fields() {
        let enm = EnumDefinition::new(
            "EnumWithNamedVariantFields".to_string(),
            vec![
                EnumVariant::new_named(
                    "A".to_string(),
                    vec![
                        ("a".to_string(), Type::String),
                        ("b".to_string(), Type::I32),
                    ],
                ),
                EnumVariant::new_unit("B".to_string()),
            ],
            Vec::new(),
        );

        let actual = gen_ts_for_enum(&enm).to_typescript();

        assert_str_eq!(
            &actual,
            include_str!("test_results/enum_with_named_variant_fields.ts").trim()
        )
    }
}
