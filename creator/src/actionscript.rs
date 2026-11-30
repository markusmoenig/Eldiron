use rusterix::vm::{Execution, HostHandler, Scanner, TokenType, VM, VMValue};

pub const EDITOR_ACTION_FUNCTION: &str = "editor_action";
pub const EDITOR_TOOL_FUNCTION: &str = "editor_tool";

/// A validated command emitted by an Eldrin editor-action script.
///
/// Parameters use the same TOML representation as the sidebar action editor. This keeps the
/// scripting bridge independent of localized labels and avoids inventing a second parameter
/// format while Eldrin values are still intentionally small.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorActionRequest {
    pub command_id: String,
    pub parameters_toml: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EditorAutomationRequest {
    Action(EditorActionRequest),
    SelectTool { command_id: String },
}

#[derive(Default)]
struct EditorActionHost {
    requests: Vec<EditorAutomationRequest>,
    error: Option<String>,
}

impl HostHandler for EditorActionHost {
    fn on_host_call(&mut self, name: &str, args: &[VMValue]) -> Option<VMValue> {
        match name {
            EDITOR_ACTION_FUNCTION => {
                let Some(command_id) = args.first().and_then(VMValue::as_string) else {
                    self.error = Some("editor_action command id must be a string".to_string());
                    return Some(VMValue::from_bool(false));
                };
                let Some(parameters_toml) = args.get(1).and_then(VMValue::as_string) else {
                    self.error = Some("editor_action parameters must be a TOML string".to_string());
                    return Some(VMValue::from_bool(false));
                };

                self.requests
                    .push(EditorAutomationRequest::Action(EditorActionRequest {
                        command_id: command_id.to_string(),
                        parameters_toml: parameters_toml.to_string(),
                    }));
                Some(VMValue::from_bool(true))
            }
            EDITOR_TOOL_FUNCTION => {
                let Some(command_id) = args.first().and_then(VMValue::as_string) else {
                    self.error = Some("editor_tool command id must be a string".to_string());
                    return Some(VMValue::from_bool(false));
                };
                self.requests.push(EditorAutomationRequest::SelectTool {
                    command_id: command_id.to_string(),
                });
                Some(VMValue::from_bool(true))
            }
            _ => None,
        }
    }
}

/// Parses and executes the pure Eldrin portion of an editor-action script.
///
/// The host only records requests. Creator applies them afterwards on the UI thread through the
/// normal action implementation, preserving applicability checks and undo behavior.
pub fn collect_editor_automation_requests(
    source: &str,
) -> Result<Vec<EditorAutomationRequest>, String> {
    collect_requests(source, None)
}

pub(crate) fn collect_assistant_editor_requests(
    source: &str,
) -> Result<Vec<EditorAutomationRequest>, String> {
    if source.len() > 16 * 1024 {
        return Err("Editor script exceeds 16 KiB".into());
    }
    check_assistant_source(source)?;
    let requests = collect_requests(source, Some(10_000))?;
    if requests.len() > 128 {
        return Err("Editor script exceeds 128 actions or tool selections".into());
    }
    Ok(requests)
}

/// The model supplies project source, while the editor owns host file access.
pub(crate) fn check_assistant_source(source: &str) -> Result<(), String> {
    let mut scanner = Scanner::new(source.to_owned());
    let mut depth: usize = 0;
    let mut statement_tokens = 0;
    loop {
        match scanner.scan_token().kind {
            TokenType::Eof => return Ok(()),
            TokenType::Import => return Err("Assistant scripts cannot import host files".into()),
            TokenType::LeftBrace | TokenType::LeftParen => depth += 1,
            TokenType::RightBrace | TokenType::RightParen => depth = depth.saturating_sub(1),
            TokenType::Semicolon => statement_tokens = 0,
            _ => {}
        }
        statement_tokens += 1;
        if depth > 48 || statement_tokens > 512 {
            return Err("Split the script into smaller expressions or statements".into());
        }
    }
}

fn collect_requests(
    source: &str,
    instructions: Option<usize>,
) -> Result<Vec<EditorAutomationRequest>, String> {
    let mut vm = VM::default();
    vm.register_host_function(EDITOR_ACTION_FUNCTION, 2)?;
    vm.register_host_function(EDITOR_TOOL_FUNCTION, 1)?;
    let program = vm.prepare_str(source).map_err(|error| error.to_string())?;
    let mut execution = Execution::new(program.globals);
    let mut host = EditorActionHost::default();
    if let Some(instructions) = instructions {
        execution.execute_host_bounded(&program.body, &program, &mut host, instructions)?;
    } else {
        execution.execute_host(&program.body, &program, &mut host);
    }

    if let Some(error) = host.error {
        Err(error)
    } else {
        Ok(host.requests)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assistant_editor_scripts_are_project_local_and_bounded() {
        assert!(
            collect_assistant_editor_requests(r#"import "outside.eldrin";"#)
                .unwrap_err()
                .contains("host files")
        );
        assert_eq!(
            collect_assistant_editor_requests(r#"editor_tool("tool.geometry");"#)
                .unwrap()
                .len(),
            1
        );
        let script = r#"for (let i = 0; i < 100000; i = i + 1) { editor_tool("tool.geometry"); }"#;
        let error = collect_assistant_editor_requests(script).unwrap_err();
        assert!(error.contains("execution budget"), "{error}");
        assert!(check_assistant_source("日本語").is_ok());
    }

    #[test]
    fn eldrin_collects_ordered_editor_action_requests() {
        let requests = collect_editor_automation_requests(
            r#"
                editor_tool("tool.geometry");
                editor_action("camera.isometric", "");
                editor_action("face.extrude", "amount = 2");
            "#,
        )
        .unwrap();

        assert_eq!(
            requests,
            vec![
                EditorAutomationRequest::SelectTool {
                    command_id: "tool.geometry".to_string(),
                },
                EditorAutomationRequest::Action(EditorActionRequest {
                    command_id: "camera.isometric".to_string(),
                    parameters_toml: String::new(),
                }),
                EditorAutomationRequest::Action(EditorActionRequest {
                    command_id: "face.extrude".to_string(),
                    parameters_toml: "amount = 2".to_string(),
                }),
            ]
        );
    }

    #[test]
    fn eldrin_rejects_non_string_editor_action_arguments() {
        for source in [
            r#"editor_action("face.extrude", 2);"#,
            r#"editor_action("face.extrude", 0);"#,
            r#"editor_action("face.extrude", false);"#,
            r#"editor_action("face.extrude", vec2(0,0));"#,
        ] {
            let error = collect_editor_automation_requests(source).unwrap_err();
            assert!(error.contains("TOML string"), "{error}");
        }
        let error = collect_editor_automation_requests("editor_tool(0);").unwrap_err();
        assert!(error.contains("command id must be a string"));
    }
}
