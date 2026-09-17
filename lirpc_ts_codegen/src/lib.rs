mod codegen;

use std::{collections::BTreeMap, iter::once};

use lirpc::{
    api_spec::ApiSpec,
    codegen::{CodeGen, TypeScriptCodeGenOptions},
};
use serde::Serialize;
use ts_codegen::{
    ast::{
        code_block::CodeBlock,
        statement::{Statement, import_statement::ImportStatement},
    },
    to_ts::ToTS,
};

use crate::codegen::{gen_ts_for_method, gen_ts_for_type_definition};

pub struct TypeScriptCodeGen;

impl CodeGen<TypeScriptCodeGenOptions> for TypeScriptCodeGen {
    fn generate_package(
        spec: &ApiSpec,
        _options: TypeScriptCodeGenOptions,
    ) -> BTreeMap<String, String> {
        BTreeMap::from([("index.ts".to_string(), Self::generate_index_ts(spec))])
    }
}

#[derive(Serialize, Debug)]
pub struct PackageJson<'a> {
    name: &'a str,
    version: &'a str,
    main: &'static str,
    r#type: &'static str,
    dependencies: BTreeMap<String, String>,
    scripts: BTreeMap<String, String>,
}

impl TypeScriptCodeGen {
    fn generate_index_ts(spec: &ApiSpec) -> String {
        CodeBlock(
            once(Statement::ImportStatement(
                ImportStatement::MultipleImport {
                    type_import: false,
                    import: vec!["LiRpcClient".to_string()],
                    from: "lirpc_ts_client".to_string(),
                },
            ))
            .chain(Self::generate_type_definition_statements(spec))
            .chain(Self::generate_method_statements(spec))
            .collect(),
        )
        .to_typescript()
    }

    /// Generates a set of TypeScript statements
    /// defining all the types in the `spec`.
    fn generate_type_definition_statements(spec: &ApiSpec) -> Vec<Statement> {
        spec.types
            .values()
            .map(|ty| gen_ts_for_type_definition(ty, false))
            .collect()
    }

    fn generate_method_statements(spec: &ApiSpec) -> Vec<Statement> {
        spec.methods
            .iter()
            .map(|(key, method)| gen_ts_for_method(key, method))
            .collect()
    }
}
