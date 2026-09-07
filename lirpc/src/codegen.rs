use crate::api_spec::ApiSpec;
use std::collections::BTreeMap;

macro_rules! parse_string_option {
    ($options:expr, $key:literal) => {{
        let options: &mut BTreeMap<String, String> = &mut $options;

        options.remove($key)
    }};
}

pub trait CodeGen<O>
where
    O: CodeGenOptions,
{
    fn generate_package(spec: &ApiSpec, options: O) -> BTreeMap<String, String>;
}

pub trait CodeGenOptions {
    fn from_options(options: Vec<String>) -> Self;

    /// Provides an overview of all the options for a certain language
    fn help() -> Vec<CodeGenOptionHelp>;
}

#[derive(Debug)]
pub struct RustCodeGenOptions {
    pub crate_name: Option<String>,
    pub lirpc_rs_client_source_override: Option<String>,
}

impl CodeGenOptions for RustCodeGenOptions {
    fn from_options(options: Vec<String>) -> Self {
        let mut options = parse_options(options);
        Self {
            crate_name: parse_string_option!(options, "crate_name"),
            lirpc_rs_client_source_override: parse_string_option!(
                options,
                "lirpc_rs_client_source_override"
            ),
        }
    }

    fn help() -> Vec<CodeGenOptionHelp> {
        vec![
            CodeGenOptionHelp {
                key: "crate_name",
                value_type: "string",
                help_text: "A crate name to be set in the crate's Cargo.toml. Default is the crate name as set in the api spec json file, which comes from the server crate name.",
            },
            CodeGenOptionHelp {
                key: "lirpc_rs_client_source_override",
                value_type: "string",
                help_text: "Override the source of the lirpc_rs_client crate in the generated crate's Cargo.toml. Can be used to specify a different version or point to a crate on disk. Example: `-o \"lirpc_rs_client_source_override={ version = \"0.1.0\" }\"`",
            },
        ]
    }
}

#[derive(Debug)]
pub struct TypeScriptCodeGenOptions {
    pub package_name: Option<String>,
}

impl CodeGenOptions for TypeScriptCodeGenOptions {
    fn from_options(options: Vec<String>) -> Self {
        let mut options = parse_options(options);

        Self {
            package_name: parse_string_option!(options, "package_name"),
        }
    }

    fn help() -> Vec<CodeGenOptionHelp> {
        vec![CodeGenOptionHelp {
            key: "package_name",
            value_type: "string",
            help_text: "the name of the typescript package to be set in the package.json of the generated package",
        }]
    }
}

fn parse_options(options: Vec<String>) -> BTreeMap<String, String> {
    options
        .into_iter()
        .map(|o| {
            o.split_once('=')
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .unwrap_or((o, String::new()))
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct CodeGenOptionHelp {
    pub key: &'static str,
    pub value_type: &'static str,
    pub help_text: &'static str,
}
