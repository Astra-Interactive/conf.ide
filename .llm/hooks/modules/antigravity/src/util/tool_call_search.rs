use crate::model::ToolCall;
use serde_json::Value;

pub(crate) fn find_tool_call(payload: &Value) -> Option<ToolCall> {
    let tool_call = payload.get("toolCall")?;
    let name_field = tool_call.get("name")?;
    let name = name_field.as_str()?;
    let arguments_field = tool_call.get("args")?;
    let arguments = arguments_field.as_object()?;
    Some(ToolCall {
        name: name.to_owned(),
        arguments: arguments.clone(),
    })
}
