use super::share::{NetworkShare, Reconnect, Reconnector};
use super::status::{SyncState, SyncStatus};
use super::status_listener::SyncManagerListener;
use super::task_slot::SyncTaskSlot;
use crate::auth::AuthManager;
use crate::config::Config;
use crate::error::{Result, SyncError};
use cooklang_sync_client::errors::SyncError as ClientError;
use cooklang_sync_client::{extract_uid_from_jwt, SyncContext};
use log::{debug, error, info, warn};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};
use tokio::time::{interval, Duration, MissedTickBehavior};

/// How long `stop()` waits for the sync task before giving up. Used on quit,
/// where the process exits shortly afterwards anyway. Anything that starts a
/// new task goes through `SyncTaskSlot`, which always joins fully.
const STOP_GRACE: Duration = Duration::from_millis(1000);

/// Shown in the tray while the recipes folder can't be read.
const FOLDER_UNAVAILABLE: &str = "Recipes folder not found — waiting for it";
/// Shown instead when the share it is on can't be connected without the user.
const SHARE_NEEDS_PASSWORD: &str = "Open the recipes share in Finder and save its password";
/// Shown in the tray while all synced files are gone from the recipes folder.
const FOLDER_EMPTIED: &str = "Recipes folder is empty — sync is on hold";
/// How often to look whether an emptied recipes folder has files again.
const FOLDER_EMPTIED_RETRY: Duration = Duration::from_secs(60);

pub struct SyncManager {
    auth: Arc<AuthManager>,
    config: Arc<Config>,
    state: Arc<Mutex<SyncState>>,
    /// The single background sync task. Never two at once: the sync client
    /// keys its registry by path relative to the recipes folder, and two
    /// clients with different folders sharing that registry corrupt the
    /// namespace (issue #104).
    tasks: SyncTaskSlot,
    retry_policy: RetryPolicy,
}

#[derive(Clone)]
struct RetryPolicy {
    max_retries: usize,
    base_delay: Duration,
    max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 5,
            base_delay: Duration::from_secs(5),
            max_delay: Duration::from_secs(300),
        }
    }
}

impl RetryPolicy {
    fn calculate_delay(&self, attempt: usize) -> Duration {
        let delay_secs = self.base_delay.as_secs() * 2_u64.pow(attempt as u32);
        let delay = Duration::from_secs(delay_secs);
        std::cmp::min(delay, self.max_delay)
    }
}

impl SyncManager {
    pub fn new(auth: Arc<AuthManager>, config: Arc<Config>) -> Self {
        SyncManager {
            auth,
            config,
            state: Arc::new(Mutex::new(SyncState::default())),
            tasks: SyncTaskSlot::new(),
            retry_policy: RetryPolicy::default(),
        }
    }

    pub fn state(&self) -> Arc<Mutex<SyncState>> {
        Arc::clone(&self.state)
    }

    /// Starts the background sync task for the configured recipes folder.
    /// If a task is already running it is cancelled and fully joined first,
    /// so callers never end up with two clients on the same registry.
    pub async fn start(&self) -> Result<()> {
        // Check authentication
        if !self.auth.is_authenticated() {
            return Err(SyncError::AuthenticationRequired);
        }

        // Check if recipes directory is set
        let recipes_dir = self.config.settings().lock().unwrap().recipes_dir.clone();
        if recipes_dir.is_none() {
            return Err(SyncError::InvalidConfiguration(
                "Recipes directory not configured".to_string(),
            ));
        }

        // Create sync context with listener for status callbacks
        let sync_context = SyncContext::new();
        let listener = Arc::new(SyncManagerListener::new(Arc::clone(&self.state)));
        sync_context.set_listener(listener);

        // Start sync loop
        let state = Arc::clone(&self.state);
        let auth = Arc::clone(&self.auth);
        let config = Arc::clone(&self.config);
        let recipes_dir = recipes_dir.unwrap();
        let retry_policy = self.retry_policy.clone();

        // Get cancellation token from context
        let token = sync_context.token();
        let task_context = Arc::clone(&sync_context);
        let db_path = config.paths().database_file.clone();
        let registry_dir = recipes_dir.clone();

        let sync_loop = async move {
            let interval_secs = config.settings().lock().unwrap().sync_interval_secs;
            let mut interval = interval(Duration::from_secs(interval_secs));
            // A client runs for hours; don't make up for the ticks it missed.
            interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut waiting_for_folder = false;
            let mut reconnector = Reconnector::default();
            let mut last_success = std::time::Instant::now();
            let mut consecutive_failures = 0;

            // Run first sync immediately instead of waiting for the interval
            let mut first_sync = true;

            loop {
                // Check cancellation before each iteration
                if token.is_cancelled() {
                    info!("Sync loop cancelled");
                    break;
                }

                // For first sync, skip the interval tick and run immediately
                if !first_sync {
                    tokio::select! {
                        _ = interval.tick() => {},
                        _ = token.cancelled() => {
                            info!("Sync manager shutting down");
                            break;
                        }
                    }
                }
                first_sync = false;

                // Check if we should sync
                let should_sync = {
                    let st = state.lock().unwrap();
                    st.status != SyncStatus::Paused && auth.is_authenticated()
                };

                if !should_sync {
                    continue;
                }

                // Reset consecutive failures if enough time has passed since last success
                // This handles the case where system woke from sleep or network recovered
                let time_since_success = std::time::Instant::now().duration_since(last_success);
                if time_since_success > retry_policy.max_delay * 2 && consecutive_failures > 0 {
                    info!("Resetting retry counter after extended idle period ({:?} since last success)", time_since_success);
                    consecutive_failures = 0;
                    // Clear error state to allow retry
                    state.lock().unwrap().clear_error();
                }

                // Retry loop for sync attempts
                let mut retry_attempt = 0;
                loop {
                    // Check cancellation before retry
                    if token.is_cancelled() {
                        info!("Sync cancelled during retry");
                        break;
                    }

                    // A share may be mounted at any time: look again at every
                    // tick, and log it once.
                    if let Err(e) = check_recipes_dir(&recipes_dir) {
                        if !waiting_for_folder {
                            warn!("{e}. Sync starts when it is back.");
                            waiting_for_folder = true;
                        }
                        let message = reconnect_share(&mut reconnector, &config, &recipes_dir);
                        let mut state = state.lock().unwrap();
                        if message == SHARE_NEEDS_PASSWORD
                            && state.error_message.as_deref() != Some(message)
                        {
                            warn!(
                                "Can't connect the network share: no saved password, or it \
                                 was refused. Open the share in Finder and save the password."
                            );
                        }
                        state.set_error(message.to_string());
                        break;
                    }
                    reconnector.seen(Instant::now(), SystemTime::now());
                    remember_share(&config, &recipes_dir);
                    if waiting_for_folder {
                        info!("Recipes folder is available again");
                        waiting_for_folder = false;
                    }

                    // Perform sync with cancellation support
                    let sync_result = perform_sync_with_context(
                        &auth,
                        &config,
                        &recipes_dir,
                        Arc::clone(&sync_context),
                    )
                    .await;

                    match sync_result {
                        Ok(()) => {
                            debug!("Sync completed successfully");
                            // Success - reset counters and update last success time
                            last_success = std::time::Instant::now();
                            consecutive_failures = 0;
                            break;
                        }
                        Err(e) => {
                            error!("Sync failed: {e}");

                            // The next round finds out whether it is back.
                            if matches!(e, SyncError::FolderUnavailable(_)) {
                                break;
                            }

                            if matches!(e, SyncError::FolderEmptied(_)) {
                                warn!(
                                    "Nothing was deleted from cook.md. If a share or drive is \
                                     not connected, connect it. If you deleted all recipes, \
                                     add a file or a folder for that to sync."
                                );
                                state.lock().unwrap().set_error(FOLDER_EMPTIED.to_string());
                                tokio::select! {
                                    _ = tokio::time::sleep(FOLDER_EMPTIED_RETRY) => {},
                                    _ = token.cancelled() => {},
                                }
                                break;
                            }

                            // Check if error is retriable
                            let is_retriable =
                                matches!(e, SyncError::Network(_) | SyncError::Other(_));

                            if !is_retriable {
                                // Non-retriable error - update state and break
                                let mut notify_needs_plan = false;
                                {
                                    let mut st = state.lock().unwrap();
                                    match e {
                                        SyncError::AuthenticationRequired => {
                                            st.set_error("Authentication required".to_string());
                                            // Clear session
                                            let _ = auth.logout();
                                        }
                                        SyncError::PaymentRequired => {
                                            // Only fire the notification once per needs-plan
                                            // episode. This must be tracked by a dedicated flag
                                            // rather than comparing `st.status` to `NeedsPlan`:
                                            // run_async calls on_status_changed(Syncing) (->
                                            // set_syncing()) at the start of every poll, which
                                            // would overwrite NeedsPlan before this check runs
                                            // and make it re-fire on every poll.
                                            notify_needs_plan = st.should_notify_needs_plan();
                                            st.set_needs_plan(
                                                super::error_display::humanize_error(
                                                    &e.to_string(),
                                                ),
                                            );
                                            if notify_needs_plan {
                                                st.mark_needs_plan_notified();
                                            }
                                        }
                                        _ => st.set_error(super::error_display::humanize_error(
                                            &e.to_string(),
                                        )),
                                    }
                                }

                                if notify_needs_plan {
                                    let _ = crate::notifications::show_notification(
                                        "Cook Sync",
                                        "Sync needs a Cook Basic or Pro plan — your files are untouched.",
                                    );
                                }

                                consecutive_failures += 1;
                                break;
                            }

                            // Check if we should retry
                            if retry_attempt >= retry_policy.max_retries {
                                error!("Sync failed after {} retries: {}", retry_attempt, e);
                                state.lock().unwrap().set_error(format!(
                                    "Sync failed after {} retries",
                                    retry_attempt
                                ));
                                consecutive_failures += 1;
                                break;
                            }

                            // Calculate backoff delay
                            let delay = retry_policy.calculate_delay(retry_attempt);
                            warn!(
                                "Sync failed (attempt {}/{}), retrying in {:?}: {}",
                                retry_attempt + 1,
                                retry_policy.max_retries,
                                delay,
                                e
                            );

                            retry_attempt += 1;

                            // Wait with cancellation check
                            tokio::select! {
                                _ = tokio::time::sleep(delay) => {},
                                _ = token.cancelled() => {
                                    info!("Retry cancelled during backoff");
                                    break;
                                }
                            }
                        }
                    }
                }
            }
        };

        // The closure runs only after any previous task has been fully
        // joined, so the registry is never touched while a client uses it.
        self.tasks
            .replace(task_context, || {
                prepare_registry_for_dir(&db_path, &registry_dir)?;
                Ok::<_, SyncError>(tokio::spawn(sync_loop))
            })
            .await?;

        Ok(())
    }

    /// Switches syncing to a different recipes folder: saves the setting and
    /// restarts the sync task. The restart stops and fully joins the running
    /// client before the new one starts, and `start()` resets the local
    /// registry when it was built for a different folder.
    pub async fn change_recipes_dir(&self, new_dir: PathBuf) -> Result<()> {
        info!("Changing recipes folder to {}", new_dir.display());

        self.config.update_settings(|s| {
            s.recipes_dir = Some(new_dir);
        })?;

        if !self.auth.is_authenticated() {
            info!("Recipes folder saved; sync will start after login");
            return Ok(());
        }

        self.start().await
    }

    pub fn pause(&self) {
        self.state.lock().unwrap().status = SyncStatus::Paused;
    }

    pub fn resume(&self) {
        let mut state = self.state.lock().unwrap();
        if state.status == SyncStatus::Paused || state.status == SyncStatus::Error {
            state.status = SyncStatus::Idle;
            state.error_message = None;
        }
    }

    /// Cancels the sync task and waits briefly for it to finish. Meant for
    /// shutdown and logout; a task that needs longer keeps running in the
    /// background and is joined by the next `start()`.
    pub async fn stop(&self) -> Result<()> {
        info!("Stopping sync manager");
        self.tasks.stop(STOP_GRACE).await;
        self.state.lock().unwrap().status = SyncStatus::Idle;
        info!("Sync manager stopped");
        Ok(())
    }
}

fn same_directory(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Sidecar file recording which recipes folder the registry was built for.
fn registry_dir_marker(db_path: &Path) -> PathBuf {
    let db_name = db_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    db_path.with_file_name(format!("{db_name}.recipes-dir"))
}

/// Makes sure the local registry belongs to `recipes_dir`.
///
/// The sync client stores paths relative to the recipes folder. A registry
/// built for another folder would be re-interpreted against the new one:
/// every file looks new (uploaded under a spurious prefix) and every record
/// looks deleted (tombstoned on cook.md). Resetting instead makes the new
/// folder behave like a fresh device: cook.md is downloaded into it and
/// local files not yet on cook.md are uploaded.
///
/// A registry without a marker (created by an older version) is trusted
/// and the marker is written for it.
fn prepare_registry_for_dir(db_path: &Path, recipes_dir: &Path) -> Result<()> {
    let marker = registry_dir_marker(db_path);

    match std::fs::read_to_string(&marker) {
        Ok(previous) => {
            let previous = PathBuf::from(previous.trim());
            if !same_directory(&previous, recipes_dir) {
                info!(
                    "Recipes folder changed from {} to {}, resetting local sync registry",
                    previous.display(),
                    recipes_dir.display()
                );
                remove_registry_files(db_path)?;
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }

    std::fs::write(&marker, recipes_dir.display().to_string())?;
    Ok(())
}

/// Deletes the sync client's registry database together with any SQLite
/// sidecar files, so the next client start begins from an empty registry.
pub(crate) fn remove_registry_files(db_path: &Path) -> std::io::Result<()> {
    let db_name = db_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    for suffix in ["", "-journal", "-wal", "-shm"] {
        let path = db_path.with_file_name(format!("{db_name}{suffix}"));
        match std::fs::remove_file(&path) {
            Ok(()) => debug!("Removed {}", path.display()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

fn check_recipes_dir(recipes_dir: &Path) -> Result<()> {
    std::fs::read_dir(recipes_dir)
        .map(|_| ())
        .map_err(|e| SyncError::FolderUnavailable(format!("{}: {e}", recipes_dir.display())))
}

/// Saves the address of the share the folder is on, to connect it later.
fn remember_share(config: &Config, recipes_dir: &Path) {
    let share = NetworkShare::of(recipes_dir);
    if config.settings().lock().unwrap().recipes_share == share {
        return;
    }
    if let Err(e) = config.update_settings(|s| s.recipes_share = share) {
        warn!("Can't save the address of the recipes share: {e}");
    }
}

/// Tries to connect the share a missing recipes folder is on. Returns the
/// message for the tray.
fn reconnect_share(
    reconnector: &mut Reconnector,
    config: &Config,
    recipes_dir: &Path,
) -> &'static str {
    let share = config.settings().lock().unwrap().recipes_share.clone();
    // If the mount point exists, the share is connected and only the folder is
    // missing, or something else is in the way.
    let Some(share) = share.filter(|s| s.holds(recipes_dir) && !s.mount_point.exists()) else {
        return FOLDER_UNAVAILABLE;
    };
    match reconnector.poll(Instant::now(), SystemTime::now(), || share.mount()) {
        Reconnect::Waiting => {}
        Reconnect::Started => info!("Connecting the network share of the recipes folder"),
        Reconnect::Connected => info!("The network share is connected"),
        Reconnect::Failed(reason) => warn!("Can't connect the network share: {reason}"),
        Reconnect::NeedsPassword => return SHARE_NEEDS_PASSWORD,
    }
    FOLDER_UNAVAILABLE
}

fn from_client_error(e: ClientError, recipes_dir: &Path) -> SyncError {
    match e {
        ClientError::Unauthorized => SyncError::AuthenticationRequired,
        ClientError::PaymentRequired => SyncError::PaymentRequired,
        ClientError::ConnectionInitError(err) => {
            SyncError::Other(format!("Connection error: {err}"))
        }
        // About the folder itself, not a file in it: it can't be read, or the
        // client found nothing in it.
        ClientError::IoError { path, source } if Path::new(&path) == recipes_dir => {
            match check_recipes_dir(recipes_dir) {
                Err(unavailable) => unavailable,
                Ok(()) => SyncError::FolderEmptied(format!("{path}: {source}")),
            }
        }
        _ => SyncError::Other(format!("Sync failed: {e:?}")),
    }
}

async fn perform_sync_with_context(
    auth: &AuthManager,
    config: &Config,
    recipes_dir: &Path,
    context: Arc<cooklang_sync_client::SyncContext>,
) -> Result<()> {
    // Get current session
    let session = auth
        .get_session()
        .ok_or(SyncError::AuthenticationRequired)?;

    let namespace_id = extract_uid_from_jwt(&session.jwt);

    // Get config settings
    let sync_endpoint = crate::config::settings::Settings::get_sync_endpoint();

    // Get the db path
    let db_path = config.paths().database_file.clone();

    // Perform full sync (upload and download)
    info!("Starting sync for directory: {}", recipes_dir.display());

    let recipes_dir_str = recipes_dir.to_string_lossy().to_string();
    let db_path_str = db_path.to_string_lossy().to_string();

    cooklang_sync_client::run_async(
        context,
        &recipes_dir_str,
        &db_path_str,
        &sync_endpoint,
        &session.jwt,
        namespace_id,
        false, // both download and upload
    )
    .await
    .map_err(|e| from_client_error(e, recipes_dir))?;

    info!("Sync completed successfully");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_policy_delay_calculation() {
        let policy = RetryPolicy::default();

        // Test exponential backoff
        assert_eq!(policy.calculate_delay(0), Duration::from_secs(5));
        assert_eq!(policy.calculate_delay(1), Duration::from_secs(10));
        assert_eq!(policy.calculate_delay(2), Duration::from_secs(20));
        assert_eq!(policy.calculate_delay(3), Duration::from_secs(40));

        // Test max delay cap
        assert!(policy.calculate_delay(10) <= policy.max_delay);
    }

    fn io_error(path: &Path, kind: std::io::ErrorKind) -> ClientError {
        ClientError::from_io_error(path, std::io::Error::new(kind, "test"))
    }

    #[test]
    fn the_address_is_forgotten_for_a_local_folder() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::in_dir(dir.path());
        let share = NetworkShare {
            url: "smb://me@nas/media".into(),
            mount_point: "/Volumes/media".into(),
        };
        config
            .update_settings(|s| s.recipes_share = Some(share))
            .unwrap();
        remember_share(&config, dir.path());
        let saved = crate::config::Settings::load(&config.paths().settings_file).unwrap();
        assert_eq!(saved.recipes_share, None);
    }

    #[test]
    fn a_missing_local_folder_connects_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::in_dir(dir.path());
        let share = NetworkShare {
            url: "smb://me@nas/media".into(),
            mount_point: "/Volumes/cook-sync-no-such-share".into(),
        };
        config
            .update_settings(|s| s.recipes_share = Some(share))
            .unwrap();
        let mut reconnector = Reconnector::default();
        let missing = dir.path().join("gone");
        let message = reconnect_share(&mut reconnector, &config, &missing);
        assert_eq!(message, FOLDER_UNAVAILABLE);
        assert!(!reconnector.is_running());
    }

    /// Needs a folder on a connected SMB share, whose password is saved in the
    /// Keychain or which allows guests. The test disconnects the share:
    /// `COOK_SYNC_TEST_SHARE=/Volumes/x/recipes cargo test --lib -- --ignored a_real_share`
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore]
    fn a_real_share_is_connected_again() {
        let recipes = PathBuf::from(std::env::var("COOK_SYNC_TEST_SHARE").unwrap());
        let dir = tempfile::tempdir().unwrap();
        let config = Config::in_dir(dir.path());
        assert!(check_recipes_dir(&recipes).is_ok(), "not connected");
        remember_share(&config, &recipes);
        let share = config.settings().lock().unwrap().recipes_share.clone();
        let share = share.expect("no address found");

        let unmounted = std::process::Command::new("/usr/sbin/diskutil")
            .arg("unmount")
            .arg(&share.mount_point)
            .status()
            .unwrap();
        assert!(unmounted.success());
        assert!(check_recipes_dir(&recipes).is_err(), "still connected");

        let mut reconnector = Reconnector::default();
        let start = Instant::now();
        while check_recipes_dir(&recipes).is_err() {
            assert!(start.elapsed() < Duration::from_secs(30), "gave up");
            let message = reconnect_share(&mut reconnector, &config, &recipes);
            assert_eq!(message, FOLDER_UNAVAILABLE);
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    #[test]
    fn a_missing_recipes_folder_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        assert!(check_recipes_dir(dir.path()).is_ok());

        let missing = dir.path().join("share");
        let err = check_recipes_dir(&missing).unwrap_err();
        assert!(matches!(err, SyncError::FolderUnavailable(_)), "{err:?}");
        assert!(err.to_string().contains("share"), "{err}");
    }

    #[test]
    fn a_folder_lost_while_syncing_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("share");
        let err = from_client_error(io_error(&missing, std::io::ErrorKind::NotFound), &missing);
        assert!(matches!(err, SyncError::FolderUnavailable(_)), "{err:?}");
    }

    #[test]
    fn a_folder_that_lost_its_files_is_emptied() {
        // What the client reports for a mountpoint with nothing mounted.
        let dir = tempfile::tempdir().unwrap();
        let err = from_client_error(
            io_error(dir.path(), std::io::ErrorKind::NotFound),
            dir.path(),
        );
        assert!(matches!(err, SyncError::FolderEmptied(_)), "{err:?}");
    }

    #[test]
    fn an_error_about_one_file_is_not_about_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.cook");
        let err = from_client_error(io_error(&file, std::io::ErrorKind::NotFound), dir.path());
        assert!(matches!(err, SyncError::Other(_)), "{err:?}");
    }

    #[test]
    fn prepare_registry_keeps_db_and_records_dir_when_no_marker_exists() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("sync.db");
        std::fs::write(&db, b"records").unwrap();
        let recipes = dir.path().join("Recipes");
        std::fs::create_dir(&recipes).unwrap();

        prepare_registry_for_dir(&db, &recipes).unwrap();

        assert!(
            db.exists(),
            "an existing registry without a marker is trusted"
        );
        assert_eq!(
            std::fs::read_to_string(registry_dir_marker(&db)).unwrap(),
            recipes.display().to_string()
        );
    }

    #[test]
    fn prepare_registry_keeps_db_when_marker_matches_dir() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("sync.db");
        std::fs::write(&db, b"records").unwrap();
        let recipes = dir.path().join("Recipes");
        std::fs::create_dir(&recipes).unwrap();
        std::fs::write(registry_dir_marker(&db), recipes.display().to_string()).unwrap();

        prepare_registry_for_dir(&db, &recipes).unwrap();

        assert!(db.exists());
    }

    #[test]
    fn prepare_registry_resets_db_when_marker_points_to_other_dir() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("sync.db");
        std::fs::write(&db, b"records").unwrap();
        std::fs::write(dir.path().join("sync.db-wal"), b"wal").unwrap();
        let old = dir.path().join("CookRecipes").join("Recipes");
        let new = dir.path().join("CookRecipes");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(registry_dir_marker(&db), old.display().to_string()).unwrap();

        prepare_registry_for_dir(&db, &new).unwrap();

        assert!(
            !db.exists(),
            "registry built for another folder must be reset"
        );
        assert!(!dir.path().join("sync.db-wal").exists());
        assert_eq!(
            std::fs::read_to_string(registry_dir_marker(&db)).unwrap(),
            new.display().to_string()
        );
    }

    #[test]
    fn remove_registry_files_deletes_db_and_sqlite_sidecars() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("sync.db");
        for name in ["sync.db", "sync.db-journal", "sync.db-wal", "sync.db-shm"] {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        // Unrelated files in the data dir must survive.
        std::fs::write(dir.path().join("updates.json"), b"{}").unwrap();

        remove_registry_files(&db).unwrap();

        for name in ["sync.db", "sync.db-journal", "sync.db-wal", "sync.db-shm"] {
            assert!(!dir.path().join(name).exists(), "{name} should be removed");
        }
        assert!(dir.path().join("updates.json").exists());
    }

    #[test]
    fn remove_registry_files_is_ok_when_nothing_exists() {
        let dir = tempfile::tempdir().unwrap();
        remove_registry_files(&dir.path().join("sync.db")).unwrap();
    }

    #[tokio::test]
    async fn test_cancellation_token_hierarchy() {
        let context = SyncContext::new();
        let parent_token = context.token();
        let child_token = parent_token.child_token();

        // Cancel parent
        context.cancel();

        // Both should be cancelled
        assert!(parent_token.is_cancelled());
        assert!(child_token.is_cancelled());
    }
}
