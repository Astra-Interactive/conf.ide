use crate::document::model::{Document, DocumentGroup};

#[test]
fn given_new_code_documents_when_collected_for_code_group_then_includes_patterns_ecosystem_and_manual_checks()
 {
    let documents = vec![
        Document {
            name: "patterns.md".to_owned(),
            path: ".llm/docs/architecture/patterns.md".to_owned(),
            body: "".to_owned(),
            paths: None,
        },
        Document {
            name: "ecosystem-catalog.md".to_owned(),
            path: ".llm/docs/architecture/ecosystem-catalog.md".to_owned(),
            body: "".to_owned(),
            paths: None,
        },
        Document {
            name: "review-manual-checks.md".to_owned(),
            path: ".llm/docs/rules/review-manual-checks.md".to_owned(),
            body: "".to_owned(),
            paths: None,
        },
        Document {
            name: "clean-code.md".to_owned(),
            path: ".llm/docs/rules/clean-code.md".to_owned(),
            body: "".to_owned(),
            paths: None,
        },
        Document {
            name: "no-print.rs.md".to_owned(),
            path: ".llm/docs/lint/no-print.rs.md".to_owned(),
            body: "".to_owned(),
            paths: None,
        },
    ];

    let members = DocumentGroup::Code.collect_members(&documents);
    let names: Vec<&str> = members.iter().map(|doc| doc.name.as_str()).collect();

    assert!(names.contains(&"patterns.md"));
    assert!(names.contains(&"ecosystem-catalog.md"));
    assert!(names.contains(&"review-manual-checks.md"));
    assert!(names.contains(&"clean-code.md"));
    assert!(!names.contains(&"no-print.rs.md"));

    let mut sorted_names = names.clone();
    sorted_names.sort();
    assert_eq!(sorted_names, names);
}
