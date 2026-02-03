// Database operations implementation
use super::*;
use rusqlite::{params, Result as SqliteResult};
use std::sync::Arc;

// Playlist operations
pub fn create_playlist(playlist: NewPlaylist) -> SqliteResult<Playlist> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let timestamp = get_current_timestamp();
    
    conn_lock.execute(
        "INSERT INTO playlists (
            id, name, serverUrl, username, password, date_created, type, 
            userAgent, origin, referrer, filePath, autoRefresh, macAddress, url
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            playlist.id,
            playlist.name,
            playlist.server_url,
            playlist.username,
            playlist.password,
            timestamp,
            playlist.r#type,
            playlist.user_agent,
            playlist.origin,
            playlist.referrer,
            playlist.file_path,
            playlist.auto_refresh as i64,
            playlist.mac_address,
            playlist.url,
        ],
    )?;
    
    let created_playlist = get_playlist(playlist.id)?;
    Ok(created_playlist)
}

pub fn get_playlist(playlist_id: String) -> SqliteResult<Playlist> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    conn_lock.query_row(
        "SELECT id, name, serverUrl, username, password, date_created, last_updated, 
                type, userAgent, origin, referrer, filePath, autoRefresh, macAddress, url, last_usage 
         FROM playlists WHERE id = ?1",
        params![playlist_id],
        |row| Ok(Playlist {
            id: row.get(0)?,
            name: row.get(1)?,
            server_url: row.get(2)?,
            username: row.get(3)?,
            password: row.get(4)?,
            date_created: row.get(5)?,
            last_updated: row.get(6)?,
            r#type: row.get(7)?,
            user_agent: row.get(8)?,
            origin: row.get(9)?,
            referrer: row.get(10)?,
            file_path: row.get(11)?,
            auto_refresh: row.get(12)? != 0,
            mac_address: row.get(13)?,
            url: row.get(14)?,
            last_usage: row.get(15)?,
        }),
    )
}

pub fn update_playlist(playlist_id: String, updates: serde_json::Value) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let mut update_sql = String::from("UPDATE playlists SET ");
    let mut params = Vec::new();
    
    if let Some(name) = updates.get("name").and_then(|v| v.as_str()) {
        update_sql.push_str("name = ?1, ");
        params.push(name.to_string());
    }
    
    if let Some(server_url) = updates.get("serverUrl").and_then(|v| v.as_str()) {
        update_sql.push_str("serverUrl = ?2, ");
        params.push(server_url.to_string());
    }
    
    if let Some(username) = updates.get("username").and_then(|v| v.as_str()) {
        update_sql.push_str("username = ?3, ");
        params.push(username.to_string());
    }
    
    if let Some(password) = updates.get("password").and_then(|v| v.as_str()) {
        update_sql.push_str("password = ?4, ");
        params.push(password.to_string());
    }
    
    if let Some(last_updated) = updates.get("lastUpdated").and_then(|v| v.as_str()) {
        update_sql.push_str("last_updated = ?5, ");
        params.push(last_updated.to_string());
    }
    
    if let Some(user_agent) = updates.get("userAgent").and_then(|v| v.as_str()) {
        update_sql.push_str("userAgent = ?6, ");
        params.push(user_agent.to_string());
    }
    
    if let Some(origin) = updates.get("origin").and_then(|v| v.as_str()) {
        update_sql.push_str("origin = ?7, ");
        params.push(origin.to_string());
    }
    
    if let Some(referrer) = updates.get("referrer").and_then(|v| v.as_str()) {
        update_sql.push_str("referrer = ?8, ");
        params.push(referrer.to_string());
    }
    
    if let Some(file_path) = updates.get("filePath").and_then(|v| v.as_str()) {
        update_sql.push_str("filePath = ?9, ");
        params.push(file_path.to_string());
    }
    
    if let Some(auto_refresh) = updates.get("autoRefresh").and_then(|v| v.as_bool()) {
        update_sql.push_str("autoRefresh = ?10, ");
        params.push(auto_refresh as i64);
    }
    
    if let Some(mac_address) = updates.get("macAddress").and_then(|v| v.as_str()) {
        update_sql.push_str("macAddress = ?11, ");
        params.push(mac_address.to_string());
    }
    
    if let Some(url) = updates.get("url").and_then(|v| v.as_str()) {
        update_sql.push_str("url = ?12, ");
        params.push(url.to_string());
    }
    
    if let Some(last_usage) = updates.get("lastUsage").and_then(|v| v.as_str()) {
        update_sql.push_str("last_usage = ?13, ");
        params.push(last_usage.to_string());
    }
    
    // Remove trailing comma and space
    if update_sql.ends_with(", ") {
        update_sql.truncate(update_sql.len() - 2);
    } else {
        // No updates provided
        return Ok(false);
    }
    
    update_sql.push_str(" WHERE id = ?");
    let param_index = params.len() + 1;
    update_sql.push_str(&param_index.to_string());
    params.push(playlist_id);
    
    let mut stmt = conn_lock.prepare(&update_sql)?;
    let result = stmt.execute(rusqlite::params_from_iter(params))?;
    
    Ok(result > 0)
}

pub fn delete_playlist(playlist_id: String) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let result = conn_lock.execute("DELETE FROM playlists WHERE id = ?1", params![playlist_id])?;
    Ok(result > 0)
}

// Category operations
pub fn save_categories(playlist_id: String, categories: Vec<NewCategory>) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let tx = conn_lock.transaction()?;
    
    // Delete existing categories for this playlist
    tx.execute("DELETE FROM categories WHERE playlist_id = ?1", params![playlist_id])?;
    
    // Insert new categories
    for category in categories {
        tx.execute(
            "INSERT INTO categories (playlist_id, name, type, xtream_id, hidden) 
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                category.playlist_id,
                category.name,
                category.r#type,
                category.xtream_id,
                category.hidden as i64,
            ],
        )?;
    }
    
    tx.commit()?;
    Ok(true)
}

pub fn get_categories(playlist_id: String, category_type: String) -> SqliteResult<Vec<Category>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let mut stmt = conn_lock.prepare(
        "SELECT id, playlist_id, name, type, xtream_id, hidden 
         FROM categories 
         WHERE playlist_id = ?1 AND type = ?2 
         ORDER BY name COLLATE NOCASE"
    )?;
    
    let category_rows = stmt.query_map(params![playlist_id, category_type], |row| {
        Ok(Category {
            id: row.get(0)?,
            playlist_id: row.get(1)?,
            name: row.get(2)?,
            r#type: row.get(3)?,
            xtream_id: row.get(4)?,
            hidden: row.get(5)? != 0,
        })
    })?;
    
    let mut categories = Vec::new();
    for category in category_rows {
        categories.push(category?);
    }
    
    Ok(categories)
}

// Content operations
pub fn save_content(playlist_id: String, streams: Vec<NewContent>) -> SqliteResult<usize> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let tx = conn_lock.transaction()?;
    
    // Delete existing content for this playlist
    tx.execute(
        "DELETE FROM content WHERE category_id IN (
            SELECT id FROM categories WHERE playlist_id = ?1
        )",
        params![playlist_id],
    )?;
    
    // Insert new content
    let mut count = 0;
    for stream in streams {
        tx.execute(
            "INSERT INTO content (
                category_id, title, rating, added, poster_url, xtream_id, type
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                stream.category_id,
                stream.title,
                stream.rating,
                stream.added,
                stream.poster_url,
                stream.xtream_id,
                stream.r#type,
            ],
        )?;
        count += 1;
    }
    
    tx.commit()?;
    Ok(count)
}

pub fn get_content(playlist_id: String, content_type: String) -> SqliteResult<Vec<Content>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let mut stmt = conn_lock.prepare(
        "SELECT c.id, c.category_id, c.title, c.rating, c.added, c.poster_url, c.xtream_id, c.type 
         FROM content c 
         JOIN categories cat ON c.category_id = cat.id 
         WHERE cat.playlist_id = ?1 AND c.type = ?2 
         ORDER BY c.title COLLATE NOCASE"
    )?;
    
    let content_rows = stmt.query_map(params![playlist_id, content_type], |row| {
        Ok(Content {
            id: row.get(0)?,
            category_id: row.get(1)?,
            title: row.get(2)?,
            rating: row.get(3)?,
            added: row.get(4)?,
            poster_url: row.get(5)?,
            xtream_id: row.get(6)?,
            r#type: row.get(7)?,
        })
    })?;
    
    let mut content = Vec::new();
    for item in content_rows {
        content.push(item?);
    }
    
    Ok(content)
}

// Favorite operations
pub fn add_favorite(content_id: i64, playlist_id: String) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let timestamp = get_current_timestamp();
    
    let result = conn_lock.execute(
        "INSERT OR IGNORE INTO favorites (content_id, playlist_id, added_at) 
         VALUES (?1, ?2, ?3)",
        params![content_id, playlist_id, timestamp],
    )?;
    
    Ok(result > 0)
}

pub fn remove_favorite(content_id: i64, playlist_id: String) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let result = conn_lock.execute(
        "DELETE FROM favorites WHERE content_id = ?1 AND playlist_id = ?2",
        params![content_id, playlist_id],
    )?;
    
    Ok(result > 0)
}

pub fn is_favorite(content_id: i64, playlist_id: String) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let count: i64 = conn_lock.query_row(
        "SELECT COUNT(*) FROM favorites WHERE content_id = ?1 AND playlist_id = ?2",
        params![content_id, playlist_id],
        |row| row.get(0),
    )?;
    
    Ok(count > 0)
}

pub fn get_favorites(playlist_id: String) -> SqliteResult<Vec<Favorite>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let mut stmt = conn_lock.prepare(
        "SELECT id, content_id, playlist_id, added_at 
         FROM favorites 
         WHERE playlist_id = ?1 
         ORDER BY added_at DESC"
    )?;
    
    let favorite_rows = stmt.query_map(params![playlist_id], |row| {
        Ok(Favorite {
            id: row.get(0)?,
            content_id: row.get(1)?,
            playlist_id: row.get(2)?,
            added_at: row.get(3)?,
        })
    })?;
    
    let mut favorites = Vec::new();
    for favorite in favorite_rows {
        favorites.push(favorite?);
    }
    
    Ok(favorites)
}

// Recently viewed operations
pub fn add_recent_item(content_id: i64, playlist_id: String) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let timestamp = get_current_timestamp();
    
    // Remove existing entry if it exists
    conn_lock.execute(
        "DELETE FROM recently_viewed WHERE content_id = ?1 AND playlist_id = ?2",
        params![content_id, playlist_id],
    )?;
    
    // Insert new entry
    let result = conn_lock.execute(
        "INSERT INTO recently_viewed (content_id, playlist_id, viewed_at) 
         VALUES (?1, ?2, ?3)",
        params![content_id, playlist_id, timestamp],
    )?;
    
    Ok(result > 0)
}

pub fn get_recent_items(playlist_id: String) -> SqliteResult<Vec<RecentlyViewed>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let mut stmt = conn_lock.prepare(
        "SELECT id, content_id, playlist_id, viewed_at 
         FROM recently_viewed 
         WHERE playlist_id = ?1 
         ORDER BY viewed_at DESC 
         LIMIT 50"
    )?;
    
    let recent_rows = stmt.query_map(params![playlist_id], |row| {
        Ok(RecentlyViewed {
            id: row.get(0)?,
            content_id: row.get(1)?,
            playlist_id: row.get(2)?,
            viewed_at: row.get(3)?,
        })
    })?;
    
    let mut recent_items = Vec::new();
    for item in recent_rows {
        recent_items.push(item?);
    }
    
    Ok(recent_items)
}

pub fn clear_playlist_recent_items(playlist_id: String) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let result = conn_lock.execute(
        "DELETE FROM recently_viewed WHERE playlist_id = ?1",
        params![playlist_id],
    )?;
    
    Ok(result > 0)
}

// Playback position operations
pub fn save_playback_position(playlist_id: String, data: serde_json::Value) -> SqliteResult<bool> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let content_xtream_id = data.get("contentXtreamId").and_then(|v| v.as_i64()).unwrap_or(0);
    let content_type = data.get("contentType").and_then(|v| v.as_str()).unwrap_or("vod").to_string();
    let position_seconds = data.get("positionSeconds").and_then(|v| v.as_i64()).unwrap_or(0);
    let duration_seconds = data.get("durationSeconds").and_then(|v| v.as_i64());
    let series_xtream_id = data.get("seriesXtreamId").and_then(|v| v.as_i64());
    let season_number = data.get("seasonNumber").and_then(|v| v.as_i64());
    let episode_number = data.get("episodeNumber").and_then(|v| v.as_i64());
    let timestamp = get_current_timestamp();
    
    let result = conn_lock.execute(
        "INSERT OR REPLACE INTO playback_positions (
            playlist_id, content_xtream_id, content_type, series_xtream_id, 
            season_number, episode_number, position_seconds, duration_seconds, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            playlist_id,
            content_xtream_id,
            content_type,
            series_xtream_id,
            season_number,
            episode_number,
            position_seconds,
            duration_seconds,
            timestamp,
        ],
    )?;
    
    Ok(result > 0)
}

pub fn get_playback_position(playlist_id: String, content_xtream_id: i64, content_type: String) -> SqliteResult<Option<PlaybackPosition>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    conn_lock.query_row(
        "SELECT id, playlist_id, content_xtream_id, content_type, series_xtream_id, 
                season_number, episode_number, position_seconds, duration_seconds, updated_at 
         FROM playback_positions 
         WHERE playlist_id = ?1 AND content_xtream_id = ?2 AND content_type = ?3",
        params![playlist_id, content_xtream_id, content_type],
        |row| Ok(PlaybackPosition {
            id: row.get(0)?,
            playlist_id: row.get(1)?,
            content_xtream_id: row.get(2)?,
            content_type: row.get(3)?,
            series_xtream_id: row.get(4)?,
            season_number: row.get(5)?,
            episode_number: row.get(6)?,
            position_seconds: row.get(7)?,
            duration_seconds: row.get(8)?,
            updated_at: row.get(9)?,
        }),
    ).optional()
}

// Download operations
pub fn downloads_start(download_data: serde_json::Value) -> SqliteResult<Result<serde_json::Value, String>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let playlist_id = download_data.get("playlistId").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let xtream_id = download_data.get("xtreamId").and_then(|v| v.as_i64()).unwrap_or(0);
    let content_type = download_data.get("contentType").and_then(|v| v.as_str()).unwrap_or("vod").to_string();
    let title = download_data.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let url = download_data.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let download_folder = download_data.get("downloadFolder").and_then(|v| v.as_str()).unwrap_or("").to_string();
    
    let timestamp = get_current_timestamp();
    
    // Check if download already exists
    let exists: i64 = conn_lock.query_row(
        "SELECT COUNT(*) FROM downloads WHERE playlist_id = ?1 AND xtream_id = ?2 AND content_type = ?3",
        params![playlist_id, xtream_id, content_type],
        |row| row.get(0),
    )?;
    
    if exists > 0 {
        return Ok(Err("Download already exists".to_string()));
    }
    
    let result = conn_lock.execute(
        "INSERT INTO downloads (
            playlist_id, xtream_id, content_type, series_xtream_id, season_number, 
            episode_number, title, url, file_name, file_path, poster_url, 
            status, bytes_downloaded, total_bytes, error_message, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
        params![
            playlist_id,
            xtream_id,
            content_type,
            download_data.get("seriesXtreamId").and_then(|v| v.as_i64()),
            download_data.get("seasonNumber").and_then(|v| v.as_i64()),
            download_data.get("episodeNumber").and_then(|v| v.as_i64()),
            title,
            url,
            download_data.get("fileName").and_then(|v| v.as_str()),
            None::<String>, // file_path will be set later
            download_data.get("posterUrl").and_then(|v| v.as_str()),
            "queued",
            0,
            None::<i64>, // total_bytes will be set later
            None::<String>, // error_message
            timestamp,
            timestamp,
        ],
    )?;
    
    let download_id = conn_lock.last_insert_rowid();
    
    // Start download process (this would be implemented in a separate module)
    // For now, just return success
    
    let response = serde_json::json!({
        "success": true,
        "id": download_id,
    });
    
    Ok(Ok(response))
}

pub fn downloads_get_list(playlist_id: Option<String>) -> SqliteResult<Vec<Download>> {
    let conn = get_db_connection()?;
    let conn_lock = conn.lock().unwrap();
    
    let query = if let Some(pid) = playlist_id {
        "SELECT id, playlist_id, xtream_id, content_type, series_xtream_id, season_number, 
                episode_number, title, url, file_name, file_path, poster_url, 
                status, bytes_downloaded, total_bytes, error_message, created_at, updated_at 
         FROM downloads 
         WHERE playlist_id = ?1 
         ORDER BY created_at DESC"
    } else {
        "SELECT id, playlist_id, xtream_id, content_type, series_xtream_id, season_number, 
                episode_number, title, url, file_name, file_path, poster_url, 
                status, bytes_downloaded, total_bytes, error_message, created_at, updated_at 
         FROM downloads 
         ORDER BY created_at DESC"
    };
    
    let mut stmt = conn_lock.prepare(&query)?;
    
    let download_rows = if let Some(pid) = playlist_id {
        stmt.query_map(params![pid], |row| {
            Ok(Download {
                id: row.get(0)?,
                playlist_id: row.get(1)?,
                xtream_id: row.get(2)?,
                content_type: row.get(3)?,
                series_xtream_id: row.get(4)?,
                season_number: row.get(5)?,
                episode_number: row.get(6)?,
                title: row.get(7)?,
                url: row.get(8)?,
                file_name: row.get(9)?,
                file_path: row.get(10)?,
                poster_url: row.get(11)?,
                status: row.get(12)?,
                bytes_downloaded: row.get(13)?,
                total_bytes: row.get(14)?,
                error_message: row.get(15)?,
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
            })
        })?
    } else {
        stmt.query_map(params![], |row| {
            Ok(Download {
                id: row.get(0)?,
                playlist_id: row.get(1)?,
                xtream_id: row.get(2)?,
                content_type: row.get(3)?,
                series_xtream_id: row.get(4)?,
                season_number: row.get(5)?,
                episode_number: row.get(6)?,
                title: row.get(7)?,
                url: row.get(8)?,
                file_name: row.get(9)?,
                file_path: row.get(10)?,
                poster_url: row.get(11)?,
                status: row.get(12)?,
                bytes_downloaded: row.get(13)?,
                total_bytes: row.get(14)?,
                error_message: row.get(15)?,
                created_at: row.get(16)?,
                updated_at: row.get(17)?,
            })
        })?
    };
    
    let mut downloads = Vec::new();
    for download in download_rows {
        downloads.push(download?);
    }
    
    Ok(downloads)
}