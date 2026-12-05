//! Data-driven language selection and filename detection.
//!
//! Add a variant and one [`Spec`] entry to support another language. The UI,
//! detection, status bar, and highlighting all consume the same registry.

use std::{path::Path, str::FromStr};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    PlainText,
    Markdown,
    Sql,
    TSql,
    PlSql,
    C,
    Cpp,
    Python,
    Rust,
    JavaScript,
    TypeScript,
    Html,
    Css,
    Json,
    Yaml,
    Toml,
    Bash,
    PowerShell,
}

#[derive(Debug, Clone, Copy)]
struct Spec {
    id: &'static str,
    name: &'static str,
    extensions: &'static [&'static str],
    /// Token understood by Iced's syntect/two-face grammar registry.
    token: &'static str,
}

impl Language {
    pub const ALL: [Language; 18] = [
        Self::PlainText,
        Self::Markdown,
        Self::Sql,
        Self::TSql,
        Self::PlSql,
        Self::C,
        Self::Cpp,
        Self::Python,
        Self::Rust,
        Self::JavaScript,
        Self::TypeScript,
        Self::Html,
        Self::Css,
        Self::Json,
        Self::Yaml,
        Self::Toml,
        Self::Bash,
        Self::PowerShell,
    ];

    fn spec(self) -> &'static Spec {
        const SPECS: [Spec; 18] = [
            Spec {
                id: "text",
                name: "Plain text",
                extensions: &["txt", "text", "log"],
                token: "txt",
            },
            Spec {
                id: "markdown",
                name: "Markdown",
                extensions: &["md", "markdown", "mdown", "mkd"],
                token: "md",
            },
            Spec {
                id: "sql",
                name: "SQL",
                extensions: &["sql", "ddl", "dml"],
                token: "sql",
            },
            // SQL's grammar supplies the common lexical structure; explicit
            // dialect choices remain available without ambiguous .sql guesses.
            Spec {
                id: "tsql",
                name: "T-SQL",
                extensions: &["tsql"],
                token: "sql",
            },
            Spec {
                id: "plsql",
                name: "PL/SQL",
                extensions: &["plsql", "pls", "pks", "pkb"],
                token: "sql",
            },
            Spec {
                id: "c",
                name: "C",
                extensions: &["c", "h"],
                token: "c",
            },
            Spec {
                id: "cpp",
                name: "C++",
                extensions: &["cpp", "cxx", "cc", "hpp", "hxx", "hh"],
                token: "cpp",
            },
            Spec {
                id: "python",
                name: "Python",
                extensions: &["py", "pyw", "pyi"],
                token: "py",
            },
            Spec {
                id: "rust",
                name: "Rust",
                extensions: &["rs"],
                token: "rs",
            },
            Spec {
                id: "javascript",
                name: "JavaScript",
                extensions: &["js", "mjs", "cjs", "jsx"],
                token: "js",
            },
            Spec {
                id: "typescript",
                name: "TypeScript",
                extensions: &["ts", "mts", "cts", "tsx"],
                token: "ts",
            },
            Spec {
                id: "html",
                name: "HTML",
                extensions: &["html", "htm"],
                token: "html",
            },
            Spec {
                id: "css",
                name: "CSS",
                extensions: &["css"],
                token: "css",
            },
            Spec {
                id: "json",
                name: "JSON",
                extensions: &["json", "jsonc", "json5"],
                token: "json",
            },
            Spec {
                id: "yaml",
                name: "YAML",
                extensions: &["yaml", "yml"],
                token: "yaml",
            },
            Spec {
                id: "toml",
                name: "TOML",
                extensions: &["toml"],
                token: "toml",
            },
            Spec {
                id: "bash",
                name: "Bash / shell",
                extensions: &["sh", "bash", "zsh", "ksh"],
                token: "sh",
            },
            Spec {
                id: "powershell",
                name: "PowerShell",
                extensions: &["ps1", "psm1", "psd1"],
                token: "ps1",
            },
        ];
        &SPECS[self as usize]
    }

    pub fn id(self) -> &'static str {
        self.spec().id
    }
    pub fn name(self) -> &'static str {
        self.spec().name
    }
    pub fn token(self) -> &'static str {
        self.spec().token
    }

    pub fn detect(path: &Path) -> Self {
        let Some(extension) = path.extension().and_then(|e| e.to_str()) else {
            return Self::PlainText;
        };
        let extension = extension.to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|language| language.spec().extensions.contains(&extension.as_str()))
            .unwrap_or(Self::PlainText)
    }

    pub fn is_markdown(self) -> bool {
        self == Self::Markdown
    }
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for Language {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let normalized = value.trim().to_ascii_lowercase();
        Self::ALL
            .into_iter()
            .find(|language| {
                language.id() == normalized
                    || language.name().to_ascii_lowercase() == normalized
                    || match language {
                        Self::PlainText => normalized == "plain",
                        Self::TSql => normalized == "t-sql",
                        Self::PlSql => normalized == "pl/sql",
                        Self::Cpp => normalized == "c++",
                        _ => false,
                    }
            })
            .ok_or_else(|| format!("Unknown language: {value}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_every_documented_family() {
        for (path, expected) in [
            ("README.md", Language::Markdown),
            ("query.sql", Language::Sql),
            ("query.tsql", Language::TSql),
            ("package.pkb", Language::PlSql),
            ("main.c", Language::C),
            ("main.cpp", Language::Cpp),
            ("main.py", Language::Python),
            ("main.rs", Language::Rust),
            ("main.js", Language::JavaScript),
            ("main.ts", Language::TypeScript),
            ("index.html", Language::Html),
            ("style.css", Language::Css),
            ("data.json", Language::Json),
            ("data.yml", Language::Yaml),
            ("Cargo.toml", Language::Toml),
            ("build.sh", Language::Bash),
            ("setup.ps1", Language::PowerShell),
            ("notes.txt", Language::PlainText),
            ("unknown", Language::PlainText),
        ] {
            assert_eq!(Language::detect(Path::new(path)), expected, "{path}");
        }
    }

    #[test]
    fn ids_round_trip_and_dialects_are_explicit() {
        for language in Language::ALL {
            assert_eq!(language.id().parse::<Language>().unwrap(), language);
        }
        // A generic .sql file is not silently assigned a vendor dialect.
        assert_eq!("t-sql".parse(), Ok(Language::TSql));
        assert_eq!("pl/sql".parse(), Ok(Language::PlSql));
    }

    #[test]
    fn native_highlighter_emits_colored_rust_tokens() {
        use iced_core::text::Highlighter as _;
        let mut highlighter = iced::highlighter::Highlighter::new(&iced::highlighter::Settings {
            theme: iced::highlighter::Theme::Base16Ocean,
            token: Language::Rust.token().into(),
        });
        let spans: Vec<_> = highlighter
            .highlight_line("fn main() { let answer = 42; }")
            .collect();
        assert!(spans
            .iter()
            .any(|(_, highlight)| highlight.color().is_some()));
    }

    #[test]
    fn every_selected_token_has_a_real_native_grammar() {
        let syntaxes = two_face::syntax::extra_no_newlines();
        for language in Language::ALL {
            assert!(
                syntaxes.find_syntax_by_token(language.token()).is_some(),
                "{} uses missing grammar token {}",
                language.name(),
                language.token()
            );
        }
    }
}
