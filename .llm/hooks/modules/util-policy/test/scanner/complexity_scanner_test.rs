use crate::model::SourceLanguage;
use crate::scanner::{ComplexityScanner, TokenScanner};

#[test]
fn given_short_kotlin_and_rust_functions_when_scanned_then_under_all_thresholds() {
    let kt_code = "fun simple() {\n    // comment\n    println()\n}\n";
    let kt_tokens = TokenScanner::new(kt_code, SourceLanguage::Kotlin).scan();
    let kt_metrics = ComplexityScanner::new(kt_tokens, SourceLanguage::Kotlin).scan_functions();
    assert_eq!(1, kt_metrics.len());
    assert!(kt_metrics[0].body_lines <= 35);
    assert_eq!(0, kt_metrics[0].branch_count);

    let rs_code = "fn simple() {\n    // comment\n    let x = 1;\n}\n";
    let rs_tokens = TokenScanner::new(rs_code, SourceLanguage::Rust).scan();
    let rs_metrics = ComplexityScanner::new(rs_tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, rs_metrics.len());
    assert!(rs_metrics[0].body_lines <= 35);
    assert_eq!(0, rs_metrics[0].branch_count);
}

#[test]
fn given_rust_function_over_35_body_lines_when_scanned_then_reports_line_count() {
    let mut code = "fn long_fn() {\n".to_owned();
    for index in 0..36 {
        code.push_str(&format!("    let v_{index} = {index};\n"));
    }
    code.push_str("}\n");
    let tokens = TokenScanner::new(&code, SourceLanguage::Rust).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics.len());
    assert!(metrics[0].body_lines > 35);

    let mut code_35 = "fn exact_35() {\n    // comment\n\n".to_owned();
    for index in 0..35 {
        code_35.push_str(&format!("    let x_{index} = {index};\n"));
    }
    code_35.push_str("}\n");
    let tokens_35 = TokenScanner::new(&code_35, SourceLanguage::Rust).scan();
    let metrics_35 = ComplexityScanner::new(tokens_35, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics_35.len());
    assert_eq!(35, metrics_35[0].body_lines);
}

#[test]
fn given_kotlin_expression_and_block_when_with_four_nontrivial_arms_when_scanned_then_reports_four_arms()
 {
    let code = "fun test_when(x: Int) = when (x) {\n    1 -> {\n        if (true) {\n            println()\n        }\n    }\n    2 -> {\n        if (true) {\n            println()\n        }\n    }\n    3 -> {\n        val a = 1\n        a + 1\n    }\n    4 -> {\n        val b = 2\n        b + 2\n    }\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Kotlin).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Kotlin).scan_functions();
    assert_eq!(1, metrics.len());
    assert_eq!(4, metrics[0].max_nontrivial_arms);
}

#[test]
fn given_rust_match_with_four_nontrivial_arms_when_scanned_then_reports_four_arms() {
    let code = "fn test_match(x: i32) {\n    match x {\n        1 => {\n            if true {\n                let a = 1;\n            }\n        }\n        2 => {\n            if true {\n                let a = 2;\n            }\n        }\n        3 => {\n            let a = 1;\n            a + 1;\n        }\n        4 => {\n            let b = 2;\n            b + 2;\n        }\n        _ => {}\n    }\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Rust).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics.len());
    assert_eq!(4, metrics[0].max_nontrivial_arms);
}

#[test]
fn given_pure_lookup_when_and_match_tables_when_scanned_then_zero_nontrivial_arms() {
    let kt_code = "fun lookup(x: Int) = when (x) {\n    1 -> \"a\"\n    2 -> \"b\"\n    3 -> \"c\"\n    4 -> \"d\"\n    5 -> \"e\"\n    else -> \"f\"\n}\n";
    let kt_tokens = TokenScanner::new(kt_code, SourceLanguage::Kotlin).scan();
    let kt_metrics = ComplexityScanner::new(kt_tokens, SourceLanguage::Kotlin).scan_functions();
    assert_eq!(1, kt_metrics.len());
    assert_eq!(0, kt_metrics[0].max_nontrivial_arms);
    assert_eq!(0, kt_metrics[0].branch_count);

    let rs_code = "fn lookup(x: i32) -> &'static str {\n    match x {\n        1 => \"a\",\n        2 => \"b\",\n        3 => \"c\",\n        4 => \"d\",\n        5 => \"e\",\n        _ => \"f\",\n    }\n}\n";
    let rs_tokens = TokenScanner::new(rs_code, SourceLanguage::Rust).scan();
    let rs_metrics = ComplexityScanner::new(rs_tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, rs_metrics.len());
    assert_eq!(0, rs_metrics[0].max_nontrivial_arms);
    assert_eq!(0, rs_metrics[0].branch_count);
}

#[test]
fn given_rust_lifetime_double_ref_and_zero_arg_closure_when_scanned_then_zero_branches() {
    let code = "fn complex_branches<'a>(x: &'a i32, opt: Option<i32>) {\n    let r = &&x;\n    let v = opt.unwrap_or_else(|| 0);\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Rust).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics.len());
    assert_eq!(0, metrics[0].branch_count);
}

#[test]
fn given_function_over_six_branches_when_scanned_then_reports_branch_count() {
    let code = "fn many_branches(a: bool, b: bool, c: bool, d: bool) {\n    if a && b {\n        if c || d {\n            for _ in 0..10 {\n                while false {}\n            }\n        } else if a {\n        }\n    }\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Rust).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics.len());
    assert!(metrics[0].branch_count > 6);
}

#[test]
fn given_rust_strings_and_nested_comments_with_keywords_when_scanned_then_ignored() {
    let code = "fn ignored() {\n    let s = \"if (a && b) when {}\";\n    let rs_raw = r#\"if a && b { match x {} }\"#;\n    // if true match x {}\n    /* /* if */ */\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Rust).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics.len());
    assert_eq!(0, metrics[0].branch_count);
}

#[test]
fn given_kotlin_raw_strings_and_templates_with_keywords_when_scanned_then_ignored() {
    let code = "fun ignored() {\n    val kt_raw = \"\"\"if (a && b) when {}\"\"\";\n    val interp = \"${foo()}\";\n    // if true when {}\n    /* /* if */ */\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Kotlin).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Kotlin).scan_functions();
    assert_eq!(1, metrics.len());
    assert_eq!(0, metrics[0].branch_count);
}

#[test]
fn given_rust_commaless_block_match_arms_when_scanned_then_counts_all_four_arms() {
    let code = "fn test_match(x: i32, y: i32) {\n    match x {\n        1 => match y { 0 => 1, _ => 2 }\n        2 => match y { 0 => 3, _ => 4 }\n        3 => if y > 0 { 5 } else if y < 0 { 6 } else { 7 }\n        4 => loop { break 8; }\n        _ => 0,\n    }\n}\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Rust).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Rust).scan_functions();
    assert_eq!(1, metrics.len());
    assert_eq!(4, metrics[0].max_nontrivial_arms);
}

#[test]
fn given_kotlin_char_quote_inside_string_template_when_scanned_then_subsequent_function_scanned() {
    let body: String = (0..40)
        .map(|index| format!("    val v_{index} = {index}\n"))
        .collect();
    let code = format!(
        "fun stripQuotes(s: String) = \"${{s.trim('\"')}}\"\n\nfun hugeFunction() {{\n{body}}}\n"
    );
    let tokens = TokenScanner::new(&code, SourceLanguage::Kotlin).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Kotlin).scan_functions();
    assert_eq!(2, metrics.len());
    assert_eq!("hugeFunction", metrics[1].name);
    assert_eq!(40, metrics[1].body_lines);
}

#[test]
fn given_kotlin_annotation_after_expression_body_when_scanned_then_does_not_inflate_line_count() {
    let code = "fun shortExpr(x: Int): Int = x + 1\n\n@Suppress(\"UNUSED\")\n@JvmName(\"other\")\nfun nextFunc(y: Int): Int = y + 2\n";
    let tokens = TokenScanner::new(code, SourceLanguage::Kotlin).scan();
    let metrics = ComplexityScanner::new(tokens, SourceLanguage::Kotlin).scan_functions();
    assert_eq!(2, metrics.len());
    assert_eq!("shortExpr", metrics[0].name);
    assert_eq!(1, metrics[0].body_lines);
    assert_eq!("nextFunc", metrics[1].name);
    assert_eq!(1, metrics[1].body_lines);
}
