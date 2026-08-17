use chrono::Utc;
use serde_json::Value;

use crate::domain::{
    Ownership, Playlist, PlaylistSummary, Privacy, ProviderKind, Track, ValidationReport,
};

pub fn map_playlists(value: &Value, current_user_id: &str) -> Result<Vec<PlaylistSummary>, String> {
    let list = value
        .get("playlist")
        .or_else(|| value.get("playlists"))
        .and_then(Value::as_array)
        .ok_or_else(|| "missing playlist array".to_string())?;
    let mut out = Vec::new();
    for item in list {
        out.push(map_playlist_summary(item, current_user_id)?);
    }
    Ok(dedupe_playlists(out))
}

pub fn map_playlist_summary(
    item: &Value,
    current_user_id: &str,
) -> Result<PlaylistSummary, String> {
    let id = item
        .get("id")
        .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
        .ok_or_else(|| "missing playlist id".to_string())?;
    let name = item
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("未命名歌单")
        .to_string();
    let cover_url = item
        .get("coverImgUrl")
        .or_else(|| item.get("picUrl"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let track_count = item.get("trackCount").and_then(Value::as_u64).unwrap_or(0) as u32;
    let owner_user_id = item
        .get("userId")
        .or_else(|| item.get("creator").and_then(|c| c.get("userId")))
        .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
        .unwrap_or(0)
        .to_string();
    let subscribed = item
        .get("subscribed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let ownership = if subscribed && owner_user_id != current_user_id {
        Ownership::Subscribed
    } else if subscribed {
        Ownership::Subscribed
    } else {
        Ownership::Created
    };
    let privacy_code = item.get("privacy").and_then(Value::as_i64).unwrap_or(0);
    Ok(PlaylistSummary {
        id: id.to_string(),
        provider: ProviderKind::Netease,
        name,
        cover_url,
        track_count,
        owner_user_id,
        ownership,
        privacy: if privacy_code == 0 {
            Privacy::Public
        } else {
            Privacy::Private
        },
    })
}

pub fn map_playlist_detail(value: &Value) -> Result<Playlist, String> {
    let playlist = value
        .get("playlist")
        .ok_or_else(|| "missing playlist object".to_string())?;
    let id = playlist
        .get("id")
        .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
        .ok_or_else(|| "missing id".to_string())?;
    let name = playlist
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("未命名歌单")
        .to_string();
    let tracks = playlist
        .get("tracks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mapped: Vec<Track> = tracks.iter().filter_map(|t| map_track(t).ok()).collect();
    let track_count = playlist
        .get("trackCount")
        .and_then(Value::as_u64)
        .unwrap_or(mapped.len() as u64) as u32;
    Ok(Playlist {
        id: id.to_string(),
        provider: ProviderKind::Netease,
        name,
        track_count,
        tracks: mapped,
        imported_at: Utc::now().to_rfc3339(),
    })
}

pub fn map_track(item: &Value) -> Result<Track, String> {
    let id = item
        .get("id")
        .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
        .ok_or_else(|| "missing track id".to_string())?;
    let title = item
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("未知曲目")
        .to_string();
    let album = item.get("al").or_else(|| item.get("album"));
    let album_id = album
        .and_then(|a| a.get("id"))
        .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
        .unwrap_or(0)
        .to_string();
    let album_name = album
        .and_then(|a| a.get("name"))
        .and_then(Value::as_str)
        .unwrap_or("未知专辑")
        .to_string();
    let artwork_url = album
        .and_then(|a| a.get("picUrl"))
        .and_then(Value::as_str)
        .map(|url| sized_cover_url(url, 512));
    let artists = item
        .get("ar")
        .or_else(|| item.get("artists"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|a| a.get("name").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    Ok(Track {
        id: id.to_string(),
        title,
        album_id,
        album_name,
        artists,
        artwork_url,
        artwork_key: None,
    })
}

pub fn map_songs_detail(value: &Value) -> Result<Vec<Track>, String> {
    let songs = value
        .get("songs")
        .and_then(Value::as_array)
        .ok_or_else(|| "missing songs".to_string())?;
    Ok(songs.iter().filter_map(|s| map_track(s).ok()).collect())
}

pub fn track_ids(value: &Value) -> Vec<i64> {
    value
        .get("playlist")
        .and_then(|p| p.get("trackIds"))
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    item.get("id")
                        .and_then(|v| v.as_i64().or_else(|| v.as_u64().map(|n| n as i64)))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn classify_playlist_error(code: i64, message: &str) -> PlaylistAccess {
    let lower = message.to_ascii_lowercase();
    if code == 404 || lower.contains("not exist") || message.contains("不存在") {
        PlaylistAccess::NotFound
    } else if code == 401
        || code == 403
        || message.contains("无权限")
        || message.contains("没有权限")
        || message.contains("private")
        || message.contains("隐私")
    {
        PlaylistAccess::Private
    } else if code == 301 || code == 302 {
        PlaylistAccess::LoginRequired
    } else if code == 429 || code == 460 || code == 503 {
        PlaylistAccess::RateLimited
    } else {
        PlaylistAccess::Other(code)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlaylistAccess {
    Ok,
    NotFound,
    Private,
    LoginRequired,
    RateLimited,
    Other(i64),
}

pub fn sized_cover_url(url: &str, size: u32) -> String {
    if url.contains("param=") {
        return url.to_string();
    }
    if url.contains('?') {
        format!("{url}&param={size}y{size}")
    } else {
        format!("{url}?param={size}y{size}")
    }
}

pub fn validate_playlist(playlist: &Playlist) -> ValidationReport {
    let missing_artwork = playlist
        .tracks
        .iter()
        .filter(|t| t.artwork_url.is_none())
        .count() as u32;
    let unavailable_tracks = playlist
        .tracks
        .iter()
        .filter(|t| t.title.is_empty() || t.id.is_empty())
        .count() as u32;
    let mut notes = Vec::new();
    if missing_artwork > 0 {
        notes.push(format!("{missing_artwork} 首缺少封面，将使用占位图"));
    }
    if playlist.tracks.len() as u32 != playlist.track_count && playlist.track_count > 0 {
        notes.push("部分曲目详情未能补全".into());
    }
    ValidationReport {
        ok: !playlist.tracks.is_empty(),
        missing_artwork,
        unavailable_tracks,
        notes,
    }
}

fn dedupe_playlists(items: Vec<PlaylistSummary>) -> Vec<PlaylistSummary> {
    let mut seen = std::collections::HashSet::new();
    items
        .into_iter()
        .filter(|item| seen.insert(item.id.clone()))
        .collect()
}

pub fn load_json(name: &str) -> Value {
    let raw = match name {
        "playlists" => include_str!("../../tests/fixtures/playlists.json"),
        "playlist_detail" => include_str!("../../tests/fixtures/playlist_detail.json"),
        "playlist_private" => include_str!("../../tests/fixtures/playlist_private.json"),
        "playlist_missing" => include_str!("../../tests/fixtures/playlist_missing.json"),
        "account" => include_str!("../../tests/fixtures/account.json"),
        "songs_detail" => include_str!("../../tests/fixtures/songs_detail.json"),
        "qr_waiting" => include_str!("../../tests/fixtures/qr_waiting.json"),
        "qr_confirm" => include_str!("../../tests/fixtures/qr_confirm.json"),
        "qr_success" => include_str!("../../tests/fixtures/qr_success.json"),
        "qr_expired" => include_str!("../../tests/fixtures/qr_expired.json"),
        "session_expired" => include_str!("../../tests/fixtures/session_expired.json"),
        "provider_changed" => include_str!("../../tests/fixtures/provider_changed.json"),
        _ => "{}",
    };
    serde_json::from_str(raw).unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Ownership;

    #[test]
    fn maps_created_subscribed_and_private_playlists() {
        let value = load_json("playlists");
        let list = map_playlists(&value, "10001").unwrap();
        assert_eq!(list.len(), 4);
        assert_eq!(list[0].ownership, Ownership::Created);
        assert_eq!(list[1].privacy, Privacy::Private);
        assert_eq!(list[2].ownership, Ownership::Subscribed);
        assert!(!serde_json::to_string(&list).unwrap().contains("MUSIC_U"));
    }

    #[test]
    fn maps_playlist_tracks_and_cover_param() {
        let playlist = map_playlist_detail(&load_json("playlist_detail")).unwrap();
        assert_eq!(playlist.tracks.len(), 3);
        assert!(playlist.tracks[0]
            .artwork_url
            .as_ref()
            .unwrap()
            .contains("param=512y512"));
    }

    #[test]
    fn classifies_private_and_missing() {
        assert_eq!(
            classify_playlist_error(401, "无权限"),
            PlaylistAccess::Private
        );
        assert_eq!(
            classify_playlist_error(404, "不存在"),
            PlaylistAccess::NotFound
        );
    }

    #[test]
    fn unexpected_payload_is_detectable() {
        let value = load_json("provider_changed");
        assert!(map_playlists(&value, "1").is_err());
    }
}
