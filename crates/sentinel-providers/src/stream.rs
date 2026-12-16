use sentinel_domain::*;
use serde_json::Value;

pub struct StreamParser {
    kind: ProviderKind,
    buffer: Vec<u8>,
    data: Vec<String>,
    completion: Completion,
    terminal: bool,
    saw_input_usage: bool,
    saw_output_usage: bool,
    openai_tools: std::collections::BTreeMap<u64, String>,
}
impl StreamParser {
    pub fn new(kind: ProviderKind) -> Self {
        Self {
            kind,
            buffer: Vec::new(),
            data: vec![],
            completion: Completion::default(),
            terminal: false,
            saw_input_usage: false,
            saw_output_usage: false,
            openai_tools: Default::default(),
        }
    }
    pub fn feed(&mut self, bytes: &[u8], elapsed: f64) -> Result<()> {
        self.buffer.extend_from_slice(bytes);
        if self.kind == ProviderKind::Bedrock {
            return self.bedrock(elapsed);
        }
        while let Some(end) = self.buffer.iter().position(|b| *b == b'\n') {
            let raw: Vec<_> = self.buffer.drain(..=end).collect();
            let line = std::str::from_utf8(&raw)
                .map_err(|_| Error::Provider("Invalid UTF-8 stream".into()))?
                .trim_end_matches(['\r', '\n']);
            if self.kind == ProviderKind::Ollama {
                if !line.is_empty() {
                    self.event(line, elapsed)?;
                }
            } else if line.is_empty() {
                self.dispatch(elapsed)?;
            } else if let Some(data) = line.strip_prefix("data:") {
                self.data.push(data.trim_start_matches(' ').into());
            }
        }
        Ok(())
    }
    fn dispatch(&mut self, elapsed: f64) -> Result<()> {
        if self.data.is_empty() {
            return Ok(());
        }
        let data = std::mem::take(&mut self.data).join("\n");
        self.event(&data, elapsed)
    }
    fn event(&mut self, data: &str, elapsed: f64) -> Result<()> {
        if data == "[DONE]" {
            self.terminal = true;
            return Ok(());
        }
        let v: Value = serde_json::from_str(data)
            .map_err(|_| Error::Provider("Malformed streaming JSON".into()))?;
        if v.get("error").is_some()
            || v["type"] == "error"
            || v.get("internalServerException").is_some()
            || v.get("modelStreamErrorException").is_some()
        {
            return Err(Error::Provider(
                "Provider signalled a streaming error".into(),
            ));
        }
        let text = match self.kind {
            ProviderKind::Openai => v["choices"][0]["delta"]["content"].as_str(),
            ProviderKind::Anthropic => v["delta"]["text"].as_str(),
            ProviderKind::Ollama => v["message"]["content"].as_str(),
            ProviderKind::Bedrock => v["contentBlockDelta"]["delta"]["text"].as_str(),
        };
        if let Some(text) = text {
            if !text.is_empty() {
                self.completion.ttft_ms.get_or_insert(elapsed);
                self.completion.text.push_str(text);
            }
        }
        let token_value = match self.kind {
            ProviderKind::Anthropic if v["type"] == "message_start" => &v["message"]["usage"],
            ProviderKind::Ollama => &v,
            ProviderKind::Bedrock => &v["metadata"]["usage"],
            _ => &v["usage"],
        };
        let (input, output) = match self.kind {
            ProviderKind::Openai => ("prompt_tokens", "completion_tokens"),
            ProviderKind::Anthropic => ("input_tokens", "output_tokens"),
            ProviderKind::Ollama => ("prompt_eval_count", "eval_count"),
            ProviderKind::Bedrock => ("inputTokens", "outputTokens"),
        };
        if let Some(n) = token_value[input].as_u64() {
            self.completion.usage.input = n;
            self.saw_input_usage = true;
        }
        if let Some(n) = token_value[output].as_u64() {
            self.completion.usage.output = n;
            self.saw_output_usage = true;
        }
        self.completion.usage.reported = self.saw_input_usage && self.saw_output_usage;
        if self.kind == ProviderKind::Openai {
            for tool in v["choices"][0]["delta"]["tool_calls"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if let Some(name) = tool["function"]["name"].as_str() {
                    self.openai_tools
                        .entry(tool["index"].as_u64().unwrap_or(0))
                        .or_default()
                        .push_str(name);
                }
            }
        }
        let names: Vec<_> = match self.kind {
            ProviderKind::Openai => Vec::new(),
            ProviderKind::Anthropic => v["content_block"]["name"].as_str().into_iter().collect(),
            ProviderKind::Ollama => v["message"]["tool_calls"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|t| t["function"]["name"].as_str())
                .collect(),
            ProviderKind::Bedrock => v["contentBlockStart"]["start"]["toolUse"]["name"]
                .as_str()
                .into_iter()
                .collect(),
        };
        for name in names {
            self.completion.tool_calls.push(name.into());
        }
        if v["type"] == "message_stop" || v["done"] == true || v.get("messageStop").is_some() {
            self.terminal = true;
        }
        Ok(())
    }
    fn bedrock(&mut self, elapsed: f64) -> Result<()> {
        while self.buffer.len() >= 12 {
            let len =
                u32::from_be_bytes(self.buffer[0..4].try_into().expect("length checked")) as usize;
            let headers =
                u32::from_be_bytes(self.buffer[4..8].try_into().expect("length checked")) as usize;
            if !(16..=16 * 1024 * 1024).contains(&len) || headers > len - 16 {
                return Err(Error::Provider("Invalid AWS event frame length".into()));
            }
            if self.buffer.len() < len {
                break;
            }
            let frame: Vec<_> = self.buffer.drain(..len).collect();
            let prelude = u32::from_be_bytes(frame[8..12].try_into().expect("length checked"));
            let checksum = u32::from_be_bytes(frame[len - 4..].try_into().expect("length checked"));
            if crc32fast::hash(&frame[..8]) != prelude
                || crc32fast::hash(&frame[..len - 4]) != checksum
            {
                return Err(Error::Provider("AWS event checksum mismatch".into()));
            }
            // Bedrock event payloads omit their envelope; :event-type identifies it.
            let header_bytes = &frame[12..12 + headers];
            let mut cursor = 0;
            let mut event_type = None;
            let mut exception = false;
            while cursor < header_bytes.len() {
                let n = header_bytes[cursor] as usize;
                cursor += 1;
                if cursor + n + 3 > header_bytes.len() {
                    return Err(Error::Provider("Invalid AWS event headers".into()));
                }
                let name = &header_bytes[cursor..cursor + n];
                cursor += n;
                if header_bytes[cursor] != 7 {
                    return Err(Error::Provider("Unsupported AWS event header type".into()));
                }
                cursor += 1;
                let size =
                    u16::from_be_bytes([header_bytes[cursor], header_bytes[cursor + 1]]) as usize;
                cursor += 2;
                if cursor + size > header_bytes.len() {
                    return Err(Error::Provider("Truncated AWS event header".into()));
                }
                let value = std::str::from_utf8(&header_bytes[cursor..cursor + size])
                    .map_err(|_| Error::Provider("Invalid AWS event header".into()))?;
                cursor += size;
                if name == b":event-type" {
                    event_type = Some(value.to_owned());
                }
                if name == b":message-type" && matches!(value, "exception" | "error") {
                    exception = true;
                }
            }
            if exception {
                return Err(Error::Provider("AWS streaming exception".into()));
            }
            let payload: Value = serde_json::from_slice(&frame[12 + headers..len - 4])
                .map_err(|_| Error::Provider("Invalid AWS event JSON".into()))?;
            let mut envelope = serde_json::Map::new();
            envelope.insert(
                event_type.ok_or_else(|| Error::Provider("Missing AWS event type".into()))?,
                payload,
            );
            self.event(&Value::Object(envelope).to_string(), elapsed)?;
        }
        Ok(())
    }
    pub fn finish(mut self, elapsed: f64) -> Result<Completion> {
        if self.kind != ProviderKind::Bedrock && !self.buffer.is_empty() {
            let bytes = std::mem::take(&mut self.buffer);
            self.feed(&[bytes, b"\n".to_vec()].concat(), elapsed)?;
        }
        self.dispatch(elapsed)?;
        if !self.terminal || !self.buffer.is_empty() {
            return Err(Error::Provider(
                "Stream ended before its terminal event".into(),
            ));
        }
        self.completion
            .tool_calls
            .extend(self.openai_tools.into_values());
        if self.completion.text.is_empty() && self.completion.tool_calls.is_empty() {
            return Err(Error::Provider("Stream returned no content".into()));
        }
        Ok(self.completion)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragmented_utf8_sse() {
        let mut p = StreamParser::new(ProviderKind::Openai);
        let bytes =
            "data: {\"choices\":[{\"delta\":{\"content\":\"café\"}}]}\r\n\r\ndata: [DONE]\n\n"
                .as_bytes();
        for byte in bytes {
            p.feed(&[*byte], 12.0).expect("valid stream");
        }
        let c = p.finish(20.0).expect("complete");
        assert_eq!(c.text, "café");
        assert_eq!(c.ttft_ms, Some(12.0));
    }
    #[test]
    fn rejects_truncated_stream() {
        let mut p = StreamParser::new(ProviderKind::Openai);
        p.feed(
            b"data: {\"choices\":[{\"delta\":{\"content\":\"a\"}}]}\n\n",
            1.0,
        )
        .expect("chunk");
        assert!(p.finish(2.0).is_err());
    }
}
