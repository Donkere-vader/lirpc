use lirpc::{
    api_spec::LiRpcMethodSpec,
    translatable::Type,
    type_definition::{EnumDefinition, StructDefinition, StructFields, TypeDefinition},
};
use ts_codegen::ast::{
    Generic,
    assign_to::AssignTo,
    class::ClassDefinition,
    code_block::CodeBlock,
    statement::{
        Statement, export_statement::ExportStatement, expression_statement::ExpressionStatement,
        function_statement::FunctionStatement, return_statement::ReturnStatement,
        type_definition::TypeDefinitionStatement,
    },
    r#type::Type as TsType,
};

use crate::codegen::{
    class_members::gen_class_members_for_enum, class_methods::gen_class_methods_for_enum,
    util::rust_type_to_ts_type,
};

mod class_members;
mod class_methods;
mod matching_methods;
mod util;

/// Convert a `TypeDefinition` to the contents
/// of a typescript file describing that type in TypeScript.
pub(crate) fn gen_ts_for_type_definition(
    type_definition: &TypeDefinition,
    default_export: bool,
) -> Statement {
    match type_definition {
        TypeDefinition::Enum(enm) => gen_ts_for_enum(enm, default_export),
        TypeDefinition::Struct(strct) => gen_ts_for_struct(strct, default_export),
    }
}

/// Convert a `EnumDefinition` to the contents
/// of a typescript file describing that enum in TypeScript.
pub(crate) fn gen_ts_for_enum(enm: &EnumDefinition, default_export: bool) -> Statement {
    Statement::ExportStatement(ExportStatement {
        default: default_export,
        inner: Box::new(Statement::ClassDefinition(ClassDefinition {
            ident: enm.ident.to_string(),
            generics: enm
                .generics
                .iter()
                .map(|g| Generic(g.to_string()))
                .collect::<Vec<Generic>>(),
            class_members: gen_class_members_for_enum(enm),
            methods: gen_class_methods_for_enum(enm),
        })),
    })
}

pub(crate) fn gen_ts_for_struct(strct: &StructDefinition, default_export: bool) -> Statement {
    Statement::ExportStatement(ExportStatement {
        default: default_export,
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

    match method.messages.as_slice() {
        [] => {}
        [message] => {
            args.push((
                AssignTo::Ident("payload".to_string()),
                rust_type_to_ts_type(message),
            ));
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
                            ExpressionStatement::MemberInvocation {
                                name: "to_json".to_string(),
                                on: Box::new(ExpressionStatement::Object {
                                    name: "payload".to_string(),
                                }),
                                parameters: Vec::new(),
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

        let actual = gen_ts_for_enum(&enm, true).to_typescript();

        assert_str_eq!(&actual, include_str!("test_results/basic_enum.ts"))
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

        let actual = gen_ts_for_enum(&enm, true).to_typescript();

        assert_str_eq!(
            &actual,
            include_str!("test_results/enum_with_tuple_variant.ts")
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

        let actual = gen_ts_for_enum(&enm, true).to_typescript();

        assert_str_eq!(
            &actual,
            include_str!("test_results/enum_with_named_variant_fields.ts")
        )
    }
}
