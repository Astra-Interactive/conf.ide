use crate::model::{Denial, DenialReason, HomeDirectory, Inspection, Invocation, Script};
use crate::shell::lexer::ScriptLexer;
use crate::shell::model::SimpleCommand;
use crate::shell::tokenizer::ShlexTokenizer;
use crate::shell::util::{
    collect_substitutions, find_redirection_target, find_shell_script, has_push_or_merge,
    is_assignment, is_shell,
};
use crate::util::{StrExt, join_path, split_base_name};
use std::sync::Arc;

pub(crate) struct ScriptExpander {
    home: HomeDirectory,
}

impl ScriptExpander {
    pub(crate) fn new(home: HomeDirectory) -> Self {
        Self { home }
    }

    fn split_words(piece: &str) -> Vec<String> {
        ShlexTokenizer::split(piece).unwrap_or_else(|_| {
            let words = piece.split_spaces();
            words.into_iter().map(str::to_owned).collect()
        })
    }

    fn split_command(piece: &str) -> SimpleCommand {
        let words = Self::split_words(piece);
        let mut kept = Vec::new();
        let mut herestrings = Vec::new();
        let mut is_skipped = false;
        for (index, word) in words.iter().enumerate() {
            if is_skipped {
                is_skipped = false;
            } else if let Some(text) = word.strip_prefix("<<<") {
                let following = words.get(index + 1).map_or("", String::as_str);
                let herestring = if text.is_empty() { following } else { text };
                herestrings.push(herestring.to_owned());
                is_skipped = text.is_empty();
            } else if let Some(delimiter) = word.strip_prefix("<<") {
                is_skipped = delimiter.trim_matches(['-', '\'', '"', '\\']).is_empty();
            } else if let Some(target) = find_redirection_target(word) {
                is_skipped = target.is_empty();
            } else {
                kept.push(word.clone());
            }
        }
        let prefix_length = kept
            .iter()
            .take_while(|word| Self::WRAPPERS.contains(&word.as_str()) || is_assignment(word))
            .count();
        let words = kept.split_off(prefix_length);
        let assignments = kept.iter().filter_map(|word| word.split_once('='));
        SimpleCommand {
            words,
            assigned: assignments.map(|(name, _)| name.to_owned()).collect(),
            is_wrapped: kept.iter().any(|word| !word.contains('=')),
            herestrings,
        }
    }

    fn expand_shell(
        invocation: &Invocation,
        name: &str,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        if invocation.level >= 3 {
            if has_push_or_merge(command) {
                return Err(DenialReason::NestedTooDeep.into_denial(&invocation.piece));
            }
            return Ok(Vec::new());
        }
        let words = &invocation.words;
        let scripts = match name {
            "eval" => vec![words[1..].join(" ")],
            "trap" => words.iter().skip(1).take(1).cloned().collect(),
            _ => {
                let script = find_shell_script(words);
                let has_only_options = words.iter().skip(1).all(|word| word.starts_with('-'));
                let is_reading_input = script.is_none() && has_only_options;
                let is_unseen = is_reading_input && invocation.inputs.is_empty();
                if is_unseen && has_push_or_merge(command) {
                    return Err(DenialReason::PipedShell.into_denial(&invocation.piece));
                }
                match script {
                    Some(script) => vec![script.to_owned()],
                    None if is_reading_input => invocation.inputs.to_vec(),
                    None => Vec::new(),
                }
            }
        };
        let inspections = scripts.into_iter().map(|text| {
            Inspection::Script(Script {
                text,
                directory: invocation.directory.clone(),
                level: invocation.level + 1,
            })
        });
        Ok(inspections.collect())
    }

    pub(crate) fn expand_command(
        &self,
        invocation: &Invocation,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let Some(first) = invocation.words.first() else {
            return Ok(Vec::new());
        };
        if first.starts_with(['$', '`', '-']) {
            if has_push_or_merge(command) {
                return Err(DenialReason::RuntimeCommandName.into_denial(&invocation.piece));
            }
            return Ok(Vec::new());
        }
        let name = split_base_name(first);
        if is_shell(name) || name == "eval" || name == "trap" {
            return Self::expand_shell(invocation, name, command);
        }
        if name == "git" {
            return Ok(vec![Inspection::Git(invocation.clone())]);
        }
        if name == "gh" {
            return Ok(vec![Inspection::Gh(invocation.clone())]);
        }
        if !invocation.is_scanned {
            return Ok(Vec::new());
        }
        let nested = invocation.words.iter().enumerate().skip(1);
        let tools = nested.filter(|(_, word)| {
            let tool = split_base_name(word);
            matches!(tool, "git" | "gh" | "eval") || is_shell(tool)
        });
        let inspections = tools.map(|(index, _)| {
            Inspection::Command(Invocation {
                words: invocation.words[index..].to_vec(),
                is_alone: false,
                is_scanned: false,
                ..invocation.clone()
            })
        });
        Ok(inspections.collect())
    }

    pub(crate) fn expand_script(
        &self,
        script: &Script,
        command: &str,
    ) -> Result<Vec<Inspection>, Denial> {
        let lexed = ScriptLexer::lex(&script.text).map_err(|error| {
            let reason = DenialReason::CheckFailed {
                exception: "RecursionError".to_owned(),
                message: error.to_string(),
            };
            reason.into_denial(command)
        })?;
        let is_single = script.level == 0 && lexed.pieces.len() == 1 && lexed.bodies.is_empty();
        let expanded = lexed.bodies.iter().filter(|body| !body.is_quoted);
        let substitutions = expanded.flat_map(|body| collect_substitutions(&body.text));
        let mut inspections: Vec<Inspection> = substitutions
            .map(|text| {
                Inspection::Script(Script {
                    text,
                    directory: script.directory.clone(),
                    level: script.level + 1,
                })
            })
            .collect();
        let bodies: Arc<[String]> = lexed.bodies.iter().map(|body| body.text.clone()).collect();
        let mut directory = script.directory.clone();
        for piece in lexed.pieces {
            let parsed = Self::split_command(&piece);
            let Some(first) = parsed.words.first() else {
                continue;
            };
            if split_base_name(first) == "cd" {
                let target = parsed.words.get(1).map_or("~", String::as_str);
                directory = join_path(&directory, &self.home.expand(target));
                continue;
            }
            let inputs = if parsed.herestrings.is_empty() {
                Arc::clone(&bodies)
            } else {
                bodies.iter().cloned().chain(parsed.herestrings).collect()
            };
            let is_plain = parsed.assigned.is_empty() && !parsed.is_wrapped;
            inspections.push(Inspection::Command(Invocation {
                piece,
                words: parsed.words,
                directory: directory.clone(),
                level: script.level,
                is_alone: is_single && is_plain,
                is_scanned: true,
                assigned: parsed.assigned,
                inputs,
                overrides: Vec::new(),
            }));
        }
        Ok(inspections)
    }

    const WRAPPERS: [&str; 16] = [
        "env", "command", "exec", "nohup", "time", "sudo", "!", "{", "}", "if", "then", "else",
        "elif", "do", "while", "until",
    ];
}
