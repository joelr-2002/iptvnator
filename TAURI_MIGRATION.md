# IPTVnator Tauri Migration Guide

This guide documents the migration from Electron to Tauri v2 for the IPTVnator application.

## Overview

The migration to Tauri v2 provides several benefits:
- **Smaller bundle size**: Tauri apps are significantly smaller than Electron apps
- **Better performance**: Rust backend is more efficient than Node.js
- **Improved security**: Tauri has a more secure architecture
- **Native look and feel**: Better integration with operating systems

## Migration Status

This migration implements the core infrastructure for Tauri support:

### ✅ Completed
- **Tauri Infrastructure**: Basic Tauri setup with Rust backend
- **Database Layer**: rusqlite implementation replacing better-sqlite3/Drizzle
- **Tauri Commands**: All major IPC handlers converted to Tauri commands
- **Angular Service**: TauriService replacing ElectronService
- **Xtream Data Source**: TauriXtreamDataSource for database operations
- **Environment Detection**: Updated DataFactory to detect Tauri environment
- **Build Configuration**: Updated Nx and package.json for Tauri builds

### 🚧 In Progress
- **EPG Parsing**: Worker-based EPG parsing needs to be implemented in Rust
- **Download Manager**: File download functionality needs Rust implementation
- **External Players**: MPV/VLC integration testing and refinement
- **Performance Optimization**: Database query optimization

### 📋 TODO
- **Testing**: Comprehensive testing of all Tauri commands
- **Error Handling**: Improve error handling and user feedback
- **Documentation**: Complete API documentation for Tauri commands
- **CI/CD Integration**: Add Tauri build to CI pipeline
- **Installer Configuration**: Package configuration for different platforms

## Architecture Changes

### Backend Changes

**Electron → Tauri:**
- `electron-backend/` → `src-tauri/`
- `better-sqlite3` → `rusqlite`
- `Drizzle ORM` → Direct SQL with rusqlite
- `IPC handlers` → Tauri commands

### Frontend Changes

**Service Layer:**
- Added `TauriService` alongside `ElectronService` and `PwaService`
- Updated `DataFactory()` to detect Tauri environment
- Added `TauriXtreamDataSource` for database operations

**Type Definitions:**
- Extended `global.d.ts` with Tauri API interface
- Maintained backward compatibility with Electron types

## Build and Development

### Prerequisites

1. **Rust Toolchain**: Install from [https://www.rust-lang.org/](https://www.rust-lang.org/)
2. **Tauri CLI**: `npm install --save-dev @tauri-apps/cli`
3. **Dependencies**: `cd src-tauri && cargo generate-lockfile`

### Development

```bash
# Start Angular dev server (Tauri will connect to this)
npm run serve:tauri

# In another terminal, start Tauri dev mode
cd src-tauri && cargo tauri dev
```

### Production Build

```bash
# Build Angular app for Tauri
npm run build:tauri

# Build Tauri application
cd src-tauri && cargo tauri build
```

### Package for Distribution

```bash
cd src-tauri && cargo tauri bundle
```

## Database Migration

The database schema has been migrated from Drizzle ORM to direct SQL with rusqlite:

### Schema Changes

- **Table Structure**: Identical schema maintained for compatibility
- **Indexes**: All indexes preserved for performance
- **Foreign Keys**: Enabled with `PRAGMA foreign_keys = ON`
- **Data Types**: Mapped from Drizzle to rusqlite types

### Data Migration

Existing Electron users can migrate their data:

1. **Export from Electron**: Use the export functionality in Electron version
2. **Import to Tauri**: Use the import functionality in Tauri version
3. **Database Location**: `~/.iptvnator/databases/iptvnator.db` (same as Electron)

## Command Reference

### Database Operations

```typescript
// Playlist operations
dbCreatePlaylist, dbGetPlaylist, dbUpdatePlaylist, dbDeletePlaylist

// Category operations
dbSaveCategories, dbGetCategories

// Content operations
dbSaveContent, dbGetContent

// Favorites
dbAddFavorite, dbRemoveFavorite, dbIsFavorite, dbGetFavorites

// Recently Viewed
dbAddRecentItem, dbGetRecentItems, dbClearPlaylistRecentItems

// Playback Positions
dbSavePlaybackPosition, dbGetPlaybackPosition

// Downloads
dbDownloadsStart, dbDownloadsGetList
```

### File Operations

```typescript
saveFileDialog, writeFile, selectFolderDialog
```

### Network Operations

```typescript
setUserAgent
```

### Player Operations

```typescript
openInMpv, openInVlc
```

### EPG Operations

```typescript
fetchEpg, getChannelPrograms, getEpgChannels, getEpgChannelsByRange
forceFetchEpg, clearEpgData, searchEpgPrograms, checkEpgFreshness
```

### Settings Operations

```typescript
updateSettings, getAiSettings, setMpvPlayerPath, setVlcPlayerPath
```

### Xtream/Stalker Operations

```typescript
xtreamRequest, stalkerRequest
```

### Playlist Operations

```typescript
fetchPlaylistByUrl, updatePlaylistFromFilePath, openPlaylistFromFile
autoUpdatePlaylists
```

### System Operations

```typescript
getLocalIpAddresses, getAppVersion, getPlatform
```

## Testing

### Unit Tests

Run Angular tests as usual:
```bash
npm run test:frontend
```

### Integration Tests

Test Tauri commands by running the dev server and calling commands from the Angular app.

### E2E Tests

Update Playwright tests to work with Tauri:
```bash
nx e2e web-e2e
```

## Known Issues and Limitations

1. **EPG Parsing**: Worker-based EPG parsing not yet implemented in Rust
2. **Download Manager**: File download functionality needs complete Rust implementation
3. **External Players**: MPV/VLC path configuration needs testing on all platforms
4. **Performance**: Some database queries may need optimization
5. **Error Handling**: Some error cases may not be properly handled yet

## Migration Checklist for Developers

1. **Update Imports**: Replace `window.electron` with `window.tauri` in new code
2. **Test Commands**: Verify all Tauri commands work as expected
3. **Update Documentation**: Review and update any Electron-specific documentation
4. **Performance Testing**: Benchmark Tauri vs Electron performance
5. **User Testing**: Get feedback from users on the Tauri version

## Rollback Plan

If issues are encountered, users can continue using the Electron version:
```bash
npm run serve:backend  # Electron development
npm run make:app      # Electron production build
```

## Future Enhancements

1. **Mobile Support**: Explore Tauri mobile when it becomes stable
2. **WebAssembly**: Consider WASM for performance-critical operations
3. **Advanced Caching**: Implement more sophisticated caching strategies
4. **Offline Support**: Enhance offline capabilities
5. **Plugin System**: Explore Tauri plugin ecosystem

## Support

For issues with the Tauri migration:
- Check Tauri documentation: [https://tauri.app/](https://tauri.app/)
- Review Rust documentation: [https://www.rust-lang.org/](https://www.rust-lang.org/)
- Consult the IPTVnator migration guide

## License

This migration maintains the original MIT license of IPTVnator.