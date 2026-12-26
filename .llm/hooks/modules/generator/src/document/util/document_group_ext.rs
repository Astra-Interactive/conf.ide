use crate::document::model::{Document, DocumentGroup};

const CODE_DOCUMENTS: [&str; 10] = [
    "clean-code.md",
    "arch-package.md",
    "arch-domain.md",
    "arch-context.md",
    "patterns.md",
    "ecosystem-catalog.md",
    "review-manual-checks.md",
    "codebase-memory.md",
    "tests.md",
    "comments.md",
];
const GROUP_DIRECTORIES: [&str; 4] = [
    ".llm/docs",
    ".llm/docs/navigation",
    ".llm/docs/rules",
    ".llm/docs/architecture",
];

impl DocumentGroup {
    pub(crate) fn format_file_name(self) -> String {
        let name = match self {
            Self::Kotlin => "kotlin",
            Self::Rust => "rust",
            Self::Code => "code",
            Self::Xml => "xml",
        };
        format!("{name}.md")
    }

    pub(crate) fn list_patterns(self) -> Vec<String> {
        let patterns: &[&str] = match self {
            Self::Kotlin => &["**/*.{kt,kts}"],
            Self::Rust => &["**/*.rs", "**/Cargo.toml"],
            Self::Code => &["**/*.{kt,kts,rs}", "**/Cargo.toml"],
            Self::Xml => &["**/*.xml"],
        };
        patterns.iter().copied().map(str::to_owned).collect()
    }

    pub(crate) fn describe(self) -> &'static str {
        match self {
            Self::Kotlin => "Pointers to Kotlin architecture, clean-code and navigation rules.",
            Self::Rust => "Pointers to Rust architecture, clean-code and navigation rules.",
            Self::Code => "Pointers to shared code, architecture, testing and comment rules.",
            Self::Xml => "Pointers to XML editing and validation rules.",
        }
    }

    pub(crate) fn contains(self, document_name: &str) -> bool {
        match self {
            Self::Kotlin => document_name.ends_with(".kt.md"),
            Self::Rust => document_name.ends_with(".rs.md"),
            Self::Code => CODE_DOCUMENTS.contains(&document_name),
            Self::Xml => document_name == "xmlstarlet.md",
        }
    }

    pub(crate) fn collect_members(self, documents: &[Document]) -> Vec<&Document> {
        let mut members: Vec<&Document> = documents
            .iter()
            .filter(|document| {
                let is_grouped_directory = document
                    .path
                    .rsplit_once('/')
                    .is_some_and(|parts| GROUP_DIRECTORIES.contains(&parts.0));
                is_grouped_directory && self.contains(&document.name)
            })
            .collect();
        members.sort_by(|left, right| left.name.cmp(&right.name));
        members
    }
}
