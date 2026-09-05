use std::collections::BTreeMap;

use crate::api_spec::ApiSpec;

pub trait CodeGen {
    fn generate_package(
        spec: &ApiSpec,
        lirpc_source_override: Option<&str>,
    ) -> BTreeMap<String, String>;
}
