// Database models for IPTVnator
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub server_url: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub date_created: String,
    pub last_updated: Option<String>,
    pub r#type: String, // 'xtream', 'stalker', 'm3u-file', 'm3u-text', 'm3u-url'
    pub user_agent: Option<String>,
    pub origin: Option<String>,
    pub referrer: Option<String>,
    pub file_path: Option<String>,
    pub auto_refresh: bool,
    pub mac_address: Option<String>,
    pub url: Option<String>,
    pub last_usage: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Category {
    pub id: i64,
    pub playlist_id: String,
    pub name: String,
    pub r#type: String, // 'live', 'movies', 'series'
    pub xtream_id: i64,
    pub hidden: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Content {
    pub id: i64,
    pub category_id: i64,
    pub title: String,
    pub rating: Option<String>,
    pub added: Option<String>,
    pub poster_url: Option<String>,
    pub xtream_id: i64,
    pub r#type: String, // 'live', 'movie', 'series'
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RecentlyViewed {
    pub id: i64,
    pub content_id: i64,
    pub playlist_id: String,
    pub viewed_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Favorite {
    pub id: i64,
    pub content_id: i64,
    pub playlist_id: String,
    pub added_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EpgChannel {
    pub id: String,
    pub display_name: String,
    pub icon_url: Option<String>,
    pub url: Option<String>,
    pub source_url: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EpgProgram {
    pub id: i64,
    pub channel_id: String,
    pub start: String,
    pub stop: String,
    pub title: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub icon_url: Option<String>,
    pub rating: Option<String>,
    pub episode_num: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlaybackPosition {
    pub id: i64,
    pub playlist_id: String,
    pub content_xtream_id: i64,
    pub content_type: String, // 'vod', 'episode'
    pub series_xtream_id: Option<i64>,
    pub season_number: Option<i64>,
    pub episode_number: Option<i64>,
    pub position_seconds: i64,
    pub duration_seconds: Option<i64>,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Download {
    pub id: i64,
    pub playlist_id: String,
    pub xtream_id: i64,
    pub content_type: String, // 'vod', 'episode'
    pub series_xtream_id: Option<i64>,
    pub season_number: Option<i64>,
    pub episode_number: Option<i64>,
    pub title: String,
    pub url: String,
    pub file_name: Option<String>,
    pub file_path: Option<String>,
    pub poster_url: Option<String>,
    pub status: String, // 'queued', 'downloading', 'completed', 'failed', 'canceled'
    pub bytes_downloaded: i64,
    pub total_bytes: Option<i64>,
    pub error_message: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NewPlaylist {
    pub id: String,
    pub name: String,
    pub server_url: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub r#type: String,
    pub user_agent: Option<String>,
    pub origin: Option<String>,
    pub referrer: Option<String>,
    pub file_path: Option<String>,
    pub auto_refresh: bool,
    pub mac_address: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NewCategory {
    pub playlist_id: String,
    pub name: String,
    pub r#type: String,
    pub xtream_id: i64,
    pub hidden: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NewContent {
    pub category_id: i64,
    pub title: String,
    pub rating: Option<String>,
    pub added: Option<String>,
    pub poster_url: Option<String>,
    pub xtream_id: i64,
    pub r#type: String,
}