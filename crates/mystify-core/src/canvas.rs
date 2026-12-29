//! Spotify Canvas metadata + public MP4 download for a track.

use crate::client::ApiClient;
use crate::error::SpotifyError;
use crate::pathfinder::Pathfinder;
use serde_json::json;

#[derive(Clone, Debug, Default)]
pub struct CanvasInfo {
    pub uri: String,
    pub kind: String,
    pub file_id: Option<String>,
    pub url: Option<String>,
}

/// Loads Canvas metadata via the web-player `canvas` query.
pub async fn load_canvas(
    pf: &Pathfinder,
    track_uri: &str,
) -> Result<Option<CanvasInfo>, SpotifyError> {
    let v = pf
        .web("canvas", json!({ "trackUri": track_uri }))
        .await?;
    let Some(c) = v
        .pointer("/data/trackUnion/canvas")
        .filter(|c| !c.is_null())
    else {
        return Ok(None);
    };
    Ok(Some(CanvasInfo {
        uri: c.get("uri").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        kind: c.get("type").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        file_id: c
            .get("fileId")
            .and_then(|x| x.as_str())
            .map(String::from),
        url: c.get("url").and_then(|x| x.as_str()).map(String::from),
    }))
}

pub const MAX_CANVAS_BYTES: usize = 24 * 1024 * 1024;

/// Strictly allows only `https://` Canvas CDN URLs with no userinfo, backslashes, or control chars.
pub fn is_safe_canvas_url(url: &str) -> bool {
    if url.is_empty()
        || url.len() > 2048
        || url.chars().any(|c| c.is_control() || c == '\\')
    {
        return false;
    }
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    !authority.is_empty() && !authority.contains('@')
}

/// Downloads the public Canvas media (video loop / gif / image) from Spotify's
/// CDN. Video decoding for display is a UI concern.
pub async fn download_canvas(api: &ApiClient, info: &CanvasInfo) -> Result<Vec<u8>, SpotifyError> {
    let url = info.url.as_deref().ok_or_else(|| SpotifyError::Status {
        status: 0,
        body: "canvas metadata has no url".into(),
    })?;
    if !is_safe_canvas_url(url) {
        return Err(SpotifyError::Status {
            status: 0,
            body: "canvas URL rejected by security policy".into(),
        });
    }
    let bytes = api.get_public_bytes(url, &[]).await?;
    if bytes.len() > MAX_CANVAS_BYTES {
        return Err(SpotifyError::Status {
            status: 0,
            body: "canvas media exceeds maximum allowed size".into(),
        });
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_url_policy_allows_only_clean_https() {
        assert!(is_safe_canvas_url("https://canvaz.scdn.co/upload/artist/loop.mp4"));
        assert!(!is_safe_canvas_url("http://canvaz.scdn.co/loop.mp4"));
        assert!(!is_safe_canvas_url("file:///etc/passwd"));
        assert!(!is_safe_canvas_url("https://user:pass@canvaz.scdn.co/loop.mp4"));
        assert!(!is_safe_canvas_url("https://canvaz.scdn.co/a\\b.mp4"));
        assert!(!is_safe_canvas_url("https://canvaz.scdn.co/a\nb.mp4"));
        assert!(!is_safe_canvas_url("https:///no-host"));
    }
}
