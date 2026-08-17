use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ArtworkStatus {
    Ready,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ArtworkAsset {
    pub key: String,
    pub original_url: String,
    pub local_path: String,
    pub width: u32,
    pub height: u32,
    pub byte_size: u64,
    pub status: ArtworkStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CacheStats {
    pub artwork_count: u32,
    pub byte_size: u64,
    pub limit_bytes: u64,
    pub playlist_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImportProgress {
    pub job_id: String,
    pub playlist_id: String,
    pub stage: ImportStage,
    pub total: u32,
    pub completed: u32,
    pub failed: u32,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ImportStage {
    Fetching,
    Downloading,
    Processing,
    Indexing,
    Completed,
    Failed,
    Cancelled,
}

pub const MAX_CACHE_BYTES: u64 = 1024 * 1024 * 1024;
pub const MAX_DOWNLOAD_BYTES: u64 = 10 * 1024 * 1024;
pub const ARTWORK_SIZE_PX: u32 = 512;
