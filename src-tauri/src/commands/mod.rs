// Command handlers for Tauri backend
use serde::{Serialize, Deserialize};
use tauri::Manager;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use once_cell::sync::OnceCell;
use reqwest::Client;
use url::Url;

// Import database operations
use crate::database::{operations::*, models::*};

// Global HTTP client
static HTTP_CLIENT: OnceCell<Client> = OnceCell::new();

fn get_http_client() -> &'static Client {
    HTTP_CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client")
    })
}

// App commands
#[tauri::command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
pub fn get_platform() -> String {
    if cfg!(target_os = "windows") {
        "win32".to_string()
    } else if cfg!(target_os = "macos") {
        "darwin".to_string()
    } else if cfg!(target_os = "linux") {
        "linux".to_string()
    } else {
        "unknown".to_string()
    }
}

// Database commands
#[tauri::command]
pub fn db_create_playlist(playlist: NewPlaylist) -> Result<Playlist, String> {
    create_playlist(playlist).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_get_playlist(playlist_id: String) -> Result<Playlist, String> {
    get_playlist(playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_update_playlist(playlist_id: String, updates: serde_json::Value) -> Result<bool, String> {
    update_playlist(playlist_id, updates).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_delete_playlist(playlist_id: String) -> Result<bool, String> {
    delete_playlist(playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_save_categories(playlist_id: String, categories: Vec<NewCategory>) -> Result<bool, String> {
    save_categories(playlist_id, categories).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_get_categories(playlist_id: String, category_type: String) -> Result<Vec<Category>, String> {
    get_categories(playlist_id, category_type).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_save_content(playlist_id: String, streams: Vec<NewContent>) -> Result<usize, String> {
    save_content(playlist_id, streams).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_get_content(playlist_id: String, content_type: String) -> Result<Vec<Content>, String> {
    get_content(playlist_id, content_type).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_add_favorite(content_id: i64, playlist_id: String) -> Result<bool, String> {
    add_favorite(content_id, playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_remove_favorite(content_id: i64, playlist_id: String) -> Result<bool, String> {
    remove_favorite(content_id, playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_is_favorite(content_id: i64, playlist_id: String) -> Result<bool, String> {
    is_favorite(content_id, playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_get_favorites(playlist_id: String) -> Result<Vec<Favorite>, String> {
    get_favorites(playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_add_recent_item(content_id: i64, playlist_id: String) -> Result<bool, String> {
    add_recent_item(content_id, playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_get_recent_items(playlist_id: String) -> Result<Vec<RecentlyViewed>, String> {
    get_recent_items(playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_clear_playlist_recent_items(playlist_id: String) -> Result<bool, String> {
    clear_playlist_recent_items(playlist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_save_playback_position(playlist_id: String, data: serde_json::Value) -> Result<bool, String> {
    save_playback_position(playlist_id, data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_get_playback_position(playlist_id: String, content_xtream_id: i64, content_type: String) -> Result<Option<PlaybackPosition>, String> {
    get_playback_position(playlist_id, content_xtream_id, content_type).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn db_downloads_start(download_data: serde_json::Value) -> Result<serde_json::Value, String> {
    downloads_start(download_data).map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn db_downloads_get_list(playlist_id: Option<String>) -> Result<Vec<Download>, String> {
    downloads_get_list(playlist_id).map_err(|e| e.to_string())
}

// File operations
#[tauri::command]
pub async fn save_file_dialog(default_path: String, filters: Option<Vec<serde_json::Value>>) -> Result<Option<String>, String> {
    use tauri::api::dialog::FileDialogBuilder;
    
    let mut builder = FileDialogBuilder::new()
        .set_title("Save File")
        .set_file_name(&default_path);
    
    if let Some(filter_list) = filters {
        for filter in filter_list {
            if let Some(filter_obj) = filter.as_object() {
                if let (Some(name), Some(extensions)) = (
                    filter_obj.get("name").and_then(|v| v.as_str()),
                    filter_obj.get("extensions").and_then(|v| v.as_array())
                ) {
                    let mut filter_str = String::new();
                    for (i, ext) in extensions.iter().enumerate() {
                        if i > 0 {
                            filter_str.push_str(";");
                        }
                        if let Some(ext_str) = ext.as_str() {
                            if ext_str.starts_with('.') {
                                filter_str.push_str(ext_str);
                            } else {
                                filter_str.push_str(".");
                                filter_str.push_str(ext_str);
                            }
                        }
                    }
                    builder = builder.add_filter(name, &filter_str);
                }
            }
        }
    }
    
    if let Some(path) = builder.save_file().await {
        Ok(Some(path.to_string_lossy().into_owned()))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn write_file(file_path: String, content: String) -> Result<serde_json::Value, String> {
    use std::io::Write;
    
    let path = PathBuf::from(&file_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    
    let mut file = std::fs::File::create(&file_path).map_err(|e| e.to_string())?;
    file.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
    
    Ok(serde_json::json!({
        "success": true
    }))
}

#[tauri::command]
pub async fn select_folder_dialog() -> Result<Option<String>, String> {
    use tauri::api::dialog::FileDialogBuilder;
    
    if let Some(path) = FileDialogBuilder::new()
        .set_title("Select Folder")
        .pick_folder().await {
        Ok(Some(path.to_string_lossy().into_owned()))
    } else {
        Ok(None)
    }
}

// Network operations
static USER_AGENT: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

#[tauri::command]
pub fn set_user_agent(user_agent: String, _referer: Option<String>) -> Result<(), String> {
    let mut ua = USER_AGENT.lock().unwrap();
    *ua = Some(user_agent);
    Ok(())
}

// Player operations
#[tauri::command]
pub fn open_in_mpv(
    url: String,
    title: String,
    user_agent: Option<String>,
    referer: Option<String>,
    origin: Option<String>,
    _content_info: Option<serde_json::Value>,
    _start_time: Option<i64>,
) -> Result<(), String> {
    let mut command = if cfg!(target_os = "windows") {
        Command::new("mpv")
    } else {
        Command::new("mpv")
    };
    
    command.arg(url);
    
    if let Some(ua) = user_agent {
        command.arg("--user-agent=".to_string() + &ua);
    }
    
    if let Some(ref_url) = referer {
        command.arg("--referrer=".to_string() + &ref_url);
    }
    
    if let Some(origin_url) = origin {
        command.arg("--http-header-fields=".to_string() + "Origin: " + &origin_url);
    }
    
    command.arg("--title=".to_string() + &title);
    
    let _ = command.spawn().map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub fn open_in_vlc(
    url: String,
    title: String,
    user_agent: Option<String>,
    referer: Option<String>,
    origin: Option<String>,
    _content_info: Option<serde_json::Value>,
    _start_time: Option<i64>,
) -> Result<(), String> {
    let mut command = if cfg!(target_os = "windows") {
        Command::new("vlc")
    } else {
        Command::new("vlc")
    };
    
    command.arg(url);
    
    if let Some(ua) = user_agent {
        command.arg("--http-user-agent=".to_string() + &ua);
    }
    
    if let Some(ref_url) = referer {
        command.arg("--http-referrer=".to_string() + &ref_url);
    }
    
    if let Some(origin_url) = origin {
        command.arg("--http-extra-header=".to_string() + "Origin: " + &origin_url);
    }
    
    command.arg("--title=".to_string() + &title);
    
    let _ = command.spawn().map_err(|e| e.to_string())?;
    
    Ok(())
}

// EPG operations
#[tauri::command]
pub async fn fetch_epg(urls: Vec<String>) -> Result<serde_json::Value, String> {
    // This would be implemented with proper EPG parsing
    // For now, return a simple success response
    Ok(serde_json::json!({
        "success": true,
        "message": "EPG fetch would be implemented here"
    }))
}

#[tauri::command]
pub async fn get_channel_programs(channel_id: String) -> Result<serde_json::Value, String> {
    // This would query the EPG database
    Ok(serde_json::json!([]))
}

#[tauri::command]
pub async fn get_epg_channels() -> Result<serde_json::Value, String> {
    // This would query the EPG channels
    Ok(serde_json::json!([]))
}

#[tauri::command]
pub async fn get_epg_channels_by_range(skip: i64, limit: i64) -> Result<serde_json::Value, String> {
    // This would query EPG channels with pagination
    Ok(serde_json::json!([]))
}

#[tauri::command]
pub async fn force_fetch_epg(url: String) -> Result<serde_json::Value, String> {
    // This would force fetch a specific EPG URL
    Ok(serde_json::json!({
        "success": true,
        "message": "EPG force fetch would be implemented here"
    }))
}

#[tauri::command]
pub async fn clear_epg_data() -> Result<serde_json::Value, String> {
    // This would clear EPG data
    Ok(serde_json::json!({
        "success": true
    }))
}

#[tauri::command]
pub async fn search_epg_programs(search_term: String, limit: Option<i64>) -> Result<Vec<serde_json::Value>, String> {
    // This would search EPG programs
    Ok(Vec::new())
}

#[tauri::command]
pub async fn check_epg_freshness(urls: Vec<String>, max_age_hours: Option<i64>) -> Result<serde_json::Value, String> {
    // This would check EPG freshness
    Ok(serde_json::json!({
        "staleUrls": Vec::<String>::new(),
        "freshUrls": urls
    }))
}

// Settings operations
#[tauri::command]
pub async fn update_settings(settings: serde_json::Value) -> Result<(), String> {
    // This would update app settings
    Ok(())
}

#[tauri::command]
pub async fn get_ai_settings() -> Result<serde_json::Value, String> {
    // This would get AI settings
    Ok(serde_json::json!({
        "aiProvider": "",
        "aiModelName": "",
        "aiApiKey": ""
    }))
}

#[tauri::command]
pub async fn set_mpv_player_path(path: String) -> Result<(), String> {
    // This would set MPV player path
    Ok(())
}

#[tauri::command]
pub async fn set_vlc_player_path(path: String) -> Result<(), String> {
    // This would set VLC player path
    Ok(())
}

// Xtream operations
#[tauri::command]
pub async fn xtream_request(payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let url = payload.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let params = payload.get("params").and_then(|v| v.as_object()).cloned();
    
    if url.is_empty() {
        return Err("URL is required".to_string());
    }
    
    let client = get_http_client();
    
    // Build query parameters
    let mut query_params = Vec::new();
    if let Some(params_obj) = params {
        for (key, value) in params_obj {
            if let Some(val_str) = value.as_str() {
                query_params.push((key.clone(), val_str.to_string()));
            }
        }
    }
    
    // Make the request
    let response = client
        .get(&url)
        .query(&query_params)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let status = response.status();
    let response_text = response.text().await.map_err(|e| e.to_string())?;
    
    if !status.is_success() {
        return Err(format!("HTTP error: {} - {}", status, response_text));
    }
    
    // Parse the response
    let json_response: serde_json::Value = serde_json::from_str(&response_text)
        .map_err(|e| format!("Failed to parse response: {} - {}", e, response_text))?;
    
    let action = params.and_then(|p| p.get("action")).and_then(|v| v.as_str()).unwrap_or("").to_string();
    
    Ok(serde_json::json!({
        "payload": json_response,
        "action": action
    }))
}

// Stalker operations
#[tauri::command]
pub async fn stalker_request(payload: serde_json::Value) -> Result<serde_json::Value, String> {
    let url = payload.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let mac_address = payload.get("macAddress").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let params = payload.get("params").and_then(|v| v.as_object()).cloned();
    let token = payload.get("token").and_then(|v| v.as_str());
    
    if url.is_empty() {
        return Err("URL is required".to_string());
    }
    
    let client = get_http_client();
    
    // Build query parameters
    let mut query_params = Vec::new();
    if let Some(params_obj) = params {
        for (key, value) in params_obj {
            if let Some(val_str) = value.as_str() {
                query_params.push((key.clone(), val_str.to_string()));
            }
        }
    }
    
    // Add mac address as cookie
    let cookie = format!("mac={}", mac_address);
    
    // Make the request
    let response = client
        .get(&url)
        .query(&query_params)
        .header("Cookie", cookie)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    
    let status = response.status();
    let response_text = response.text().await.map_err(|e| e.to_string())?;
    
    if !status.is_success() {
        return Err(format!("HTTP error: {} - {}", status, response_text));
    }
    
    // Parse the response
    let json_response: serde_json::Value = serde_json::from_str(&response_text)
        .map_err(|e| format!("Failed to parse response: {} - {}", e, response_text))?;
    
    Ok(json_response)
}

// Playlist operations
#[tauri::command]
pub async fn fetch_playlist_by_url(url: String, title: Option<String>) -> Result<serde_json::Value, String> {
    // This would fetch and parse an M3U playlist
    // For now, return a simple response
    Ok(serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": title.unwrap_or("New Playlist".to_string()),
        "url": url,
        "type": "m3u-url",
        "date_created": chrono::Utc::now().to_rfc3339(),
    }))
}

#[tauri::command]
pub async fn update_playlist_from_file_path(file_path: String, title: String) -> Result<serde_json::Value, String> {
    // This would update a playlist from a file
    Ok(serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": title,
        "filePath": file_path,
        "type": "m3u-file",
        "date_created": chrono::Utc::now().to_rfc3339(),
    }))
}

#[tauri::command]
pub async fn open_playlist_from_file() -> Result<serde_json::Value, String> {
    use tauri::api::dialog::FileDialogBuilder;
    
    if let Some(path) = FileDialogBuilder::new()
        .set_title("Open Playlist File")
        .add_filter("M3U Files", &["m3u", "m3u8"])
        .add_filter("All Files", &["*"])
        .pick_file().await {
        
        let file_path = path.to_string_lossy().into_owned();
        
        // Parse the playlist file
        let content = std::fs::read_to_string(&file_path)
            .map_err(|e| e.to_string())?;
        
        Ok(serde_json::json!({
            "id": uuid::Uuid::new_v4().to_string(),
            "name": path.file_name().unwrap().to_string_lossy().into_owned(),
            "filePath": file_path,
            "type": "m3u-file",
            "date_created": chrono::Utc::now().to_rfc3339(),
        }))
    } else {
        Err("No file selected".to_string())
    }
}

#[tauri::command]
pub async fn auto_update_playlists(playlists: Vec<serde_json::Value>) -> Result<Vec<serde_json::Value>, String> {
    // This would auto-update playlists
    // For now, just return the same playlists
    Ok(playlists)
}

// System operations
#[tauri::command]
pub async fn get_local_ip_addresses() -> Result<Vec<String>, String> {
    use std::net::{IpAddr, Ipv4Addr};
    
    let mut ips = Vec::new();
    
    // This is a simplified version - in a real app, you'd enumerate network interfaces
    if let Ok(localhost) = std::net::IpAddr::from(Ipv4Addr::new(127, 0, 0, 1)) {
        ips.push(localhost.to_string());
    }
    
    Ok(ips)
}