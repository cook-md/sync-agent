//! Reconnects the network share that holds the recipes folder.
//!
//! macOS mounts a share when the user opens it in Finder, not when an app
//! looks for a folder on it. While the share is there its address is saved, so
//! that it can be connected again later. The password stays in the Keychain.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant, SystemTime};

const FIRST_DELAY: Duration = Duration::from_secs(30);
const MAX_DELAY: Duration = Duration::from_secs(300);
/// Differences between the clocks below this are not taken for sleep.
const MIN_SLEEP: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkShare {
    /// E.g. `smb://user@server/media`. Never holds a password.
    pub url: String,
    pub mount_point: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MountError {
    /// No saved password, or the server refused it.
    Password,
    Other(String),
}

pub type MountResult = std::result::Result<(), MountError>;

#[derive(Debug, PartialEq, Eq)]
pub enum Reconnect {
    /// Nothing to do now, or an attempt is still running.
    Waiting,
    Started,
    Connected,
    Failed(String),
    /// Only the user can go on from here.
    NeedsPassword,
}

/// Decides when to connect a missing share again.
pub struct Reconnector {
    seen: Option<(Instant, SystemTime)>,
    running: Option<Receiver<MountResult>>,
    next_attempt: Option<Instant>,
    delay: Duration,
    refused: bool,
}

impl NetworkShare {
    /// The share that `dir` is on, if it can be connected again later.
    pub fn of(dir: &Path) -> Option<Self> {
        netfs::share_of(dir)
    }

    pub fn holds(&self, dir: &Path) -> bool {
        dir.starts_with(&self.mount_point)
    }

    /// Connects the share in a thread of its own: macOS may keep it waiting for
    /// a dialog, which must hold up neither syncing nor quitting.
    pub fn mount(&self) -> Receiver<MountResult> {
        let (tx, rx) = channel();
        let url = self.url.clone();
        std::thread::spawn(move || {
            let _ = tx.send(netfs::mount(&url));
        });
        rx
    }

    /// Reads one entry of the mount table. Only shares in `/Volumes` count,
    /// where macOS puts them again.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    fn from_mount(fs: &str, from: &str, on: &str) -> Option<Self> {
        let mount_point = PathBuf::from(on);
        if fs != "smbfs" || mount_point.parent() != Some(Path::new("/Volumes")) {
            return None;
        }
        let (server, path) = from.strip_prefix("//")?.split_once('/')?;
        let server = match server.rsplit_once('@') {
            Some((login, host)) => {
                let user = login.split(':').next().unwrap_or_default();
                format!("{user}@{host}")
            }
            None => server.to_string(),
        };
        Some(NetworkShare {
            url: format!("smb://{server}/{path}"),
            mount_point,
        })
    }
}

impl Default for Reconnector {
    fn default() -> Self {
        Reconnector {
            seen: None,
            running: None,
            next_attempt: None,
            delay: FIRST_DELAY,
            refused: false,
        }
    }
}

impl Reconnector {
    #[cfg(test)]
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// The folder is there.
    pub fn seen(&mut self, now: Instant, wall: SystemTime) {
        self.seen = Some((now, wall));
        self.next_attempt = None;
        self.delay = FIRST_DELAY;
        self.refused = false;
    }

    /// The folder is missing: starts an attempt with `mount` if it is time for
    /// one, or reports how the last one went.
    pub fn poll(
        &mut self,
        now: Instant,
        wall: SystemTime,
        mount: impl FnOnce() -> Receiver<MountResult>,
    ) -> Reconnect {
        if let Some(running) = &self.running {
            let result = match running.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return Reconnect::Waiting,
                Err(TryRecvError::Disconnected) => {
                    Err(MountError::Other("the attempt was aborted".to_string()))
                }
            };
            self.running = None;
            self.next_attempt = Some(now + self.delay);
            self.delay = (self.delay * 2).min(MAX_DELAY);
            match result {
                Ok(()) => return Reconnect::Connected,
                Err(MountError::Other(reason)) => return Reconnect::Failed(reason),
                Err(MountError::Password) => self.refused = true,
            }
        }

        if self.refused {
            return Reconnect::NeedsPassword;
        }
        if self.was_ejected(now, wall) || self.next_attempt.is_some_and(|at| now < at) {
            return Reconnect::Waiting;
        }
        self.running = Some(mount());
        Reconnect::Started
    }

    /// A share that goes away while the Mac is awake was most likely ejected by
    /// the user. Over sleep, it is the connection that was lost.
    fn was_ejected(&self, now: Instant, wall: SystemTime) -> bool {
        let Some((seen, seen_wall)) = self.seen else {
            return false;
        };
        // `Instant` stands still during sleep on macOS.
        let asleep = wall
            .duration_since(seen_wall)
            .unwrap_or_default()
            .saturating_sub(now.duration_since(seen));
        asleep < MIN_SLEEP
    }
}

#[cfg(target_os = "macos")]
mod netfs {
    use super::{MountError, MountResult, NetworkShare};
    use core_foundation::base::{CFTypeRef, TCFType};
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::CFMutableDictionary;
    use core_foundation::string::{CFString, CFStringRef};
    use core_foundation::url::{CFURLRef, CFURL};
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    #[link(name = "NetFS", kind = "framework")]
    extern "C" {
        fn NetFSMountURLSync(
            url: CFURLRef,
            mount_path: CFURLRef,
            user: CFStringRef,
            password: CFStringRef,
            open_options: *mut c_void,
            mount_options: *mut c_void,
            mount_points: *mut c_void,
        ) -> c_int;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFURLCreateWithString(
            allocator: CFTypeRef,
            url: CFStringRef,
            base: CFURLRef,
        ) -> CFURLRef;
    }

    pub fn share_of(dir: &Path) -> Option<NetworkShare> {
        let path = CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
        // SAFETY: `path` is a C string, and `stat` is only read on success.
        let stat = unsafe {
            if libc::statfs(path.as_ptr(), stat.as_mut_ptr()) != 0 {
                return None;
            }
            stat.assume_init()
        };
        // SAFETY: the kernel terminates these strings.
        let text = |field: &[c_char]| unsafe {
            CStr::from_ptr(field.as_ptr())
                .to_str()
                .ok()
                .map(str::to_owned)
        };
        NetworkShare::from_mount(
            &text(&stat.f_fstypename)?,
            &text(&stat.f_mntfromname)?,
            &text(&stat.f_mntonname)?,
        )
    }

    pub fn mount(url: &str) -> MountResult {
        let mut options = CFMutableDictionary::new();
        // Nobody asked for this, so no login window. The saved password is used.
        options.set(
            CFString::new("UIOption").as_CFType(),
            CFString::new("NoUI").as_CFType(),
        );
        options.set(
            CFString::new("AllowLoopback").as_CFType(),
            CFBoolean::true_value().as_CFType(),
        );
        let text = CFString::new(url);
        // SAFETY: all references outlive the calls, and null is allowed where
        // it is passed.
        let status = unsafe {
            let url = CFURLCreateWithString(
                std::ptr::null(),
                text.as_concrete_TypeRef(),
                std::ptr::null(),
            );
            if url.is_null() {
                return Err(MountError::Other("invalid address".to_string()));
            }
            let url = CFURL::wrap_under_create_rule(url);
            NetFSMountURLSync(
                url.as_concrete_TypeRef(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                options.as_concrete_TypeRef() as *mut c_void,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        from_status(status)
    }

    pub(super) fn from_status(status: c_int) -> MountResult {
        // From NetFS.h: canceled by the user, and problems with the account.
        const ACCOUNT: [c_int; 4] = [-128, -5045, -5046, -5999];
        match status {
            0 => Ok(()),
            libc::EAUTH => Err(MountError::Password),
            s if ACCOUNT.contains(&s) => Err(MountError::Password),
            libc::EEXIST => Err(MountError::Other(
                "it is connected at another place".to_string(),
            )),
            s if s > 0 => Err(MountError::Other(
                std::io::Error::from_raw_os_error(s).to_string(),
            )),
            s => Err(MountError::Other(format!("error {s}"))),
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod netfs {
    use super::{MountError, MountResult, NetworkShare};
    use std::path::Path;

    pub fn share_of(_dir: &Path) -> Option<NetworkShare> {
        None
    }

    pub fn mount(_url: &str) -> MountResult {
        Err(MountError::Other("not supported".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::mpsc::Sender;

    struct Mounts(RefCell<Vec<Sender<MountResult>>>);

    impl Mounts {
        fn new() -> Self {
            Mounts(RefCell::new(Vec::new()))
        }
        fn start(&self) -> Receiver<MountResult> {
            let (tx, rx) = channel();
            self.0.borrow_mut().push(tx);
            rx
        }
        fn count(&self) -> usize {
            self.0.borrow().len()
        }
        fn finish(&self, result: MountResult) {
            self.0.borrow().last().unwrap().send(result).unwrap();
        }
    }

    fn secs(s: u64) -> Duration {
        Duration::from_secs(s)
    }

    #[test]
    fn a_share_missing_from_the_start_is_connected_at_once() {
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (now, wall) = (Instant::now(), SystemTime::now());
        assert_eq!(r.poll(now, wall, || mounts.start()), Reconnect::Started);
        mounts.finish(Ok(()));
        assert_eq!(r.poll(now, wall, || mounts.start()), Reconnect::Connected);
    }

    #[test]
    fn only_one_attempt_runs_at_a_time() {
        // A Keychain dialog can keep an attempt waiting for hours.
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (now, wall) = (Instant::now(), SystemTime::now());
        r.poll(now, wall, || mounts.start());
        let later = secs(7200);
        assert_eq!(
            r.poll(now + later, wall + later, || mounts.start()),
            Reconnect::Waiting
        );
        assert_eq!(mounts.count(), 1);
    }

    #[test]
    fn failed_attempts_get_further_apart() {
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (start, wall) = (Instant::now(), SystemTime::now());
        let mut started = Vec::new();
        for s in 0..1000 {
            if r.poll(start + secs(s), wall + secs(s), || mounts.start()) == Reconnect::Started {
                started.push(s);
                mounts.finish(Err(MountError::Other("down".into())));
            }
        }
        let gaps: Vec<_> = started.windows(2).map(|w| w[1] - w[0]).collect();
        assert_eq!(gaps, [31, 61, 121, 241, 301], "{started:?}");
    }

    #[test]
    fn a_refused_password_is_not_tried_again() {
        // Repeated logins with a wrong password can lock the account.
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (now, wall) = (Instant::now(), SystemTime::now());
        r.poll(now, wall, || mounts.start());
        mounts.finish(Err(MountError::Password));
        for s in [1, 1000, 100_000] {
            assert_eq!(
                r.poll(now + secs(s), wall + secs(s), || mounts.start()),
                Reconnect::NeedsPassword
            );
        }
        assert_eq!(mounts.count(), 1);
    }

    #[test]
    fn an_ejected_share_stays_ejected() {
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (now, wall) = (Instant::now(), SystemTime::now());
        r.seen(now, wall);
        for s in [1, 100, 10_000] {
            assert_eq!(
                r.poll(now + secs(s), wall + secs(s), || mounts.start()),
                Reconnect::Waiting
            );
        }
        assert_eq!(mounts.count(), 0);
    }

    #[test]
    fn a_share_lost_over_sleep_is_connected_again() {
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (now, wall) = (Instant::now(), SystemTime::now());
        r.seen(now, wall);
        // The monotonic clock stands still while the Mac sleeps.
        assert_eq!(
            r.poll(now + secs(20), wall + secs(3600), || mounts.start()),
            Reconnect::Started
        );
    }

    #[test]
    fn a_share_that_came_back_starts_over() {
        let (mounts, mut r) = (Mounts::new(), Reconnector::default());
        let (now, wall) = (Instant::now(), SystemTime::now());
        r.poll(now, wall, || mounts.start());
        mounts.finish(Err(MountError::Password));
        r.poll(now, wall, || mounts.start());
        // The user connected it in Finder; later the Mac slept.
        r.seen(now, wall);
        assert_eq!(
            r.poll(now + secs(5), wall + secs(3600), || mounts.start()),
            Reconnect::Started
        );
    }

    #[test]
    fn an_address_is_only_used_for_a_folder_on_that_share() {
        let share = NetworkShare {
            url: "smb://me@nas/media".into(),
            mount_point: "/Volumes/media".into(),
        };
        assert!(share.holds(Path::new("/Volumes/media/recipes")));
        assert!(share.holds(Path::new("/Volumes/media")));
        assert!(!share.holds(Path::new("/Volumes/media2/recipes")));
    }

    #[test]
    fn the_address_comes_from_the_mount_table() {
        let share = NetworkShare::from_mount("smbfs", "//me@nas/my%20share", "/Volumes/my share");
        assert_eq!(
            share,
            Some(NetworkShare {
                url: "smb://me@nas/my%20share".into(),
                mount_point: "/Volumes/my share".into(),
            })
        );
        let no_password = NetworkShare::from_mount("smbfs", "//me:secret@nas/m", "/Volumes/m");
        assert_eq!(no_password.unwrap().url, "smb://me@nas/m");
        // Not a share, and a share macOS would not mount at the same place.
        assert_eq!(NetworkShare::from_mount("apfs", "/dev/disk3s5", "/"), None);
        assert_eq!(
            NetworkShare::from_mount("smbfs", "//me@nas/m", "/Users/me/m"),
            None
        );
    }
}
