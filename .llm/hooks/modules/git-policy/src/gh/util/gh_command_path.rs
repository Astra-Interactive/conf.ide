use crate::gh::model::GhWord;

pub(crate) fn collect_command_words(arguments: &[String]) -> Vec<GhWord> {
    let mut words = Vec::new();
    let mut is_skipped = false;
    for (index, argument) in arguments.iter().enumerate() {
        if is_skipped {
            is_skipped = false;
        } else if argument == "-R" || argument == "--repo" {
            is_skipped = true;
        } else if !argument.starts_with('-') {
            words.push(GhWord {
                index,
                name: argument.clone(),
            });
            if words.len() == 2 {
                break;
            }
        }
    }
    words
}
