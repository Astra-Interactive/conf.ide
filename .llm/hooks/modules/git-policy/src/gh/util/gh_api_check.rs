use crate::gh::model::GhApiCall;
use crate::gh::util::{has_graphql_write, is_graphql_route, is_write_route};
use crate::model::DenialReason;

const VALUE_OPTIONS: [&str; 17] = [
    "-X",
    "--method",
    "-f",
    "--raw-field",
    "-F",
    "--field",
    "-H",
    "--header",
    "--input",
    "-q",
    "--jq",
    "-t",
    "--template",
    "--hostname",
    "--cache",
    "-p",
    "--preview",
];

const FIELD_OPTIONS: [&str; 5] = ["-f", "--raw-field", "-F", "--field", "--input"];

const SHORT_VALUES: &str = "XHfFqtp";

fn parse_api_call(arguments: &[String]) -> GhApiCall {
    let mut method = None;
    let mut path = None;
    let mut fields = Vec::new();
    let mut has_input = false;
    let mut pending: Option<String> = None;
    for argument in arguments {
        let is_short = argument.strip_prefix('-').is_some_and(|rest| {
            rest.starts_with(|symbol: char| symbol.is_ascii_alphabetic()) && !rest.contains('\n')
        });
        if let Some(option) = pending.take() {
            match option.as_str() {
                "-X" | "--method" => method = Some(argument.to_uppercase()),
                "--input" => has_input = true,
                other if FIELD_OPTIONS.contains(&other) => fields.push(argument.clone()),
                _ => {}
            }
        } else if argument.starts_with("--") {
            let assigned = argument.split_once('=');
            let option = assigned.map_or(argument.as_str(), |(option, _)| option);
            has_input = has_input || option == "--input";
            match assigned {
                None => {
                    let takes_value = VALUE_OPTIONS.contains(&option);
                    pending = takes_value.then(|| option.to_owned());
                }
                Some((_, value)) if option == "--method" => method = Some(value.to_uppercase()),
                Some((_, value)) if FIELD_OPTIONS.contains(&option) => {
                    fields.push(value.to_owned());
                }
                Some(_) => {}
            }
        } else if is_short {
            let mut letters = argument.char_indices().skip(1);
            let found = letters.find(|(_, letter)| SHORT_VALUES.contains(*letter));
            let Some((position, letter)) = found else {
                continue;
            };
            let value = argument[position + 1..].trim_start_matches('=');
            if value.is_empty() {
                pending = Some(format!("-{letter}"));
            } else if letter == 'X' {
                method = Some(value.to_uppercase());
            } else if letter == 'f' || letter == 'F' {
                fields.push(value.to_owned());
            }
        } else if !argument.starts_with('-') && path.is_none() {
            path = Some(argument.clone());
        }
    }
    GhApiCall {
        method,
        path,
        fields,
        has_input,
    }
}

pub(crate) fn check_gh_api(arguments: &[String]) -> Result<(), DenialReason> {
    let call = parse_api_call(arguments);
    let Some(path) = &call.path else {
        return Ok(());
    };
    let route = path
        .split_once('?')
        .map_or(path.as_str(), |(route, _)| route);
    if is_graphql_route(route) {
        let mut queries = call.fields.iter().filter_map(|field| {
            let (name, query) = field.split_once('=').unwrap_or((field.as_str(), ""));
            (name == "query").then_some(query)
        });
        let is_unread = |query: &str| query.starts_with('@') || !query.contains('{');
        let is_hidden = call.has_input || queries.any(is_unread);
        if is_hidden || has_graphql_write(&call.fields.join(" ")) {
            return Err(DenialReason::GraphqlWrite);
        }
        return Ok(());
    }
    let has_body = !call.fields.is_empty() || call.has_input;
    let fallback = if has_body { "POST" } else { "GET" };
    let given = call.method.as_deref().filter(|method| !method.is_empty());
    let is_writing = given.unwrap_or(fallback) != "GET";
    if is_writing && is_write_route(route) {
        return Err(DenialReason::ApiWrite);
    }
    Ok(())
}
