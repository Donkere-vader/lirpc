/// Trait that a type should implement to be able to be translated to TypeScript code
pub trait ToTS {
    fn to_typescript(&self) -> String;
}
