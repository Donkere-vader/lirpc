# TypeScript codegen

A crate for generating TypeScript code from within Rust code.

## Example usage

```rs
let code_block = CodeBlock(vec![Statement::Expression(
    ExpressionStatement::RawStatement("console.log(1)".to_string()),
)]);

let actual = code_block.to_typescript();

assert_eq!(actual, "console.log(1);");
```
