use crate::shell::lexer::ScriptLexer;
use crate::shell::model::CommandSeparator;

#[test]
fn given_single_command_when_lexed_then_produces_single_piece() {
    let result = ScriptLexer::lex("git push -u origin feat/x").unwrap();
    assert_eq!(result.pieces.len(), 1);
    assert!(result.separators.is_empty());
    assert!(!result.has_grouping);
}

#[test]
fn given_and_pair_when_lexed_then_produces_pieces_and_separator() {
    let result = ScriptLexer::lex("cd /abs/dir && git push -u origin feat/x").unwrap();
    assert_eq!(
        result.pieces,
        vec!["cd /abs/dir", "git push -u origin feat/x"]
    );
    assert_eq!(result.separators, vec![CommandSeparator::And]);
    assert!(!result.has_grouping);
}

#[test]
fn given_other_separators_when_lexed_then_produces_other() {
    let result = ScriptLexer::lex("cd /abs/dir ; git push").unwrap();
    assert_eq!(result.separators, vec![CommandSeparator::Other]);

    let result_or = ScriptLexer::lex("cd /abs/dir || git push").unwrap();
    assert_eq!(result_or.separators, vec![CommandSeparator::Other]);

    let result_amp = ScriptLexer::lex("cd /abs/dir & git push").unwrap();
    assert_eq!(result_amp.separators, vec![CommandSeparator::Other]);

    let result_nl = ScriptLexer::lex("cd /abs/dir\ngit push").unwrap();
    assert_eq!(result_nl.separators, vec![CommandSeparator::Newline]);
}

#[test]
fn given_chained_separators_when_lexed_then_produces_other() {
    let result = ScriptLexer::lex("cd /abs/dir && && git push").unwrap();
    assert_eq!(result.separators, vec![CommandSeparator::Other]);

    let result_semi = ScriptLexer::lex("cd /abs/dir ; && git push").unwrap();
    assert_eq!(result_semi.separators, vec![CommandSeparator::Other]);
}

#[test]
fn given_grouping_when_lexed_then_sets_has_grouping() {
    let result = ScriptLexer::lex("(cd /abs/dir) && git push").unwrap();
    assert!(result.has_grouping);

    let result_subst = ScriptLexer::lex("cd $(echo /abs/dir) && git push").unwrap();
    assert!(result_subst.has_grouping);

    let result_bt = ScriptLexer::lex("cd `echo /abs/dir` && git push").unwrap();
    assert!(result_bt.has_grouping);
}

#[test]
fn given_trailing_separator_when_lexed_then_retains_separator() {
    let result = ScriptLexer::lex("cd /abs/dir && git push;").unwrap();
    assert_eq!(result.separators.len(), 2);

    let result_single = ScriptLexer::lex("git push;").unwrap();
    assert_eq!(result_single.separators.len(), 1);
}

#[test]
fn given_trailing_newline_when_lexed_then_separators_empty() {
    let result = ScriptLexer::lex("git push -u origin feat/x\n").unwrap();
    assert!(result.separators.is_empty());
}

#[test]
fn given_and_and_trailing_newline_when_lexed_then_separators_and() {
    let result = ScriptLexer::lex("cd /abs/dir && git push -u origin feat/x\n").unwrap();
    assert_eq!(result.separators, vec![CommandSeparator::And]);
}

#[test]
fn given_and_and_semi_newline_when_lexed_then_separators_and_other() {
    let result = ScriptLexer::lex("cd /abs/dir && git push -u origin feat/x;\n").unwrap();
    assert_eq!(
        result.separators,
        vec![CommandSeparator::And, CommandSeparator::Other]
    );
}

#[test]
fn given_amp_and_newline_when_lexed_then_separators_other() {
    let result = ScriptLexer::lex("git push -u origin feat/x &\n").unwrap();
    assert_eq!(result.separators, vec![CommandSeparator::Other]);
}
