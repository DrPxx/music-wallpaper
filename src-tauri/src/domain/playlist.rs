use serde::{Deserialize, Serialize};

use super::auth::ProviderKind;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Ownership {
    Created,
    Subscribed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Privacy {
    Public,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistSummary {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
    pub cover_url: Option<String>,
    pub track_count: u32,
    pub owner_user_id: String,
    pub ownership: Ownership,
    pub privacy: Privacy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: String,
    pub title: String,
    pub album_id: String,
    pub album_name: String,
    pub artists: Vec<String>,
    pub artwork_url: Option<String>,
    pub artwork_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: String,
    pub provider: ProviderKind,
    pub name: String,
    pub track_count: u32,
    pub tracks: Vec<Track>,
    pub imported_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ValidationReport {
    pub ok: bool,
    pub missing_artwork: u32,
    pub unavailable_tracks: u32,
    pub notes: Vec<String>,
}
