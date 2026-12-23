use base64::Engine as _;
use reqwest::Method;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

use crate::models::{
    app_version, CustomCloudConfig, CustomCloudProvider, GoogleDriveConfig, NetworkConfig,
    SavedPaper,
};
use crate::network::{build_http_client, DnsTarget};
use crate::storage::{read_cached_pdf, safe_pdf_filename, StoragePaths};

const LIBRARY_FILE_NAME: &str = "arxivlab-library.json";

fn normalize_webdav_base(endpoint_url: &str, remote_path: &str) -> String {
    let base = endpoint_url.trim().trim_end_matches('/');
    let clean_path = format!("/{}", remote_path.trim().trim_matches('/'));
    if clean_path == "/" {
        base.to_string()
    } else {
        format!("{base}{clean_path}")
    }
}

fn apply_cloud_auth(
    req: reqwest::RequestBuilder,
    cfg: &CustomCloudConfig,
) -> reqwest::RequestBuilder {
    match cfg.provider {
        CustomCloudProvider::Webdav => {
            if !cfg.username.is_empty() || !cfg.password_or_token.is_empty() {
                let creds = format!("{}:{}", cfg.username, cfg.password_or_token);
                let b64 = base64::engine::general_purpose::STANDARD.encode(creds.as_bytes());
                req.header("Authorization", format!("Basic {b64}"))
            } else {
                req
            }
        }
        CustomCloudProvider::CustomHttp => {
            let tok = cfg.password_or_token.trim();
            if tok.is_empty() {
                req
            } else if tok.to_lowercase().starts_with("bearer ") {
                req.header("Authorization", tok)
            } else {
                req.header("Authorization", format!("Bearer {tok}"))
            }
        }
    }
}

async fn ensure_webdav_folder(
    client: &reqwest::Client,
    cfg: &CustomCloudConfig,
) -> Result<(), String> {
    let base = cfg.endpoint_url.trim().trim_end_matches('/');
    let segments: Vec<&str> = cfg
        .remote_path
        .split('/')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let mut current = base.to_string();
    let mkcol = Method::from_bytes(b"MKCOL").unwrap();
    for seg in segments {
        current = format!("{current}/{seg}");
        let req = apply_cloud_auth(client.request(mkcol.clone(), &current), cfg);
        if let Ok(res) = req.send().await {
            let code = res.status().as_u16();
            if code == 401 || code == 403 {
                return Err(format!("WebDAV authentication failed (HTTP {code})."));
            }
        }
    }
    Ok(())
}

pub async fn test_custom_cloud_connection(
    cfg: &CustomCloudConfig,
    network: &NetworkConfig,
) -> (bool, String) {
    if cfg.endpoint_url.trim().is_empty() {
        return (
            false,
            "Enter a WebDAV or custom HTTP endpoint URL first.".to_string(),
        );
    }
    let client = match build_http_client(network, DnsTarget::DefaultSystem, 15) {
        Ok(c) => c,
        Err(e) => return (false, e),
    };

    match cfg.provider {
        CustomCloudProvider::Webdav => {
            let target = normalize_webdav_base(&cfg.endpoint_url, &cfg.remote_path);
            let propfind = Method::from_bytes(b"PROPFIND").unwrap();
            let req = apply_cloud_auth(client.request(propfind, &target).header("Depth", "0"), cfg);
            match req.send().await {
                Ok(res) => {
                    let code = res.status().as_u16();
                    if code == 404 {
                        match ensure_webdav_folder(&client, cfg).await {
                            Ok(_) => (
                                true,
                                format!("Connected and initialized WebDAV folder {}.", cfg.remote_path),
                            ),
                            Err(e) => (false, e),
                        }
                    } else if code == 401 || code == 403 {
                        (false, format!("WebDAV authentication failed (HTTP {code})."))
                    } else if (200..400).contains(&code) {
                        (true, format!("WebDAV endpoint reachable (HTTP {code})."))
                    } else {
                        (false, format!("WebDAV endpoint returned HTTP {code}."))
                    }
                }
                Err(e) => (false, format!("WebDAV connection failed: {e}")),
            }
        }
        CustomCloudProvider::CustomHttp => {
            let req = apply_cloud_auth(
                client
                    .get(cfg.endpoint_url.trim())
                    .header("Accept", "application/json"),
                cfg,
            );
            match req.send().await {
                Ok(res) => {
                    let code = res.status().as_u16();
                    if code == 401 || code == 403 {
                        (false, format!("Authentication rejected (HTTP {code})."))
                    } else if code == 404 || (200..400).contains(&code) {
                        (
                            true,
                            format!("Custom HTTP endpoint reachable (HTTP {code})."),
                        )
                    } else {
                        (false, format!("Endpoint returned HTTP {code}."))
                    }
                }
                Err(e) => (false, format!("Connection failed: {e}")),
            }
        }
    }
}

pub async fn push_library_to_custom_cloud(
    cfg: &CustomCloudConfig,
    papers: &[SavedPaper],
    paths: &StoragePaths,
    network: &NetworkConfig,
) -> Result<(String, String), String> {
    if cfg.endpoint_url.trim().is_empty() {
        return Err("Cloud endpoint URL is required.".to_string());
    }
    let client = build_http_client(network, DnsTarget::DefaultSystem, 30)?;
    let synced_at = chrono::Utc::now().to_rfc3339();
    let manifest = serde_json::to_string_pretty(&serde_json::json!({
        "app": "arXivLab",
        "version": app_version(),
        "syncedAt": synced_at,
        "paperCount": papers.len(),
        "papers": papers,
    }))
    .map_err(|e| e.to_string())?;

    let mut uploaded_pdfs = 0usize;
    match cfg.provider {
        CustomCloudProvider::Webdav => {
            ensure_webdav_folder(&client, cfg).await?;
            let folder_url = normalize_webdav_base(&cfg.endpoint_url, &cfg.remote_path);
            let manifest_url = format!("{folder_url}/{LIBRARY_FILE_NAME}");
            let put_req = apply_cloud_auth(
                client
                    .put(&manifest_url)
                    .header("Content-Type", "application/json; charset=utf-8")
                    .body(manifest),
                cfg,
            );
            let res = put_req.send().await.map_err(|e| e.to_string())?;
            if !res.status().is_success() {
                return Err(format!("WebDAV upload failed: HTTP {}", res.status()));
            }

            if cfg.include_cached_pdfs {
                let pdf_dir_url = format!("{folder_url}/pdfs");
                let mkcol = Method::from_bytes(b"MKCOL").unwrap();
                let mk = apply_cloud_auth(client.request(mkcol, &pdf_dir_url), cfg);
                let _ = mk.send().await;

                for sp in papers {
                    if let Some(bytes) = read_cached_pdf(paths, &sp.paper.id) {
                        let fname = safe_pdf_filename(&sp.paper.id);
                        let up_url = format!("{pdf_dir_url}/{fname}");
                        let up = apply_cloud_auth(
                            client
                                .put(&up_url)
                                .header("Content-Type", "application/pdf")
                                .body(bytes),
                            cfg,
                        );
                        if let Ok(r) = up.send().await {
                            if r.status().is_success() {
                                uploaded_pdfs += 1;
                            }
                        }
                    }
                }
            }
            let msg = if uploaded_pdfs > 0 {
                format!(
                    "Synced {} papers and {uploaded_pdfs} cached PDFs to WebDAV.",
                    papers.len()
                )
            } else {
                format!("Synced {} papers to WebDAV.", papers.len())
            };
            Ok((synced_at, msg))
        }
        CustomCloudProvider::CustomHttp => {
            let put_req = apply_cloud_auth(
                client
                    .put(cfg.endpoint_url.trim())
                    .header("Content-Type", "application/json; charset=utf-8")
                    .body(manifest),
                cfg,
            );
            let res = put_req.send().await.map_err(|e| e.to_string())?;
            if !res.status().is_success() {
                return Err(format!("Custom HTTP upload failed: HTTP {}", res.status()));
            }
            Ok((
                synced_at,
                format!("Uploaded {} papers to custom HTTP endpoint.", papers.len()),
            ))
        }
    }
}

pub async fn pull_library_from_custom_cloud(
    cfg: &CustomCloudConfig,
    network: &NetworkConfig,
) -> Result<Vec<SavedPaper>, String> {
    if cfg.endpoint_url.trim().is_empty() {
        return Err("Cloud endpoint URL is required.".to_string());
    }
    let client = build_http_client(network, DnsTarget::DefaultSystem, 30)?;
    let target_url = match cfg.provider {
        CustomCloudProvider::Webdav => {
            format!(
                "{}/{LIBRARY_FILE_NAME}",
                normalize_webdav_base(&cfg.endpoint_url, &cfg.remote_path)
            )
        }
        CustomCloudProvider::CustomHttp => cfg.endpoint_url.trim().to_string(),
    };
    let req = apply_cloud_auth(
        client.get(&target_url).header("Accept", "application/json"),
        cfg,
    );
    let res = req.send().await.map_err(|e| e.to_string())?;
    if res.status().as_u16() == 404 {
        return Err("No arXivLab backup manifest found at remote location.".to_string());
    }
    if !res.status().is_success() {
        return Err(format!("Remote pull failed: HTTP {}", res.status()));
    }
    let val: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    if let Some(papers_val) = val.get("papers") {
        serde_json::from_value(papers_val.clone()).map_err(|e| e.to_string())
    } else {
        serde_json::from_value(val).map_err(|e| e.to_string())
    }
}

pub async fn google_drive_sign_in_loopback(
    cfg: &GoogleDriveConfig,
    network: &NetworkConfig,
) -> Result<(String, String, Option<String>), String> {
    let client_id = cfg.client_id.trim();
    if client_id.is_empty() {
        return Err("Enter your Google OAuth Desktop Client ID first.".to_string());
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind local OAuth callback listener: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let redirect_uri = format!("http://127.0.0.1:{port}/oauth/callback");
    let state = uuid::Uuid::new_v4().simple().to_string();

    let mut auth_url = Url::parse("https://accounts.google.com/o/oauth2/v2/auth").unwrap();
    auth_url
        .query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code")
        .append_pair(
            "scope",
            "https://www.googleapis.com/auth/drive.appdata https://www.googleapis.com/auth/userinfo.email",
        )
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .append_pair("state", &state);

    open::that(auth_url.as_str())
        .map_err(|e| format!("Could not open system browser for Google OAuth: {e}"))?;

    let (mut socket, _) = tokio::time::timeout(
        std::time::Duration::from_secs(180),
        listener.accept(),
    )
    .await
    .map_err(|_| "Google OAuth login timed out after 3 minutes.".to_string())?
    .map_err(|e| e.to_string())?;

    let mut buf = [0u8; 4096];
    let n = socket.read(&mut buf).await.unwrap_or(0);
    let req_str = String::from_utf8_lossy(&buf[..n]);
    let first_line = req_str.lines().next().unwrap_or("");
    let path_part = first_line.split_whitespace().nth(1).unwrap_or("/");
    let parsed_cb = Url::parse(&format!("http://127.0.0.1{path_part}"))
        .map_err(|_| "Malformed OAuth callback request.".to_string())?;

    let mut code_opt = None;
    let mut state_opt = None;
    let mut err_opt = None;
    for (k, v) in parsed_cb.query_pairs() {
        if k == "code" {
            code_opt = Some(v.to_string());
        } else if k == "state" {
            state_opt = Some(v.to_string());
        } else if k == "error" {
            err_opt = Some(v.to_string());
        }
    }

    let html_body = if err_opt.is_some() || code_opt.is_none() {
        "<html><body style='font-family:sans-serif;padding:40px'><h2>Google Sign-In Cancelled</h2><p>You can close this tab and return to arXivLab.</p></body></html>"
    } else {
        "<html><body style='font-family:sans-serif;padding:40px'><h2>Connected to arXivLab</h2><p>Google Drive authorization succeeded. You may close this browser tab.</p></body></html>"
    };
    let resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html_body.len(),
        html_body
    );
    let _ = socket.write_all(resp.as_bytes()).await;

    if let Some(err) = err_opt {
        return Err(format!("Google OAuth error: {err}"));
    }
    if state_opt.as_deref() != Some(state.as_str()) {
        return Err("Google OAuth state mismatch.".to_string());
    }
    let code = code_opt.ok_or_else(|| "Missing OAuth authorization code.".to_string())?;

    let client = build_http_client(network, DnsTarget::DefaultSystem, 20)?;
    let encoded_form = {
        let mut serializer = url::form_urlencoded::Serializer::new(String::new());
        serializer
            .append_pair("code", &code)
            .append_pair("client_id", client_id)
            .append_pair("redirect_uri", &redirect_uri)
            .append_pair("grant_type", "authorization_code");
        if !cfg.client_secret.trim().is_empty() {
            serializer.append_pair("client_secret", cfg.client_secret.trim());
        }
        serializer.finish()
    };
    let token_res = client
        .post("https://oauth2.googleapis.com/token")
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(encoded_form)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    let token_json: serde_json::Value = token_res.json().await.map_err(|e| e.to_string())?;
    let access_token = token_json["access_token"]
        .as_str()
        .ok_or_else(|| format!("Token exchange failed: {token_json}"))?
        .to_string();
    let refresh_token = token_json["refresh_token"]
        .as_str()
        .unwrap_or("")
        .to_string();

    let mut email = None;
    if let Ok(uinfo) = client
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(&access_token)
        .send()
        .await
    {
        if let Ok(uj) = uinfo.json::<serde_json::Value>().await {
            email = uj["email"].as_str().map(|s| s.to_string());
        }
    }

    Ok((access_token, refresh_token, email))
}

async fn find_drive_manifest_id(
    client: &reqwest::Client,
    access_token: &str,
) -> Result<Option<String>, String> {
    let mut url = Url::parse("https://www.googleapis.com/drive/v3/files").unwrap();
    url.query_pairs_mut()
        .append_pair("spaces", "appDataFolder")
        .append_pair("q", "name='arxivlab-library.json' and trashed=false")
        .append_pair("fields", "files(id,name,modifiedTime)");
    let res = client
        .get(url)
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Google Drive API error: HTTP {}", res.status()));
    }
    let json: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    Ok(json["files"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|f| f["id"].as_str())
        .map(|s| s.to_string()))
}

pub async fn push_library_to_google_drive(
    access_token: &str,
    papers: &[SavedPaper],
    network: &NetworkConfig,
) -> Result<(String, String), String> {
    if access_token.trim().is_empty() {
        return Err("Sign in to Google Drive first.".to_string());
    }
    let client = build_http_client(network, DnsTarget::DefaultSystem, 30)?;
    let synced_at = chrono::Utc::now().to_rfc3339();
    let payload = serde_json::to_string_pretty(&serde_json::json!({
        "app": "arXivLab",
        "version": app_version(),
        "syncedAt": synced_at,
        "paperCount": papers.len(),
        "papers": papers,
    }))
    .map_err(|e| e.to_string())?;

    if let Some(existing_id) = find_drive_manifest_id(&client, access_token).await? {
        let upload_url = format!(
            "https://www.googleapis.com/upload/drive/v3/files/{existing_id}?uploadType=media"
        );
        let res = client
            .patch(&upload_url)
            .bearer_auth(access_token)
            .header("Content-Type", "application/json")
            .body(payload)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("Google Drive upload failed: HTTP {}", res.status()));
        }
    } else {
        let boundary = format!("arxivlab_{}", uuid::Uuid::new_v4().simple());
        let meta = serde_json::json!({
            "name": LIBRARY_FILE_NAME,
            "parents": ["appDataFolder"],
            "mimeType": "application/json",
        });
        let body = format!(
            "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{}\r\n--{boundary}\r\nContent-Type: application/json\r\n\r\n{payload}\r\n--{boundary}--",
            meta
        );
        let res = client
            .post("https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart")
            .bearer_auth(access_token)
            .header(
                "Content-Type",
                format!("multipart/related; boundary={boundary}"),
            )
            .body(body)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("Google Drive create failed: HTTP {}", res.status()));
        }
    }
    Ok((
        synced_at,
        format!(
            "Backed up {} papers to Google Drive (appDataFolder).",
            papers.len()
        ),
    ))
}

pub async fn pull_library_from_google_drive(
    access_token: &str,
    network: &NetworkConfig,
) -> Result<Vec<SavedPaper>, String> {
    if access_token.trim().is_empty() {
        return Err("Sign in to Google Drive first.".to_string());
    }
    let client = build_http_client(network, DnsTarget::DefaultSystem, 30)?;
    let file_id = find_drive_manifest_id(&client, access_token)
        .await?
        .ok_or_else(|| "No arXivLab snapshot found in Google Drive.".to_string())?;
    let res = client
        .get(format!(
            "https://www.googleapis.com/drive/v3/files/{file_id}?alt=media"
        ))
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !res.status().is_success() {
        return Err(format!("Google Drive download failed: HTTP {}", res.status()));
    }
    let val: serde_json::Value = res.json().await.map_err(|e| e.to_string())?;
    if let Some(arr) = val.get("papers") {
        serde_json::from_value(arr.clone()).map_err(|e| e.to_string())
    } else {
        serde_json::from_value(val).map_err(|e| e.to_string())
    }
}
