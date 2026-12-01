//! [`PluginScan`]: a scan that runs beside the window, so a first start or a rescan of many
//! new bundles never holds it.
//!
//! **Where the work runs.** With [`Describe::InChild`] no plugin code runs in this process:
//! walking the folders, reading the record's modification times, reading each
//! `moduleinfo.json` and waiting for each bundle's child happen on a thread of the scan's own
//! (`vixmix-plugin-scan`), which holds no catalog, no instance and nothing of the kit's but a
//! [`HostContext`] of its own that no plugin ever meets. What it learns comes home as data:
//! its progress in a slot (latest wins) and its [`ScanOutcome`] once, through a channel of
//! one. With [`Describe::InProcess`] each bundle is loaded in this process, and the kit's
//! thread rule puts loading a module on the UI thread (a module's entry point may set up
//! what the thread that calls it keeps, as a GUI toolkit or COM does), so that scan runs on
//! the UI thread in steps: one bundle described per [`poll`](PluginScan::poll), the window
//! drawn between them. It is the fallback for a program that cannot name itself, and the
//! tests'.
//!
//! **Stopping.** [`stop`](PluginScan::stop) and dropping the scan set a flag the thread looks
//! at between bundles, between directories of the walk and every few milliseconds while a
//! child runs; a child running then is killed with its process group, so quitting waits for
//! no plugin's timeout and leaves no process behind. A stopped scan keeps what it described.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use chimaeraproject_vst3_host::HostContext;

use crate::catalog::Catalog;
use crate::scan::{Describe, ScanCache, ScanOutcome, ScanProgress, Walk};

/// What a scan's thread shares with the scan.
struct Shared {
    /// Set to stop the thread; it then sends what it has.
    stop: AtomicBool,
    /// How far it is: latest wins.
    progress: Mutex<ScanProgress>,
}

fn lock<T>(slot: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Mode {
    /// On the UI thread, a bundle a poll.
    Here {
        walk: Box<Walk>,
        host: HostContext,
        how: Describe,
        never: AtomicBool,
    },
    /// On the scan's thread.
    Away {
        shared: Arc<Shared>,
        done: Receiver<ScanOutcome>,
        thread: Option<JoinHandle<()>>,
    },
    /// The outcome was handed out.
    Ended,
}

/// A scan running beside the window; see the module documentation. UI thread only.
pub struct PluginScan {
    mode: Mode,
    favorites: BTreeSet<String>,
    recent: Vec<String>,
}

impl PluginScan {
    /// Starts scanning `dirs` against `cache` (the record of the last scan) as `how` says,
    /// describing what [`Catalog::rescan_with`] would. Favourites and recent are carried over
    /// from `catalog`. An in-process scan walks the folders here; any other starts its thread
    /// and returns at once (or, if no thread can be started, runs here in steps, as an
    /// in-process scan does, and says so in the log).
    pub fn start(
        catalog: &Catalog,
        dirs: Vec<PathBuf>,
        host: &HostContext,
        cache: ScanCache,
        how: &Describe,
    ) -> PluginScan {
        let favorites = catalog.favorites.clone();
        let recent = catalog.recent.clone();
        let here = |dirs: &[PathBuf], cache: ScanCache| {
            let never = AtomicBool::new(false);
            Mode::Here {
                walk: Box::new(Walk::new(dirs, cache, &never)),
                host: host.clone(),
                how: how.clone(),
                never,
            }
        };
        let mode = match how {
            Describe::InProcess => here(&dirs, cache),
            Describe::InChild(_) => {
                let shared = Arc::new(Shared {
                    stop: AtomicBool::new(false),
                    progress: Mutex::new(ScanProgress::default()),
                });
                let (send, done) = sync_channel(1);
                let thread = {
                    let shared = Arc::clone(&shared);
                    let how = how.clone();
                    let name = host.name().to_string();
                    let dirs = dirs.clone();
                    let cache = cache.clone();
                    let (favorites, recent) = (favorites.clone(), recent.clone());
                    std::thread::Builder::new()
                        .name("vixmix-plugin-scan".to_string())
                        .spawn(move || {
                            let outcome =
                                away(&shared, &dirs, cache, &how, &name).finish(favorites, recent);
                            // The scan may be gone already (dropped while stopping): fine.
                            let _ = send.send(outcome);
                        })
                };
                match thread {
                    Ok(thread) => Mode::Away {
                        shared,
                        done,
                        thread: Some(thread),
                    },
                    Err(error) => {
                        log::warn!(
                            "the plugin scan could not start a thread of its own ({error}), so it runs on the window's thread, a bundle at a time; the window may stop answering while each new bundle is described"
                        );
                        here(&dirs, cache)
                    }
                }
            }
        };
        PluginScan {
            mode,
            favorites,
            recent,
        }
    }

    /// How far the scan is.
    pub fn progress(&self) -> ScanProgress {
        match &self.mode {
            Mode::Here { walk, .. } => walk.progress(),
            Mode::Away { shared, .. } => lock(&shared.progress).clone(),
            Mode::Ended => ScanProgress::default(),
        }
    }

    /// The outcome once the scan has ended, handed out once; `None` while it runs. An
    /// in-process scan describes its next bundle here first, so each call may take as long as
    /// one bundle takes to load.
    pub fn poll(&mut self) -> Option<ScanOutcome> {
        match &mut self.mode {
            Mode::Here {
                walk,
                host,
                how,
                never,
            } => {
                let _ = walk.describe_next(host, how, never);
                // The next bundle to describe is left for the next poll, so the window can
                // say which it is while it loads.
                if walk.skip_reused().is_some() {
                    return None;
                }
                Some(self.end())
            }
            Mode::Away { done, .. } => match done.try_recv() {
                Ok(outcome) => {
                    self.join();
                    self.mode = Mode::Ended;
                    Some(outcome)
                }
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    // The thread ended without its outcome: it panicked, and the log says why.
                    self.join();
                    self.mode = Mode::Ended;
                    Some(lost())
                }
            },
            Mode::Ended => None,
        }
    }

    /// Runs the scan to its end and hands out its outcome: for a test, or a tool that wants
    /// the scan whole. `None` when it was handed out already.
    pub fn wait(&mut self) -> Option<ScanOutcome> {
        if let Mode::Away { done, .. } = &self.mode {
            let outcome = done.recv().unwrap_or_else(|_| lost());
            self.join();
            self.mode = Mode::Ended;
            return Some(outcome);
        }
        while !matches!(self.mode, Mode::Ended) {
            if let Some(outcome) = self.poll() {
                return Some(outcome);
            }
        }
        None
    }

    /// Stops the scan, killing a bundle's child if one is running, and hands out what it
    /// described before it stopped, with the last scan's record kept for every bundle it did
    /// not reach. `None` when the outcome was handed out already.
    pub fn stop(mut self) -> Option<ScanOutcome> {
        if let Mode::Away { shared, .. } = &self.mode {
            shared.stop.store(true, Ordering::Relaxed);
        }
        match std::mem::replace(&mut self.mode, Mode::Ended) {
            Mode::Here { walk, .. } => {
                Some(walk.finish(self.favorites.clone(), self.recent.clone()))
            }
            Mode::Away {
                done, mut thread, ..
            } => {
                if let Some(thread) = thread.take() {
                    let _ = thread.join();
                }
                done.try_recv().ok()
            }
            Mode::Ended => None,
        }
    }

    /// The in-process walk's outcome, and the scan ended.
    fn end(&mut self) -> ScanOutcome {
        match std::mem::replace(&mut self.mode, Mode::Ended) {
            Mode::Here { walk, .. } => walk.finish(self.favorites.clone(), self.recent.clone()),
            _ => ScanOutcome::default(),
        }
    }

    fn join(&mut self) {
        if let Mode::Away { thread, .. } = &mut self.mode
            && let Some(thread) = thread.take()
        {
            let _ = thread.join();
        }
    }
}

impl Drop for PluginScan {
    /// Stops the scan's thread and waits for it, so no child outlives the scan.
    fn drop(&mut self) {
        if let Mode::Away { shared, .. } = &self.mode {
            shared.stop.store(true, Ordering::Relaxed);
        }
        self.join();
    }
}

/// What a scan whose thread ended without its outcome (it panicked) hands out.
fn lost() -> ScanOutcome {
    ScanOutcome {
        failures: vec![
            "the plugin scan stopped before its end (the log says why), so the plugin list is the one from before it: rescan plugins (menu, Rescan plugins)".to_string(),
        ],
        ..ScanOutcome::default()
    }
}

/// The scan's thread: walks and describes, publishing its progress, until the end or a stop.
fn away(shared: &Shared, dirs: &[PathBuf], cache: ScanCache, how: &Describe, name: &str) -> Walk {
    // A context of the thread's own: with loading turned off in this process, no plugin is
    // ever initialized with it.
    let host = HostContext::new(name);
    let mut walk = Walk::new(dirs, cache, &shared.stop);
    let publish = |walk: &Walk| *lock(&shared.progress) = walk.progress();
    while !shared.stop.load(Ordering::Relaxed) && walk.skip_reused().is_some() {
        publish(&walk);
        if walk.describe_next(&host, how, &shared.stop).is_err() {
            break;
        }
    }
    publish(&walk);
    walk
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "vixmix-plugins-running-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn an_in_process_scan_describes_a_bundle_a_poll_and_says_which() {
        let root = scratch("steps");
        for name in ["A.vst3", "B.vst3"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        let host = HostContext::new("Vix Mix Tests");
        let mut catalog = Catalog::default();
        catalog.set_favorite("vst3:kept", true);
        let mut scan = PluginScan::start(
            &catalog,
            vec![root.clone()],
            &host,
            ScanCache::default(),
            &Describe::InProcess,
        );
        // Walked, nothing described yet: the first poll describes A and names B next.
        assert_eq!(
            scan.progress(),
            ScanProgress {
                done: 0,
                total: 2,
                describing: None
            }
        );
        assert!(scan.poll().is_none());
        assert_eq!(scan.progress().describing.as_deref(), Some("A.vst3"));
        assert!(scan.poll().is_none());
        assert_eq!(
            scan.progress(),
            ScanProgress {
                done: 1,
                total: 2,
                describing: Some("B.vst3".to_string())
            }
        );
        let outcome = scan.poll().expect("ended after the last bundle");
        assert_eq!(outcome.described, 2);
        assert_eq!(outcome.failures.len(), 2, "{:?}", outcome.failures);
        assert!(outcome.catalog.favorites.contains("vst3:kept"));
        assert!(scan.poll().is_none(), "handed out once");
        let failed = outcome.cache.failures();
        assert_eq!(failed.len(), 2);
        assert_eq!(failed[0].name, "A.vst3");
        assert!(!failed[0].reason.starts_with(&root.display().to_string()));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_stopped_scan_keeps_what_it_described_and_the_old_record_of_the_rest() {
        let root = scratch("stopped");
        for name in ["A.vst3", "B.vst3", "C.vst3"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        let host = HostContext::new("Vix Mix Tests");
        let first =
            Catalog::default().rescan(std::slice::from_ref(&root), &host, &ScanCache::default());
        assert_eq!(first.cache.len(), 3);
        // Only C has a record: A is described, B is next, and the scan stops.
        let mut old = first.cache.clone();
        old.bundles.retain(|b| b.path.ends_with("C.vst3"));
        let mut scan = PluginScan::start(
            &Catalog::default(),
            vec![root.clone()],
            &host,
            old,
            &Describe::InProcess,
        );
        assert!(scan.poll().is_none());
        assert!(scan.poll().is_none());
        assert_eq!(scan.progress().describing.as_deref(), Some("B.vst3"));
        let outcome = scan.stop().expect("what it had");
        assert_eq!(outcome.described, 1);
        let kept: Vec<_> = outcome
            .cache
            .failures()
            .into_iter()
            .map(|f| f.name)
            .collect();
        assert_eq!(
            kept,
            ["A.vst3", "C.vst3"],
            "A described, C's record kept, B left for the next scan"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
