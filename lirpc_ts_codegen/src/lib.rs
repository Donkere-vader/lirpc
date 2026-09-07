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
        options: TypeScriptCodeGenOptions,
    ) -> BTreeMap<String, String> {
        BTreeMap::from([
            (
                "package.json".to_string(),
                Self::generate_package_json(spec, &options),
            ),
            (".gitignore".to_string(), "node_modules".to_string()),
            ("src/index.ts".to_string(), Self::generate_index_ts(spec)),
        ])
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
    fn generate_package_json(spec: &ApiSpec, options: &TypeScriptCodeGenOptions) -> String {
        serde_json::to_string_pretty(&PackageJson {
            name: options.package_name.as_deref().unwrap_or(&spec.name),
            version: &spec.version,
            main: "src/index.ts",
            r#type: "module",
            dependencies: BTreeMap::from([
                ("lirpc_ts_client".to_string(), "0.1.0-rc0".to_string()),
                ("typescript".to_string(), "^7.0.2".to_string()),
            ]),
            scripts: BTreeMap::from([("build".to_string(), "npx tsc src/index.ts".to_string())]),
        })
        .expect("serialization of PackageJson should never fail")
    }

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
