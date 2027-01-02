//! Public AmericasM servers: the list, whether AmericasM is installed, and joining a server.
//!
//! AmericasM (https://americasm.tech) is a separate multiplayer program. LarpX only hands it an
//! `americasm://connect/<server id>` link; nothing of it is bundled or downloaded. Everything in
//! the list is written by server owners, so it is trimmed here and shown as plain text only.

use crate::{net, util};
use serde_json::{json, Value};
use std::cmp::Reverse;
use std::collections::HashSet;
use std::io::Read;
use std::path::Path;

const LIST_URL: &str = "https://americasm.tech/v1/directory";
const MAX_BODY: u64 = 4 * 1024 * 1024;
const MAX_SERVERS: usize = 300;

/// A server id is `cta:` and 32 lowercase hex digits. Nothing else may get into the join link.
fn valid_id(id: &str) -> bool {
    id.strip_prefix("cta:").is_some_and(|h| {
        h.len() == 32 && h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// One line without control or text-direction characters, at most `max` characters long.
fn clean(v: &Value, max: usize) -> String {
    let plain: String = v
        .as_str()
        .unwrap_or("")
        .chars()
        .map(|c| match c {
            '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => ' ',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect();
    let line = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= max {
        return line;
    }
    let cut: String = line.chars().take(max - 1).collect();
    format!("{}…", cut.trim_end())
}

fn count(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0).min(100_000)
}

/// Servers from the directory answer: the fullest first, then open ones, then by name.
fn parse_servers(text: &str) -> Option<Vec<Value>> {
    let list: Vec<Value> = serde_json::from_str(text).ok()?;
    let mut seen = HashSet::new();
    let mut rows: Vec<(Reverse<u64>, bool, String, Value)> = Vec::new();
    for s in &list {
        let id = s["server_id"].as_str().unwrap_or("");
        let name = clean(&s["name"], 80);
        if !valid_id(id) || name.is_empty() || !seen.insert(id.to_string()) {
            continue;
        }
        let players = count(&s["players"]);
        let whitelist = s["whitelisted"].as_bool().unwrap_or(false);
        let tags: Vec<String> = s["tags"]
            .as_array()
            .map(|a| a.iter().map(|t| clean(t, 24)).filter(|t| !t.is_empty()).take(6).collect())
            .unwrap_or_default();
        let row = json!({
            "id": id, "name": name, "about": clean(&s["description"], 300), "tags": tags,
            "players": players, "max": count(&s["max_players"]), "whitelist": whitelist,
        });
        rows.push((Reverse(players), whitelist, name.to_lowercase(), row));
    }
    rows.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
    Some(rows.into_iter().map(|r| r.3).take(MAX_SERVERS).collect())
}

fn join_link(id: &str) -> Option<String> {
    valid_id(id).then(|| format!("americasm://connect/{id}"))
}

/// The program from a registered link command: `"C:\...\AmericasM.exe" --connect-uri "%1"`.
fn command_exe(cmd: &str) -> Option<&str> {
    cmd.trim_start().strip_prefix('"')?.split('"').next().filter(|p| !p.is_empty())
}

/// The command Windows runs for `americasm://` links, if AmericasM has registered one.
fn link_command() -> Option<String> {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CLASSES_ROOT, RRF_RT_REG_SZ};
    let mut buf = [0u16; 2048];
    let mut size = std::mem::size_of_val(&buf) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CLASSES_ROOT,
            w!("americasm\\shell\\open\\command"),
            None,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    let len = (size as usize / 2).min(buf.len());
    r.is_ok().then(|| String::from_utf16_lossy(&buf[..len]).trim_end_matches('\0').to_string())
}

fn installed() -> bool {
    link_command().as_deref().and_then(command_exe).is_some_and(|p| Path::new(p).is_file())
}

fn fetch() -> Result<Vec<Value>, String> {
    let r = net::client(15, Some("LarpXNext")).get(LIST_URL).send().map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(format!("HTTP {}", r.status().as_u16()));
    }
    let mut body = Vec::new();
    r.take(MAX_BODY).read_to_end(&mut body).map_err(|e| e.to_string())?;
    parse_servers(&String::from_utf8_lossy(&body)).ok_or_else(|| "bad answer".to_string())
}

#[tauri::command]
pub async fn servers_list() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(|| match fetch() {
        Ok(list) => json!({ "ok": true, "servers": list, "installed": installed() }),
        Err(e) => json!({ "ok": false, "error": e, "installed": installed() }),
    })
    .await
    .map_err(|e| e.to_string())
}

/// Opens the installed AmericasM on this server. It starts the game with its own settings.
#[tauri::command]
pub fn servers_join(id: String) -> Value {
    let Some(link) = join_link(&id) else {
        return json!({ "ok": false });
    };
    if !installed() {
        return json!({ "ok": false, "installed": false });
    }
    let started = util::run("rundll32.exe", &["url.dll,FileProtocolHandler", &link]).is_ok();
    json!({ "ok": started, "installed": true })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(c: char) -> String {
        format!("cta:{}", c.to_string().repeat(32))
    }

    #[test]
    fn only_real_ids_become_links() {
        assert_eq!(join_link(&id('a')), Some(format!("americasm://connect/{}", id('a'))));
        for bad in ["", "cta:", "cta:abc", "x:\" --evil", &id('A'), &id('g'), &format!("{}\n", id('a')), &format!("{}a", id('a'))] {
            assert_eq!(join_link(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn server_texts_are_cleaned() {
        assert_eq!(clean(&json!("a\u{202e}b\n\t c\u{7}"), 80), "a b c");
        assert_eq!(clean(&json!("привет мир"), 7), "привет…");
        assert_eq!(clean(&json!(5), 80), "");
    }

    #[test]
    fn list_is_parsed_sorted_and_deduplicated() {
        let text = json!([
            { "server_id": id('a'), "name": "Empty", "players": 0, "max_players": 64 },
            { "server_id": id('b'), "name": "Busy", "players": 9, "max_players": 64, "tags": ["rp", 5, ""], "whitelisted": true },
            { "server_id": id('b'), "name": "Twice" },
            { "server_id": id('c'), "name": "  " },
            { "server_id": "cta:nope", "name": "Bad id" },
            { "server_id": id('d'), "name": "Odd", "players": -4, "max_players": "x", "tags": "rp" },
            null, 7
        ])
        .to_string();
        let list = parse_servers(&text).unwrap();
        let names: Vec<_> = list.iter().map(|s| s["name"].as_str().unwrap()).collect();
        assert_eq!(names, ["Busy", "Empty", "Odd"]);
        assert_eq!(list[0]["tags"], json!(["rp"]));
        assert_eq!(list[0]["whitelist"], json!(true));
        assert_eq!((&list[2]["players"], &list[2]["max"]), (&json!(0), &json!(0)));
    }

    #[test]
    fn other_answers_are_refused() {
        assert!(parse_servers("<html>").is_none());
        assert!(parse_servers("{\"error\":1}").is_none());
        assert_eq!(parse_servers("[]"), Some(vec![]));
    }

    #[test]
    fn program_is_read_from_the_link_command() {
        assert_eq!(command_exe(r#""C:\Мои игры\AmericasM.exe" --connect-uri "%1""#), Some(r"C:\Мои игры\AmericasM.exe"));
        assert_eq!(command_exe("AmericasM.exe %1"), None);
        assert_eq!(command_exe("\"\""), None);
    }
}
