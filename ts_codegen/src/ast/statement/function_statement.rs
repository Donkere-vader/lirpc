use crate::{
    ast::{Generic, assign_to::AssignTo, code_block::CodeBlock, r#type::Type},
    to_ts::ToTS,
};

#[derive(Debug)]
pub struct FunctionStatement {
    pub r#async: bool,
    pub name: String,
    pub args: Vec<(AssignTo, Type)>,
    pub generics: Vec<Generic>,
    pub body: CodeBlock,
    pub returns: Option<Type>,
}

impl ToTS for FunctionStatement {
    fn to_typescript(&self) -> String {
        format!(
            "{}function {}{}({}){} {{ {} }}",
            if self.r#async { "async " } else { "" },
            self.name,
            if !self.generics.is_empty() {
                format!(
                    "<{}>",
                    self.generics
                        .iter()
                        .map(Generic::to_typescript)
                        .collect::<Vec<String>>()
                        .join(", ")
                )
            } else {
                "".to_string()
            },
            self.args
                .iter()
                .map(|(assign_to, t)| format!(
                    "{}: {}",
                    assign_to.to_typescript(),
                    t.to_typescript()
                ))
                .collect::<Vec<String>>()
                .join(", "),
            match &self.returns {
                Some(ty) => format!(": {}", ty.to_typescript()),
                None => String::new(),
            },
            self.body.to_typescript()
        )
    }
}

#[cfg(test)]
mod test {
    use crate::{
        ast::{
            Generic,
            assign_to::AssignTo,
            code_block::CodeBlock,
            statement::{
                Statement,
                expression_statement::{ExpressionStatement, InfixOperator},
                function_statement::FunctionStatement,
                return_statement::ReturnStatement,
            },
            r#type::Type,
        },
        to_ts::ToTS,
    };

    #[test]
    fn test_empty_function_to_typescript() {
        let statement = FunctionStatement {
            r#async: false,
            name: "my_func".to_string(),
            args: Vec::new(),
            generics: vec![],
            body: CodeBlock(Vec::new()),
            returns: None,
        };

        let actual = statement.to_typescript();

        assert_eq!(actual, "function my_func() {  }")
    }

    #[test]
    fn test_function_with_args_to_typescript() {
        let statement = FunctionStatement {
            r#async: false,
            name: "my_func".to_string(),
            args: vec![
                (AssignTo::Ident("a".to_string()), Type::Number),
                (
                    AssignTo::UnpackObject(vec![(
                        "b".to_string(),
                        AssignTo::Ident("c".to_string()),
                    )]),
                    Type::Object(vec![("b".to_string(), false, Type::String)]),
                ),
            ],
            generics: vec![],
            body: CodeBlock(Vec::new()),
            returns: None,
        };

        let actual = statement.to_typescript();

        assert_eq!(
            actual,
            "function my_func(a: number, { b: c }: { b?: string }) {  }"
        )
    }

    #[test]
    fn test_add_function_to_typescript() {
        let statement = FunctionStatement {
            r#async: false,
            name: "add".to_string(),
            args: vec![
                (AssignTo::Ident("a".to_string()), Type::Number),
                (AssignTo::Ident("b".to_string()), Type::Number),
            ],
            generics: vec![],
            body: CodeBlock(vec![Statement::ReturnStatement(ReturnStatement {
                value: ExpressionStatement::InfixOperation {
                    left: Box::new(ExpressionStatement::Object {
                        name: "a".to_string(),
                    }),
                    op: InfixOperator::Add,
                    right: Box::new(ExpressionStatement::Object {
                        name: "b".to_string(),
                    }),
                },
            })]),
            returns: Some(Type::Number),
        };

        let actual = statement.to_typescript();

        assert_eq!(
            actual,
            "function add(a: number, b: number): number { return a + b; }"
        )
    }

    #[test]
    fn test_generic_add_function_to_typescript() {
        let statement = FunctionStatement {
            r#async: false,
            name: "add".to_string(),
            args: vec![
                (
                    AssignTo::Ident("a".to_string()),
                    Type::Generic(Generic("T".to_string())),
                ),
                (
                    AssignTo::Ident("b".to_string()),
                    Type::Generic(Generic("T".to_string())),
                ),
            ],
            generics: vec![Generic("T".to_string())],
            body: CodeBlock(vec![Statement::ReturnStatement(ReturnStatement {
                value: ExpressionStatement::InfixOperation {
                    left: Box::new(ExpressionStatement::Object {
                        name: "a".to_string(),
                    }),
                    op: InfixOperator::Add,
                    right: Box::new(ExpressionStatement::Object {
                        name: "b".to_string(),
                    }),
                },
            })]),
            returns: Some(Type::Generic(Generic("T".to_string()))),
        };

        let actual = statement.to_typescript();

        assert_eq!(actual, "function add<T>(a: T, b: T): T { return a + b; }")
    }
}
