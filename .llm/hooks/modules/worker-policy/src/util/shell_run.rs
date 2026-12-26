use crate::model::PieceAction;
use crate::util::is_gradle_build;

const SHELL_VALUE_OPTIONS: [&str; 4] = ["-o", "+o", "-O", "+O"];

fn is_flag_cluster(word: &str, flag: char) -> bool {
    let Some(cluster) = word.strip_prefix('-') else {
        return false;
    };
    cluster.chars().all(|letter| letter.is_ascii_alphabetic()) && cluster.contains(flag)
}

fn compute_operand_start(words: &[String]) -> usize {
    let mut index = 1;
    while let Some(word) = words.get(index) {
        if !word.starts_with(['-', '+']) {
            break;
        }
        let takes_value = SHELL_VALUE_OPTIONS.contains(&word.as_str());
        index += if takes_value { 2 } else { 1 };
    }
    index.min(words.len())
}

pub(crate) fn inspect_shell(words: &[String], input: Vec<String>, can_nest: bool) -> PieceAction {
    let flag_position = words
        .iter()
        .skip(1)
        .position(|word| is_flag_cluster(word, 'c'));
    let script = flag_position.and_then(|position| words.get(position + 2));
    let operands = words
        .get(compute_operand_start(words)..)
        .unwrap_or_default();
    let options = words.iter().take(words.len() - operands.len()).skip(1);
    let mut option_words = options.map(String::as_str);
    let reads_stdin = operands.is_empty() || option_words.any(|word| is_flag_cluster(word, 's'));
    match script {
        Some(script) if can_nest => PieceAction::Inspect(vec![script.clone()]),
        None if reads_stdin && can_nest => PieceAction::Inspect(input),
        None if is_gradle_build(operands) => PieceAction::Refuse,
        Some(_) | None => PieceAction::Allow,
    }
}
