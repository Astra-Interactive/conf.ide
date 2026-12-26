use crate::util::CharExt;

const GRAPHQL_WRITES: [&str; 7] = [
    "mergePullRequest",
    "mergeBranch",
    "createCommitOnBranch",
    "createRef",
    "deleteRef",
    "enablePullRequestAutoMerge",
    "enqueuePullRequest",
];

fn normalize_route(route: &str) -> String {
    let folded: String = route
        .chars()
        .map(|symbol| match symbol {
            '\u{17f}' => 's',
            '\u{130}' | '\u{131}' => 'i',
            other => other.to_ascii_lowercase(),
        })
        .collect();
    folded.strip_suffix('\n').unwrap_or(&folded).to_owned()
}

pub(crate) fn is_graphql_route(route: &str) -> bool {
    let normalized = normalize_route(route);
    let trimmed = normalized.strip_suffix('/').unwrap_or(&normalized);
    trimmed == "graphql" || trimmed.ends_with("/graphql")
}

pub(crate) fn is_write_route(route: &str) -> bool {
    let normalized = normalize_route(route);
    let segments: Vec<&str> = normalized.split('/').collect();
    let is_reference = segments.windows(2).any(|pair| pair == ["git", "refs"]);
    let is_content = segments
        .iter()
        .skip(1)
        .any(|segment| *segment == "contents");
    if is_reference || is_content {
        return true;
    }
    let trimmed = normalized.strip_suffix('/').unwrap_or(&normalized);
    if trimmed.ends_with("/merges") || trimmed.ends_with("/merge-upstream") {
        return true;
    }
    let ending: Vec<&str> = trimmed.rsplitn(4, '/').collect();
    matches!(ending.as_slice(), ["merge", number, "pulls", _] if !number.is_empty())
}

pub(crate) fn has_graphql_write(text: &str) -> bool {
    if GRAPHQL_WRITES.iter().any(|name| text.contains(name)) {
        return true;
    }
    text.match_indices("updateRef").any(|(start, found)| {
        let rest = &text[start + found.len()..];
        let rest = rest.strip_prefix('s').unwrap_or(rest);
        !rest.chars().next().is_some_and(CharExt::is_python_word)
    })
}
