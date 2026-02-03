mod database;
mod commands;

use commands::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      // Database operations
      db_create_playlist,
      db_get_playlist,
      db_update_playlist,
      db_delete_playlist,
      db_save_categories,
      db_get_categories,
      db_save_content,
      db_get_content,
      db_add_favorite,
      db_remove_favorite,
      db_is_favorite,
      db_get_favorites,
      db_add_recent_item,
      db_get_recent_items,
      db_clear_playlist_recent_items,
      db_save_playback_position,
      db_get_playback_position,
      db_downloads_start,
      db_downloads_get_list,
      // App operations
      get_app_version,
      get_platform,
      // File operations
      save_file_dialog,
      write_file,
      select_folder_dialog,
      // Network operations
      set_user_agent,
      // Player operations
      open_in_mpv,
      open_in_vlc,
      // EPG operations
      fetch_epg,
      get_channel_programs,
      get_epg_channels,
      get_epg_channels_by_range,
      force_fetch_epg,
      clear_epg_data,
      search_epg_programs,
      check_epg_freshness,
      // Settings operations
      update_settings,
      get_ai_settings,
      set_mpv_player_path,
      set_vlc_player_path,
      // Xtream operations
      xtream_request,
      // Stalker operations
      stalker_request,
      // Playlist operations
      fetch_playlist_by_url,
      update_playlist_from_file_path,
      open_playlist_from_file,
      auto_update_playlists,
      // System operations
      get_local_ip_addresses,
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
