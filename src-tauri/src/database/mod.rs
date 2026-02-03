// Database module for IPTVnator Tauri backend
// This module handles all database operations using rusqlite

use rusqlite::{Connection, params, Result as SqliteResult, OptionalExtension};
use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use once_cell::sync::OnceCell;
use chrono::Utc;
use uuid::Uuid;

pub mod models;
pub mod schema;
pub mod operations;

use models::*;

static DB_CONNECTION: OnceCell<Arc<Mutex<Connection>>> = OnceCell::new();

pub fn get_db_connection() -> SqliteResult<Arc<Mutex<Connection>>> {
    DB_CONNECTION.get_or_try_init(|| {
        let app_data_dir = tauri::api::path::data_dir()
            .expect("Failed to get data directory")
            .join("iptvnator");
        
        std::fs::create_dir_all(&app_data_dir)?;
        
        let db_path = app_data_dir.join("databases").join("iptvnator.db");
        std::fs::create_dir_all(db_path.parent().unwrap())?;
        
        let conn = Connection::open(db_path)?;
        
        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        
        // Create tables if they don't exist
        create_tables(&conn)?;
        
        Ok(Arc::new(Mutex::new(conn)))
    }).cloned()
}

fn create_tables(conn: &Connection) -> SqliteResult<()> {
    // Create playlists table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS playlists (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            serverUrl TEXT,
            username TEXT,
            password TEXT,
            date_created TEXT DEFAULT (datetime('now')),
            last_updated TEXT,
            type TEXT NOT NULL CHECK(type IN ('xtream', 'stalker', 'm3u-file', 'm3u-text', 'm3u-url')),
            userAgent TEXT,
            origin TEXT,
            referrer TEXT,
            filePath TEXT,
            autoRefresh INTEGER DEFAULT 0,
            macAddress TEXT,
            url TEXT,
            last_usage TEXT
        )",
        [],
    )?;
    
    // Create categories table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id TEXT NOT NULL,
            name TEXT NOT NULL,
            type TEXT NOT NULL CHECK(type IN ('live', 'movies', 'series')),
            xtream_id INTEGER NOT NULL,
            hidden INTEGER DEFAULT 0,
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Create content table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS content (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            category_id INTEGER NOT NULL,
            title TEXT NOT NULL,
            rating TEXT,
            added TEXT,
            poster_url TEXT,
            xtream_id INTEGER NOT NULL,
            type TEXT NOT NULL CHECK(type IN ('live', 'movie', 'series')),
            FOREIGN KEY (category_id) REFERENCES categories(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Create recently_viewed table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS recently_viewed (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            content_id INTEGER NOT NULL,
            playlist_id TEXT NOT NULL,
            viewed_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (content_id) REFERENCES content(id) ON DELETE CASCADE,
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
            UNIQUE(content_id, playlist_id)
        )",
        [],
    )?;
    
    // Create favorites table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS favorites (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            content_id INTEGER NOT NULL,
            playlist_id TEXT NOT NULL,
            added_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (content_id) REFERENCES content(id) ON DELETE CASCADE,
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
            UNIQUE(content_id, playlist_id)
        )",
        [],
    )?;
    
    // Create epg_channels table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS epg_channels (
            id TEXT PRIMARY KEY,
            display_name TEXT NOT NULL,
            icon_url TEXT,
            url TEXT,
            source_url TEXT NOT NULL,
            updated_at TEXT DEFAULT (datetime('now'))
        )",
        [],
    )?;
    
    // Create epg_programs table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS epg_programs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            channel_id TEXT NOT NULL,
            start TEXT NOT NULL,
            stop TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT,
            category TEXT,
            icon_url TEXT,
            rating TEXT,
            episode_num TEXT,
            FOREIGN KEY (channel_id) REFERENCES epg_channels(id) ON DELETE CASCADE
        )",
        [],
    )?;
    
    // Create playback_positions table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS playback_positions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id TEXT NOT NULL,
            content_xtream_id INTEGER NOT NULL,
            content_type TEXT NOT NULL CHECK(content_type IN ('vod', 'episode')),
            series_xtream_id INTEGER,
            season_number INTEGER,
            episode_number INTEGER,
            position_seconds INTEGER NOT NULL DEFAULT 0,
            duration_seconds INTEGER,
            updated_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
            UNIQUE(content_xtream_id, playlist_id, content_type)
        )",
        [],
    )?;
    
    // Create downloads table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS downloads (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            playlist_id TEXT NOT NULL,
            xtream_id INTEGER NOT NULL,
            content_type TEXT NOT NULL CHECK(content_type IN ('vod', 'episode')),
            series_xtream_id INTEGER,
            season_number INTEGER,
            episode_number INTEGER,
            title TEXT NOT NULL,
            url TEXT NOT NULL,
            file_name TEXT,
            file_path TEXT,
            poster_url TEXT,
            status TEXT NOT NULL CHECK(status IN ('queued', 'downloading', 'completed', 'failed', 'canceled')) DEFAULT 'queued',
            bytes_downloaded INTEGER DEFAULT 0,
            total_bytes INTEGER,
            error_message TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            updated_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (playlist_id) REFERENCES playlists(id) ON DELETE CASCADE,
            UNIQUE(xtream_id, playlist_id, content_type)
        )",
        [],
    )?;
    
    // Create indexes
    conn.execute("CREATE INDEX IF NOT EXISTS idx_categories_playlist ON categories(playlist_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_categories_type ON categories(type)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_content_type ON content(type)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_content_category ON content(category_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_content_title ON content(title)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_content_xtream ON content(xtream_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS recently_viewed_playlist_idx ON recently_viewed(playlist_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS recently_viewed_viewed_at_idx ON recently_viewed(viewed_at)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS favorites_playlist_idx ON favorites(playlist_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS favorites_content_idx ON favorites(content_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_epg_channels_source ON epg_channels(source_url)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_epg_channels_name ON epg_channels(display_name)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_epg_programs_channel ON epg_programs(channel_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_epg_programs_start ON epg_programs(start)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_epg_programs_time_range ON epg_programs(channel_id, start, stop)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS playback_positions_playlist_idx ON playback_positions(playlist_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS playback_positions_series_idx ON playback_positions(series_xtream_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS playback_positions_updated_idx ON playback_positions(updated_at)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS downloads_playlist_idx ON downloads(playlist_id)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS downloads_status_idx ON downloads(status)", [])?;
    
    Ok(())
}

pub fn get_current_timestamp() -> String {
    Utc::now().to_rfc3339()
}