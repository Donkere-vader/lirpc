use crate::to_ts::ToTS;

#[derive(Debug)]
pub enum ImportStatement {
    DefaultImport {
        type_import: bool,
        import: String,
        from: String,
    },
    MultipleImport {
        type_import: bool,
        import: Vec<String>,
        from: String,
    },
}

impl ToTS for ImportStatement {
    fn to_typescript(&self) -> String {
        match self {
            ImportStatement::DefaultImport {
                type_import,
                import,
                from,
            } => format!(
                "import {}{} from \"{}\"",
                if *type_import { "type " } else { "" },
                import,
                from,
            ),
            ImportStatement::MultipleImport {
                type_import,
                import,
                from,
            } => format!(
                "import {}{{ {} }} from \"{}\"",
                if *type_import { "type " } else { "" },
                import.join(", "),
                from,
            ),
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{ast::statement::import_statement::ImportStatement, to_ts::ToTS};

    #[test]
    fn test_default_import() {
        let statement = ImportStatement::DefaultImport {
            type_import: false,
            import: "MyClass".to_string(),
            from: "MyPackage".to_string(),
        };

        let actual = statement.to_typescript();

        assert_eq!(actual, "import MyClass from \"MyPackage\"");
    }

    #[test]
    fn test_multiple_import() {
        let statement = ImportStatement::MultipleImport {
            type_import: false,
            import: vec!["MyClass".to_string(), "MyOtherClass".to_string()],
            from: "MyPackage".to_string(),
        };

        let actual = statement.to_typescript();

        assert_eq!(
            actual,
            "import { MyClass, MyOtherClass } from \"MyPackage\""
        );
    }

    #[test]
    fn test_default_type_import() {
        let statement = ImportStatement::DefaultImport {
            type_import: true,
            import: "MyClass".to_string(),
            from: "MyPackage".to_string(),
        };

        let actual = statement.to_typescript();

        assert_eq!(actual, "import type MyClass from \"MyPackage\"");
    }

    #[test]
    fn test_multiple_type_import() {
        let statement = ImportStatement::MultipleImport {
            type_import: true,
            import: vec!["MyClass".to_string(), "MyOtherClass".to_string()],
            from: "MyPackage".to_string(),
        };

        let actual = statement.to_typescript();

        assert_eq!(
            actual,
            "import type { MyClass, MyOtherClass } from \"MyPackage\""
        );
    }
}
