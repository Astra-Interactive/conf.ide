use crate::caller::model::Caller;

pub(crate) fn resolve_agent_caller(agent: &str) -> Caller {
    Caller {
        may_commit: Caller::COMMITTING.contains(&agent),
        may_push: Caller::PUSHING.contains(&agent),
        description: format!("agent '{agent}'"),
    }
}

pub(crate) fn resolve_window_caller(windows: &[&str]) -> Caller {
    let description = if windows.is_empty() {
        "the main thread (in Codex, or an agent while no committing agent runs)".to_owned()
    } else {
        format!("a session with an open {} window", windows.join(", "))
    };
    Caller {
        may_commit: windows.iter().any(|name| Caller::COMMITTING.contains(name)),
        may_push: windows.iter().any(|name| Caller::PUSHING.contains(name)),
        description,
    }
}
