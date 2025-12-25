//! Registry implementations for parsers, generators, and templates.

use swe_testgen_api::*;
use swe_testgen_spi::*;
use std::collections::HashMap;

/// Default parser registry implementation
///
/// Stores language parsers keyed by language name.
/// Uses interior storage without thread-safety primitives since the service
/// wraps registries in Arc for shared access.
pub struct DefaultParserRegistry {
    parsers: HashMap<String, Box<dyn LanguageParser>>,
}

impl Default for DefaultParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DefaultParserRegistry {
    pub fn new() -> Self {
        let mut registry = Self {
            parsers: HashMap::new(),
        };

        // Register default parsers based on enabled features
        #[cfg(feature = "typescript")]
        {
            use crate::parser::TypeScriptParser;
            registry.register(Box::new(TypeScriptParser::new()));
        }

        #[cfg(feature = "python")]
        {
            use crate::parser::PythonParser;
            registry.register(Box::new(PythonParser::new()));
        }

        #[cfg(feature = "rust")]
        {
            use crate::parser::RustParser;
            registry.register(Box::new(RustParser::new()));
        }

        #[cfg(feature = "java")]
        {
            use crate::parser::JavaParser;
            registry.register(Box::new(JavaParser::new()));
        }

        registry
    }
}

impl ParserRegistry for DefaultParserRegistry {
    fn get_parser(&self, language: &str) -> Option<&dyn LanguageParser> {
        self.parsers.get(language).map(|p| p.as_ref())
    }

    fn get_parser_for_extension(&self, ext: &str) -> Option<&dyn LanguageParser> {
        self.parsers
            .values()
            .find(|p| p.extensions().contains(&ext))
            .map(|p| p.as_ref())
    }

    fn register(&mut self, parser: Box<dyn LanguageParser>) {
        let language = parser.language().to_string();
        self.parsers.insert(language, parser);
    }

    fn languages(&self) -> Vec<&str> {
        self.parsers.keys().map(|s| s.as_str()).collect()
    }
}

/// Default generator registry implementation
///
/// Stores test generators by name and maintains a default generator.
/// Thread-safety is achieved by wrapping in Arc at the service level.
pub struct DefaultGeneratorRegistry {
    generators: HashMap<String, Box<dyn TestGenerator>>,
    default_name: String,
}

impl Default for DefaultGeneratorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DefaultGeneratorRegistry {
    pub fn new() -> Self {
        use crate::generators::DefaultTestGenerator;

        let mut registry = Self {
            generators: HashMap::new(),
            default_name: "default".to_string(),
        };

        // Register default generator
        registry.register(Box::new(DefaultTestGenerator::new()));

        registry
    }
}

impl GeneratorRegistry for DefaultGeneratorRegistry {
    fn get_generator(&self, name: &str) -> Option<&dyn TestGenerator> {
        self.generators.get(name).map(|g| g.as_ref())
    }

    fn default_generator(&self) -> &dyn TestGenerator {
        self.generators
            .get(&self.default_name)
            .expect("Default generator must be registered")
            .as_ref()
    }

    fn register(&mut self, generator: Box<dyn TestGenerator>) {
        let name = generator.name().to_string();
        self.generators.insert(name, generator);
    }
}

/// Default template registry implementation
///
/// Stores framework templates keyed by (framework, language) tuple.
/// Supports multiple frameworks per language and vice versa.
pub struct DefaultTemplateRegistry {
    templates: HashMap<(String, String), Box<dyn FrameworkTemplate>>,
}

impl Default for DefaultTemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl DefaultTemplateRegistry {
    pub fn new() -> Self {
        use crate::template::*;

        let mut registry = Self {
            templates: HashMap::new(),
        };

        // Register default templates for supported frameworks
        let jest = Box::new(JestTemplate::new());
        registry.templates.insert(
            (jest.framework().to_string(), jest.language().to_string()),
            jest
        );

        let vitest = Box::new(VitestTemplate::new());
        registry.templates.insert(
            (vitest.framework().to_string(), vitest.language().to_string()),
            vitest
        );

        let playwright = Box::new(PlaywrightTemplate::new());
        registry.templates.insert(
            (playwright.framework().to_string(), playwright.language().to_string()),
            playwright
        );

        let pytest = Box::new(PytestTemplate::new());
        registry.templates.insert(
            (pytest.framework().to_string(), pytest.language().to_string()),
            pytest
        );

        let rust_test = Box::new(RustTestTemplate::new());
        registry.templates.insert(
            (rust_test.framework().to_string(), rust_test.language().to_string()),
            rust_test
        );

        let junit = Box::new(JUnitTemplate::new());
        registry.templates.insert(
            (junit.framework().to_string(), junit.language().to_string()),
            junit
        );

        let mockito = Box::new(MockitoTemplate::new());
        registry.templates.insert(
            (mockito.framework().to_string(), mockito.language().to_string()),
            mockito
        );

        registry
    }
}

impl TemplateRegistry for DefaultTemplateRegistry {
    fn get_template(&self, framework: &str, language: &str) -> Option<&dyn FrameworkTemplate> {
        let key = (framework.to_string(), language.to_string());
        self.templates.get(&key).map(|t| t.as_ref())
    }

    fn frameworks_for_language(&self, language: &str) -> Vec<&str> {
        self.templates
            .iter()
            .filter(|((_, lang), _)| lang == language)
            .map(|((fw, _), _)| fw.as_str())
            .collect()
    }

    fn register(&mut self, template: Box<dyn FrameworkTemplate>) {
        let key = (template.framework().to_string(), template.language().to_string());
        self.templates.insert(key, template);
    }
}
