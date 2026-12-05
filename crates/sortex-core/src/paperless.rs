//! Minimal REST client for Paperless-ngx.
//!
//! Endpoints used:
//! * `GET  /api/tags/`                       – list tags (paginated)
//! * `POST /api/tags/`                       – create tag (matching disabled)
//! * `POST /api/documents/post_document/`    – upload, returns a task id
//! * `GET  /api/tasks/?task_id=…`            – task status
//! * `GET  /api/documents/?tags__id__all=…`  – documents of an upload tag
//! * `POST /api/documents/bulk_edit/`        – delete documents
//! * `DELETE /api/tags/{id}/`                – delete the upload tag

use anyhow::{Context, Result, anyhow, bail};
use chrono::NaiveDate;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Tag {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TaskState {
    /// Still waiting or being consumed.
    Pending,
    Success { document_id: Option<i64> },
    Duplicate { message: String },
    Failed { message: String },
}

pub struct Client {
    base: String,
    token: String,
    agent: ureq::Agent,
}

/// Prefix of the tag every upload gets in addition to the keywords.
pub const UPLOAD_TAG_PREFIX: &str = "sortex-upload-";

impl Client {
    pub fn new(base_url: &str, token: &str) -> Result<Self> {
        let base = base_url.trim().trim_end_matches('/').to_string();
        if !(base.starts_with("http://") || base.starts_with("https://")) {
            bail!("Die Adresse muss mit http:// oder https:// beginnen");
        }
        if token.trim().is_empty() {
            bail!("Kein API-Token hinterlegt");
        }
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(120)))
            .http_status_as_error(false)
            // Paperless runs in the home network: never through a proxy.
            .proxy(None)
            .build();
        Ok(Client { base, token: token.trim().to_string(), agent: ureq::Agent::new_with_config(config) })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    fn auth(&self) -> String {
        format!("Token {}", self.token)
    }

    fn get_json(&self, path: &str) -> Result<Value> {
        let mut resp = self
            .agent
            .get(&self.url(path))
            .header("Authorization", &self.auth())
            .header("Accept", "application/json")
            .call()
            .map_err(|e| anyhow!("Keine Verbindung zu Paperless: {e}"))?;
        let status = resp.status().as_u16();
        let body = resp.body_mut().read_to_string().unwrap_or_default();
        check_status(status, &body)?;
        serde_json::from_str(&body).context("Unerwartete Antwort von Paperless")
    }

    fn post_json(&self, path: &str, payload: &Value) -> Result<Value> {
        let mut resp = self
            .agent
            .post(&self.url(path))
            .header("Authorization", &self.auth())
            .header("Accept", "application/json")
            .send_json(payload)
            .map_err(|e| anyhow!("Keine Verbindung zu Paperless: {e}"))?;
        let status = resp.status().as_u16();
        let body = resp.body_mut().read_to_string().unwrap_or_default();
        check_status(status, &body)?;
        Ok(serde_json::from_str(&body).unwrap_or(Value::Null))
    }

    /// Check address and token.
    pub fn check(&self) -> Result<()> {
        self.get_json("/api/tags/?page_size=1").map(|_| ())
    }

    pub fn tags(&self) -> Result<Vec<Tag>> {
        let mut out = Vec::new();
        let mut page = 1;
        loop {
            let v = self.get_json(&format!("/api/tags/?page_size=100&page={page}"))?;
            let results = v["results"].as_array().cloned().unwrap_or_default();
            for r in results {
                if let Ok(t) = serde_json::from_value::<Tag>(r) {
                    out.push(t);
                }
            }
            if v["next"].is_null() || page > 1000 {
                break;
            }
            page += 1;
        }
        Ok(out)
    }

    /// Create a tag. Automatic matching is switched off, otherwise Paperless
    /// would start assigning the keyword to other documents by itself.
    pub fn create_tag(&self, name: &str) -> Result<Tag> {
        let v = self.post_json("/api/tags/", &json!({ "name": name, "matching_algorithm": 0 }))?;
        serde_json::from_value(v).context("Unerwartete Antwort beim Anlegen eines Tags")
    }

    /// Upload one PDF. Returns the Paperless task id.
    pub fn upload(&self, file: &Path, title: &str, created: NaiveDate, tag_ids: &[i64]) -> Result<String> {
        let data = std::fs::read(file).with_context(|| format!("{} lässt sich nicht lesen", file.display()))?;
        let boundary = format!("----sortex{:016x}", rand::random::<u64>());
        let mut body: Vec<u8> = Vec::with_capacity(data.len() + 1024);
        let mut field = |name: &str, value: &str| {
            body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            body.extend_from_slice(format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes());
            body.extend_from_slice(value.as_bytes());
            body.extend_from_slice(b"\r\n");
        };
        field("title", title);
        field("created", &created.format("%Y-%m-%d").to_string());
        for id in tag_ids {
            field("tags", &id.to_string());
        }
        let fname = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "document.pdf".into());
        let fname = fname.replace('"', "");
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"document\"; filename=\"{fname}\"\r\nContent-Type: application/pdf\r\n\r\n")
                .as_bytes(),
        );
        body.extend_from_slice(&data);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

        let mut resp = self
            .agent
            .post(&self.url("/api/documents/post_document/"))
            .header("Authorization", &self.auth())
            .header("Accept", "application/json")
            .content_type(format!("multipart/form-data; boundary={boundary}"))
            .send(&body[..])
            .map_err(|e| anyhow!("Upload fehlgeschlagen: {e}"))?;
        let status = resp.status().as_u16();
        let text = resp.body_mut().read_to_string().unwrap_or_default();
        check_status(status, &text)?;
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::String(text.trim().trim_matches('"').into()));
        match v {
            Value::String(s) if !s.is_empty() => Ok(s),
            Value::Object(o) => o
                .get("task_id")
                .and_then(|t| t.as_str())
                .map(String::from)
                .ok_or_else(|| anyhow!("Paperless hat keine Task-ID geliefert")),
            _ => bail!("Paperless hat keine Task-ID geliefert"),
        }
    }

    pub fn task_state(&self, task_id: &str) -> Result<TaskState> {
        let v = self.get_json(&format!("/api/tasks/?task_id={task_id}"))?;
        let task = match &v {
            Value::Array(a) => a.first().cloned(),
            Value::Object(o) => o.get("results").and_then(|r| r.as_array()).and_then(|a| a.first().cloned()),
            _ => None,
        };
        let Some(task) = task else { return Ok(TaskState::Pending) };
        Ok(parse_task(&task))
    }

    pub fn documents_with_tag(&self, tag_id: i64) -> Result<Vec<i64>> {
        let mut out = Vec::new();
        let mut page = 1;
        loop {
            let v = self.get_json(&format!("/api/documents/?tags__id__all={tag_id}&page_size=100&page={page}&fields=id"))?;
            for r in v["results"].as_array().cloned().unwrap_or_default() {
                if let Some(id) = r["id"].as_i64() {
                    out.push(id);
                }
            }
            if v["next"].is_null() || page > 1000 {
                break;
            }
            page += 1;
        }
        Ok(out)
    }

    pub fn delete_documents(&self, ids: &[i64]) -> Result<()> {
        if ids.is_empty() {
            return Ok(());
        }
        self.post_json("/api/documents/bulk_edit/", &json!({ "documents": ids, "method": "delete", "parameters": {} }))
            .map(|_| ())
    }

    pub fn delete_tag(&self, tag_id: i64) -> Result<()> {
        let mut resp = self
            .agent
            .delete(&self.url(&format!("/api/tags/{tag_id}/")))
            .header("Authorization", &self.auth())
            .call()
            .map_err(|e| anyhow!("Keine Verbindung zu Paperless: {e}"))?;
        let status = resp.status().as_u16();
        let body = resp.body_mut().read_to_string().unwrap_or_default();
        check_status(status, &body)
    }

    /// All upload tags (`sortex-upload-…`), newest first by id.
    pub fn upload_tags(&self) -> Result<Vec<Tag>> {
        let mut tags: Vec<Tag> = self.tags()?.into_iter().filter(|t| t.name.starts_with(UPLOAD_TAG_PREFIX)).collect();
        tags.sort_by(|a, b| b.id.cmp(&a.id));
        Ok(tags)
    }
}

fn check_status(status: u16, body: &str) -> Result<()> {
    match status {
        200..=299 => Ok(()),
        401 | 403 => bail!("Paperless lehnt den API-Token ab ({status})"),
        404 => bail!("Paperless-Endpunkt nicht gefunden (404) – stimmt die Adresse?"),
        _ => {
            let short: String = body.chars().take(300).collect();
            bail!("Paperless meldet Fehler {status}: {short}")
        }
    }
}

pub fn parse_task(task: &Value) -> TaskState {
    let status = task["status"].as_str().unwrap_or("").to_uppercase();
    let result = task["result"].as_str().unwrap_or("").to_string();
    match status.as_str() {
        "SUCCESS" => TaskState::Success {
            document_id: task["related_document"]
                .as_i64()
                .or_else(|| task["related_document"].as_str().and_then(|s| s.parse().ok())),
        },
        "FAILURE" | "REVOKED" => {
            if result.to_lowercase().contains("duplicate") {
                TaskState::Duplicate { message: result }
            } else {
                TaskState::Failed { message: result }
            }
        }
        _ => TaskState::Pending,
    }
}

#[cfg(test)]
pub(crate) mod mock {
    //! A tiny in-process Paperless imitation for tests.
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    pub struct State {
        pub tags: Vec<(i64, String)>,
        pub docs: Vec<(i64, String, Vec<i64>)>,
        pub uploads: Vec<String>,
    }

    pub fn start() -> (String, Arc<Mutex<State>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}", listener.local_addr().unwrap());
        let state = Arc::new(Mutex::new(State::default()));
        let st = state.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                if reader.read_line(&mut line).is_err() {
                    continue;
                }
                let mut parts = line.split_whitespace();
                let method = parts.next().unwrap_or("").to_string();
                let path = parts.next().unwrap_or("").to_string();
                let mut len = 0usize;
                let mut auth = String::new();
                loop {
                    let mut h = String::new();
                    reader.read_line(&mut h).unwrap();
                    let h = h.trim_end();
                    if h.is_empty() {
                        break;
                    }
                    let lower = h.to_lowercase();
                    if let Some(v) = lower.strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap_or(0);
                    }
                    if lower.starts_with("authorization:") {
                        auth = h[14..].trim().to_string();
                    }
                }
                let mut body = vec![0u8; len];
                reader.read_exact(&mut body).unwrap();
                let (code, resp) = handle(&st, &method, &path, &auth, &body);
                let out = format!(
                    "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp}",
                    resp.len()
                );
                let _ = stream.write_all(out.as_bytes());
            }
        });
        (addr, state)
    }

    fn handle(st: &Arc<Mutex<State>>, method: &str, path: &str, auth: &str, body: &[u8]) -> (u16, String) {
        if auth != "Token secret" {
            return (401, "{\"detail\":\"Invalid token\"}".into());
        }
        let mut s = st.lock().unwrap();
        let body_s = String::from_utf8_lossy(body).to_string();
        if method == "GET" && path.starts_with("/api/tags/") {
            let res: Vec<_> = s.tags.iter().map(|(id, n)| serde_json::json!({"id": id, "name": n})).collect();
            return (200, serde_json::json!({"count": res.len(), "next": null, "results": res}).to_string());
        }
        if method == "POST" && path == "/api/tags/" {
            let v: serde_json::Value = serde_json::from_str(&body_s).unwrap();
            assert_eq!(v["matching_algorithm"], 0);
            let id = s.tags.len() as i64 + 1;
            s.tags.push((id, v["name"].as_str().unwrap().to_string()));
            return (201, serde_json::json!({"id": id, "name": v["name"]}).to_string());
        }
        if method == "POST" && path == "/api/documents/post_document/" {
            let title = body_s.split("name=\"title\"\r\n\r\n").nth(1).unwrap().split("\r\n").next().unwrap().to_string();
            let tags: Vec<i64> = body_s
                .split("name=\"tags\"\r\n\r\n")
                .skip(1)
                .map(|p| p.split("\r\n").next().unwrap().parse().unwrap())
                .collect();
            let dup = s.docs.iter().any(|(_, t, _)| *t == title);
            let id = s.docs.len() as i64 + 100;
            let task = format!("task-{}", s.uploads.len());
            s.uploads.push(if dup { format!("dup:{title}") } else { format!("ok:{id}") });
            if !dup {
                s.docs.push((id, title, tags));
            }
            return (200, format!("\"{task}\""));
        }
        if method == "GET" && path.starts_with("/api/tasks/") {
            let n: usize = path.rsplit('-').next().unwrap().parse().unwrap();
            let u = s.uploads[n].clone();
            let task = if let Some(id) = u.strip_prefix("ok:") {
                serde_json::json!({"status": "SUCCESS", "result": "Success", "related_document": id})
            } else {
                serde_json::json!({"status": "FAILURE", "result": "Not consuming x: It is a duplicate of y (#1)"})
            };
            return (200, serde_json::json!([task]).to_string());
        }
        if method == "GET" && path.starts_with("/api/documents/") {
            let tag: i64 = path.split("tags__id__all=").nth(1).unwrap().split('&').next().unwrap().parse().unwrap();
            let res: Vec<_> =
                s.docs.iter().filter(|(_, _, t)| t.contains(&tag)).map(|(id, _, _)| serde_json::json!({"id": id})).collect();
            return (200, serde_json::json!({"count": res.len(), "next": null, "results": res}).to_string());
        }
        if method == "POST" && path == "/api/documents/bulk_edit/" {
            let v: serde_json::Value = serde_json::from_str(&body_s).unwrap();
            let ids: Vec<i64> = v["documents"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
            s.docs.retain(|(id, _, _)| !ids.contains(id));
            return (200, "{\"result\":\"OK\"}".into());
        }
        if method == "DELETE" && path.starts_with("/api/tags/") {
            let id: i64 = path.trim_end_matches('/').rsplit('/').next().unwrap().parse().unwrap();
            s.tags.retain(|(t, _)| *t != id);
            return (204, String::new());
        }
        (404, "{}".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_cycle_against_mock() {
        let (url, state) = mock::start();
        assert!(Client::new(&url, "wrong").unwrap().check().is_err());
        let c = Client::new(&url, "secret").unwrap();
        c.check().unwrap();
        let t1 = c.create_tag("Rechnung").unwrap();
        let up = c.create_tag("sortex-upload-x").unwrap();
        assert_eq!(c.tags().unwrap().len(), 2);
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("2026-01-02_Rechnung.pdf");
        std::fs::write(&f, b"%PDF-1.4 test").unwrap();
        let d = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let task = c.upload(&f, "2026-01-02_Rechnung", d, &[t1.id, up.id]).unwrap();
        assert!(matches!(c.task_state(&task).unwrap(), TaskState::Success { document_id: Some(100) }));
        let task2 = c.upload(&f, "2026-01-02_Rechnung", d, &[t1.id, up.id]).unwrap();
        assert!(matches!(c.task_state(&task2).unwrap(), TaskState::Duplicate { .. }));
        assert_eq!(c.upload_tags().unwrap()[0].name, "sortex-upload-x");
        let docs = c.documents_with_tag(up.id).unwrap();
        assert_eq!(docs, vec![100]);
        c.delete_documents(&docs).unwrap();
        c.delete_tag(up.id).unwrap();
        assert!(state.lock().unwrap().docs.is_empty());
        assert_eq!(c.tags().unwrap().len(), 1);
    }

    #[test]
    fn rejects_bad_config() {
        assert!(Client::new("paperless:8000", "x").is_err());
        assert!(Client::new("http://p", " ").is_err());
    }
}
