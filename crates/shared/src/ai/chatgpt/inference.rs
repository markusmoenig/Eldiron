use super::*;
use std::{
    io::{BufRead, BufReader, Read},
    time::Instant,
};
// Catalog entries include substantial service metadata beyond the picker fields.
// This bound is separate from credentials, error responses and turn output.
const MAX_MODEL_CATALOG: usize = 16 * 1024 * 1024;
const MAX_STREAM_EVENT_BYTES: usize = 8 * 1024 * 1024;
const MAX_RETAINED_STREAM_BYTES: usize = 16 * 1024 * 1024;
const MAX_RETAINED_STREAM_ITEMS: usize = 1024;

pub struct ResponsesClient {
    pub(super) manager: Manager,
    pub(super) account: Uuid,
    pub(super) model: String,
}
impl Provider for ResponsesClient {
    fn complete(&self, instructions: &str, context: &Json) -> Result<Json, String> {
        let started = Instant::now();
        let token = self
            .manager
            .access_token(self.account, Duration::from_secs(10))?;
        let remaining = Duration::from_secs(28)
            .checked_sub(started.elapsed())
            .filter(|d| *d > Duration::from_secs(1))
            .ok_or("ChatGPT credential refresh timed out.")?;
        request(
            &format!("{RESOURCE}/responses"),
            &token,
            &self.model,
            instructions,
            context,
            remaining,
        )
    }
}

pub struct ResponsesOutput {
    pub items: Vec<Json>,
    pub text: String,
}

impl ResponsesClient {
    pub fn respond(
        &self,
        instructions: &str,
        input: &[Json],
        tools: &[Json],
        timeout: Duration,
    ) -> Result<ResponsesOutput, String> {
        let started = Instant::now();
        let body = json!({
            "model": self.model,
            "instructions": instructions,
            "input": input,
            "tools": tools,
            "include": ["reasoning.encrypted_content"],
            "store": false,
            "stream": true,
        })
        .to_string();
        if body.len() > 8 * 1024 * 1024 {
            return Err("ChatGPT context exceeds the request limit. Try a smaller task.".into());
        }
        let token = self
            .manager
            .access_token(self.account, timeout.min(Duration::from_secs(10)))?;
        let remaining = timeout
            .checked_sub(started.elapsed())
            .filter(|remaining| !remaining.is_zero())
            .ok_or("Timed out waiting for ChatGPT's reply.")?;
        let items = send_response(
            &format!("{RESOURCE}/responses"),
            &token,
            &body,
            remaining,
        )?;
        let text = output_text(&items)?;
        Ok(ResponsesOutput { items, text })
    }
}

fn request(
    endpoint: &str,
    token: &str,
    model: &str,
    instructions: &str,
    context: &Json,
    timeout: Duration,
) -> Result<Json, String> {
    // JSON mode validates input messages separately from the instructions field.
    // Keep this host-owned instruction explicit even when player/context text
    // contains no mention of JSON.
    let body=json!({"model":model,"instructions":instructions,"input":[
        {"role":"developer","content":"Return only JSON following the response contract in the instructions."},
        {"role":"user","content":context.to_string()}
    ],"store":false,"stream":true,"text":{"format":{"type":"json_object"}}}).to_string();
    if body.len() > 64 * 1024 {
        return Err("ChatGPT context exceeds the request limit.".into());
    }
    let items = send_response(endpoint, token, &body, timeout)?;
    parse_terminal_output(&items)
}

fn send_response(
    endpoint: &str,
    token: &str,
    body: &str,
    timeout: Duration,
) -> Result<Vec<Json>, String> {
    let response = agent(timeout)
        .post(endpoint)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/json")
        .set("Accept", "text/event-stream")
        .send_string(body)
        .map_err(|error| inference_http_error(error, token))?;
    parse_stream(response.into_reader())
}
fn inference_http_error(error: ureq::Error, token: &str) -> String {
    match error {
        ureq::Error::Status(status, response) => {
            let request_id = response.header("x-request-id").map(str::to_string);
            let data = read_json(response).ok();
            diagnostic(status, data.as_ref(), request_id.as_deref(), token)
        }
        other => http_error(other),
    }
}
fn diagnostic(status: u16, data: Option<&Json>, request_id: Option<&str>, token: &str) -> String {
    let safe = |text: &str| {
        let text = if token.is_empty() {
            text.to_string()
        } else {
            text.replace(token, "[redacted]")
        };
        text.chars()
            .filter(|c| !c.is_control())
            .take(512)
            .collect::<String>()
    };
    let mut text = format!("ChatGPT returned HTTP {status}");
    if let Some(data) = data {
        if let Some(message) = data["error"]["message"]
            .as_str()
            .or(data["detail"].as_str())
            .or(data["message"].as_str())
        {
            text.push_str(": ");
            text.push_str(&safe(message));
        }
        if let Some(param) = data["error"]["param"].as_str() {
            text.push_str(&format!(" (parameter: {})", safe(param)));
        }
        if let Some(code) = data["error"]["code"].as_str() {
            text.push_str(&format!(" (code: {})", safe(code)));
        }
    }
    if let Some(id) = request_id {
        text.push_str(&format!(" [request: {}]", safe(id)));
    }
    if status == 401 {
        text.push_str(" Sign in again if your session has expired.");
    }
    text
}
impl Manager {
    pub fn models(&self) -> Result<Vec<ModelInfo>, String> {
        let account = self.selected()?.ok_or("Sign in to ChatGPT first.")?;
        let token = self.access_token(account.id, Duration::from_secs(10))?;
        let response = agent(Duration::from_secs(15))
            .get(&format!("{RESOURCE}/models"))
            .set("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(http_error)?;
        let models = read_catalog(response)?;
        self.locked(|store| {
            let selected = store
                .accounts
                .iter_mut()
                .find(|a| a.id == account.id)
                .ok_or("ChatGPT account was removed.")?;
            if selected.model.is_none() {
                selected.model = Some(models[0].slug.clone());
                self.save(store)?;
            }
            Ok(())
        })?;
        Ok(models)
    }
}
fn read_catalog(response: ureq::Response) -> Result<Vec<ModelInfo>, String> {
    parse_models(&read_json_with_limit(
        response,
        MAX_MODEL_CATALOG,
        "ChatGPT model catalog",
    )?)
}
fn parse_models(data: &Json) -> Result<Vec<ModelInfo>, String> {
    let models = data["models"]
        .as_array()
        .ok_or("ChatGPT returned no model catalog.")?
        .iter()
        .filter(|m| m["visibility"] == "list")
        .filter_map(|m| {
            Some(ModelInfo {
                slug: m["slug"].as_str()?.into(),
                display_name: clean(m["display_name"].as_str()?),
            })
        })
        .collect::<Vec<_>>();
    if models.is_empty() {
        Err("No models are available for this ChatGPT account.".into())
    } else {
        Ok(models)
    }
}
fn parse_stream(reader: impl Read) -> Result<Vec<Json>, String> {
    let mut reader = BufReader::new(reader);
    let mut line = Vec::new();
    let mut data = Vec::new();
    let mut remaining = MAX_STREAM_EVENT_BYTES;
    let mut finished_items = std::collections::BTreeMap::new();
    let mut retained_bytes = 0;
    // The stream can repeat the same content in deltas and terminal records.
    // Bound individual events and retained output. The HTTP request timeout
    // bounds the stream's lifetime.
    loop {
        line.clear();
        let n = reader
            .by_ref()
            .take((remaining + 1) as u64)
            .read_until(b'\n', &mut line)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::TimedOut {
                    "Timed out waiting for ChatGPT's reply."
                } else {
                    "ChatGPT response stream was interrupted."
                }
            })?;
        if n > remaining {
            return Err(format!(
                "A ChatGPT stream event exceeded Creator's {} MiB event limit.",
                MAX_STREAM_EVENT_BYTES / (1024 * 1024)
            ));
        }
        if n == 0 {
            return Err("ChatGPT stream ended without completed inference.".into());
        }
        remaining -= n;
        let field = line.strip_suffix(b"\n").unwrap_or(&line);
        let field = field.strip_suffix(b"\r").unwrap_or(field);
        if let Some(value) = field.strip_prefix(b"data:") {
            if !data.is_empty() {
                data.push(b'\n');
            }
            data.extend_from_slice(value.strip_prefix(b" ").unwrap_or(value));
        }
        if !field.is_empty() {
            continue;
        }
        remaining = MAX_STREAM_EVENT_BYTES;
        if data.is_empty() {
            continue;
        }
        let event_bytes = data.len();
        let mut event: Json =
            serde_json::from_slice(&data).map_err(|_| "Invalid ChatGPT stream event.")?;
        data.clear();
        match event["type"].as_str() {
            Some("response.completed") => {
                let response = &mut event["response"];
                if response["status"] != "completed" {
                    return Err("ChatGPT inference did not complete.".into());
                }
                if let Json::Array(items) = response["output"].take()
                    && !items.is_empty()
                {
                    return Ok(items);
                }
                // Unstored responses can end with no output in the terminal
                // event. The completed items are still available in the stream.
                return Ok(finished_items.into_values().map(|(item, _)| item).collect());
            }
            Some("response.output_item.done") => {
                let index = event["output_index"]
                    .as_u64()
                    .ok_or("ChatGPT output item has no index.")?;
                let previous = finished_items.get(&index);
                retained_bytes = retained_bytes - previous.map_or(0, |(_, size)| *size) + event_bytes;
                if retained_bytes > MAX_RETAINED_STREAM_BYTES {
                    return Err(format!(
                        "ChatGPT's completed items exceeded Creator's {} MiB reply limit.",
                        MAX_RETAINED_STREAM_BYTES / (1024 * 1024)
                    ));
                }
                if previous.is_none() && finished_items.len() >= MAX_RETAINED_STREAM_ITEMS {
                    return Err(format!(
                        "ChatGPT returned more than {} completed items in one reply.",
                        MAX_RETAINED_STREAM_ITEMS
                    ));
                }
                finished_items.insert(index, (event["item"].take(), event_bytes));
            }
            Some("response.failed" | "response.incomplete" | "error") => {
                let code = event["response"]["error"]["code"]
                    .as_str()
                    .or(event["code"].as_str())
                    .unwrap_or("incomplete_response");
                let code = if code.len() < 100
                    && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    code
                } else {
                    "inference_failed"
                };
                return Err(format!(
                    "ChatGPT request failed ({code}). Check plan usage or sign in again."
                ));
            }
            _ => {}
        }
    }
}

fn parse_terminal_output(items: &[Json]) -> Result<Json, String> {
    let text = output_text(items)?;
    if text.len() > 8000 {
        return Err("ChatGPT reply exceeded the size limit.".into());
    }
    serde_json::from_str(&text)
        .map_err(|_| "ChatGPT did not return the required JSON object.".into())
}

fn output_text(items: &[Json]) -> Result<String, String> {
    let mut text = String::new();
    for item in items {
        if item["type"] != "message"
            || item["phase"]
                .as_str()
                .is_some_and(|phase| phase != "final_answer")
        {
            continue;
        }
        if let Some(content) = item["content"].as_array() {
            for part in content {
                match part["type"].as_str() {
                    Some("output_text") => text.push_str(
                        part["text"]
                            .as_str()
                            .ok_or("Invalid ChatGPT output text.")?,
                    ),
                    Some("refusal") => return Err("ChatGPT declined this request.".into()),
                    _ => {}
                }
            }
        }
    }
    Ok(text)
}

#[cfg(test)]
pub(super) mod test_support {
    use super::*;
    pub fn http(endpoint: &str) -> Result<Json, String> {
        request(
            endpoint,
            "test-access",
            "test-model",
            "Return JSON.",
            &json!({"player":"hello"}),
            Duration::from_secs(5),
        )
    }
    pub fn stream(data: &[u8]) -> Result<Json, String> {
        parse_terminal_output(&parse_stream(data)?)
    }
    pub fn diagnostic_message(status: u16, data: &Json, token: &str) -> String {
        diagnostic(status, Some(data), Some("req_test"), token)
    }
    pub fn catalog_response(response: ureq::Response) -> Result<Vec<ModelInfo>, String> {
        read_catalog(response)
    }
    pub fn catalog_limit() -> usize {
        MAX_MODEL_CATALOG
    }
    pub fn models(data: &Json) -> Result<Vec<ModelInfo>, String> {
        parse_models(data)
    }
}

#[cfg(test)]
#[test]
fn response_without_stored_output_replays_reasoning_and_tool_calls_in_order() {
    let reasoning = json!({"type": "reasoning", "id": "rs_1", "encrypted_content": "encrypted"});
    let call = json!({"type": "function_call", "call_id": "call_1", "namespace": "scepter", "name": "command", "arguments": "{}"});
    let event = |index, item: &Json| {
        format!(
            "data: {}\r\n\r\n",
            json!({"type": "response.output_item.done", "output_index": index, "item": item})
        )
    };
    let stream = format!(
        "{}{}data: {{\"type\":\"response.completed\",\"response\":{{\"status\":\"completed\",\"output\":[]}}}}\r\n\r\n",
        event(1, &call),
        event(0, &reasoning)
    );
    assert_eq!(parse_stream(stream.as_bytes()).unwrap(), [reasoning, call]);
}

#[cfg(test)]
#[test]
fn large_creator_stream_keeps_the_completed_tool_call() {
    let call = json!({
        "type": "function_call",
        "call_id": "call_windmill",
        "namespace": "scepter",
        "name": "command",
        "arguments": r#"{"command":"sector.lookup","params_json":"{\"label\":\"Windmill\"}"}"#,
    });
    let delta = format!(
        "event: response.function_call_arguments.delta\ndata: {}\n\n",
        json!({"type":"response.function_call_arguments.delta","delta":"some arguments"})
    );
    let mut stream = delta.repeat(1 + (512 * 1024) / delta.len());
    stream.push_str(&format!(
        "data: {}\n\ndata: {}\n\n",
        json!({"type":"response.output_item.done","output_index":0,"item":call}),
        json!({
            "type":"response.completed",
            "response":{"status":"completed","instructions":"x".repeat(600_000),"output":[]}
        })
    ));
    assert_eq!(parse_stream(stream.as_bytes()).unwrap(), [call]);
}

#[cfg(test)]
#[test]
fn oversized_stream_event_is_rejected_before_reading_an_unbounded_line() {
    let reader = b"data: "
        .as_slice()
        .chain(std::io::repeat(b'x'));
    let error = parse_stream(reader).unwrap_err();
    assert!(error.contains("8 MiB event limit"), "{error}");
}

#[cfg(test)]
#[test]
fn retained_stream_item_count_is_bounded() {
    let mut stream = String::new();
    for index in 0..=MAX_RETAINED_STREAM_ITEMS {
        use std::fmt::Write;
        writeln!(
            stream,
            "data: {}\n",
            json!({"type":"response.output_item.done","output_index":index,"item":{"type":"reasoning"}})
        )
        .unwrap();
    }
    let error = parse_stream(stream.as_bytes()).unwrap_err();
    assert!(error.contains("1024 completed items"), "{error}");
}
