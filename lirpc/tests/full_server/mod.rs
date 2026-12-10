use std::collections::BTreeMap;

use lirpc::{
    ServerBuilder,
    api_spec::{ApiSpec, LiRpcMethodSpec},
    extractors::Message,
    handlers,
    translatable::Type,
    type_definition::{StructDefinition, StructFields, TypeDefinition},
    types,
};
use lirpc_macros::LiRpcType;

#[test]
fn test_greeter_server() {
    #[derive(LiRpcType)]
    struct Greeting {
        name: String,
    }

    #[derive(LiRpcType)]
    struct Response {
        msg: String,
    }

    async fn greet(Message(_m): Message<Greeting>) -> Response {
        todo!()
    }

    let server = ServerBuilder::new()
        .with_handlers(handlers!(greet))
        .with_types(types!(Greeting, Response))
        .build();

    let api_spec = server
        .compile_api_spec("greeter".to_string(), "0.1.0".to_string())
        .unwrap();

    assert_eq!(
        api_spec,
        ApiSpec::new(
            "greeter".to_string(),
            "0.1.0".to_string(),
            BTreeMap::from([(
                "greet".to_string(),
                LiRpcMethodSpec {
                    messages: vec![Type::TypeRef("Greeting".to_string(), Vec::new())],
                    returns: Type::TypeRef("Response".to_string(), Vec::new()),
                }
            )]),
            BTreeMap::from([
                (
                    "Greeting".to_string(),
                    TypeDefinition::Struct(Box::new(StructDefinition {
                        ident: "Greeting".to_string(),
                        fields: StructFields::Named(vec![("name".to_string(), Type::String)]),
                        generics: Vec::new()
                    })),
                ),
                (
                    "Response".to_string(),
                    TypeDefinition::Struct(Box::new(StructDefinition {
                        ident: "Response".to_string(),
                        fields: StructFields::Named(vec![("msg".to_string(), Type::String)]),
                        generics: Vec::new()
                    })),
                )
            ])
        )
        .unwrap()
    )
}
