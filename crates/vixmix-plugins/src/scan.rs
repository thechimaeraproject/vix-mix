//! Scanning: where the catalog looks for VST3 effects, and the per-bundle cache that keeps a
//! rescan from describing a bundle that has not changed.
//!
//! The kit's `scan_bundle` describes one bundle, reading its `moduleinfo.json` or, without
//! one, loading it and asking its factory: the slow part of a scan, and the part that runs a
//! plugin's code. So each bundle the scan describes is remembered in `plugins.ron` with its
//! modification time and what it gave (its effects, or why it failed), and a rescan reuses
//! that for a bundle whose time has not moved. A plugin that aborts while it loads takes the
//! process that loads it down, so [`Describe::InChild`] loads each bundle in a child process
//! of its own (`crate::child`), and a crash there is that bundle's failure like any other.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use chimaeraproject_fs::FsError;
use chimaeraproject_vst3_host::{
    HostContext, ScanOptions, ScannedBundle, default_search_dirs, resolve_binary, scan_bundle,
};
use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, PluginEntry, PluginKind, write_file};
use crate::child::ScanCommand;

/// Where to scan: the SDK's standard places (`default_search_dirs()`), then the preferences'
/// extra directories (`Prefs::plugin_dirs`), each once.
pub fn search_dirs(extras: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs = default_search_dirs();
    for extra in extras {
        if !dirs.contains(extra) {
            dirs.push(extra.clone());
        }
    }
    dirs
}

/// What one scan remembered of one bundle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CachedBundle {
    pub(crate) path: PathBuf,
    /// The newest modification time of the bundle, its binary for this platform and its
    /// `moduleinfo.json`, as seconds and nanoseconds since the Unix epoch; `None` when none
    /// could be read (or it is before the epoch), which is never reused.
    pub(crate) modified: Option<(u64, u32)>,
    /// The effects it exported.
    pub(crate) entries: Vec<PluginEntry>,
    /// Why it could not be described, said again while it is unchanged.
    pub(crate) failure: Option<String>,
}

/// The per-bundle record of the last scan, kept in `plugins.ron` beside the catalog.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScanCache {
    pub(crate) bundles: Vec<CachedBundle>,
}

impl ScanCache {
    /// The record in `dir/plugins.ron`; empty (every bundle described afresh) when there is
    /// none or it cannot be read.
    pub fn load(dir: &Path) -> ScanCache {
        ScanCache {
            bundles: crate::catalog::read_file(dir).bundles,
        }
    }

    /// Bundles remembered.
    pub fn len(&self) -> usize {
        self.bundles.len()
    }

    /// Whether nothing is remembered.
    pub fn is_empty(&self) -> bool {
        self.bundles.is_empty()
    }

    /// Forgets every bundle that failed, so the next [`rescan`](Catalog::rescan) describes
    /// them again and reuses only the bundles that worked. The menu's Rescan plugins calls it
    /// first: a bundle can fail for a reason outside it that its time does not show (a
    /// runtime library installed later, a file locked during the scan), and a failure kept
    /// would repeat a fix the user has already made. A start does not, so a broken plugin is
    /// not loaded at every start.
    pub fn forget_failures(&mut self) {
        self.bundles.retain(|bundle| bundle.failure.is_none());
    }

    fn get(&self, path: &Path) -> Option<&CachedBundle> {
        self.bundles.iter().find(|b| b.path == path)
    }
}

/// How a rescan describes a bundle it cannot reuse from the cache.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Describe {
    /// In this process, through the kit's `scan_bundle`: a plugin that aborts or hangs while
    /// it loads takes this process with it. The default, for tests and tools.
    #[default]
    InProcess,
    /// A bundle with a readable `moduleinfo.json` in this process, which runs none of its
    /// code; any other in a child process through this command, one at a time, so a plugin
    /// that crashes or hangs while it loads is that bundle's failure and the scan goes on.
    InChild(ScanCommand),
}

/// What describing one bundle gave: its effects, or why it could not be read, and the warnings
/// that did not stop it. What a child process sends back (`crate::child`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Description {
    pub(crate) entries: Vec<PluginEntry>,
    pub(crate) failure: Option<String>,
    pub(crate) warnings: Vec<String>,
}

impl Description {
    pub(crate) fn failed(failure: String) -> Description {
        Description {
            failure: Some(failure),
            ..Description::default()
        }
    }

    fn of(bundle: ScannedBundle) -> Description {
        Description {
            entries: effects_of(&bundle),
            failure: None,
            warnings: bundle.warnings,
        }
    }
}

/// What a scan produced: the catalog, every bundle that could not be described (each a
/// message ending with what to do), the cache for the next rescan, and how many bundles were
/// described afresh or reused unchanged.
#[derive(Debug, Default)]
pub struct ScanOutcome {
    pub catalog: Catalog,
    pub failures: Vec<String>,
    pub cache: ScanCache,
    pub described: usize,
    pub reused: usize,
}

impl ScanOutcome {
    /// Writes the catalog and the scan's cache to `dir/plugins.ron` atomically. `dir` must
    /// exist.
    pub fn save(&self, dir: &Path) -> Result<(), FsError> {
        write_file(dir, &self.catalog, &self.cache.bundles)
    }
}

impl Catalog {
    /// Scans `dirs` (see [`search_dirs`]) for VST3 effects on the UI thread, describing every
    /// bundle. Favourites and recent are empty: [`rescan`](Catalog::rescan) carries them over.
    pub fn scan(dirs: &[PathBuf], host: &HostContext) -> ScanOutcome {
        Catalog::default().rescan(dirs, host, &ScanCache::default())
    }

    /// Scans `dirs` again on the UI thread, describing only the bundles that are new or whose
    /// modification time moved since `cache` was made; an unchanged bundle gives what it gave
    /// last time, a failure included (see [`ScanCache::forget_failures`]). Audio classes whose
    /// sub-categories say `Fx` are kept, one entry per class (the first bundle in path order),
    /// sorted by name. Favourites and recent are carried over from `self`. Every bundle is
    /// described in this process ([`Describe::InProcess`]); see
    /// [`rescan_with`](Catalog::rescan_with).
    pub fn rescan(&self, dirs: &[PathBuf], host: &HostContext, cache: &ScanCache) -> ScanOutcome {
        self.rescan_with(dirs, host, cache, &Describe::InProcess)
    }

    /// [`rescan`](Catalog::rescan), describing each bundle as `how` says, to its end before it
    /// returns. With [`Describe::InChild`] a bundle the child could not describe (it crashed,
    /// ended without an answer or took longer than the command's timeout) is a failure kept
    /// like any other; one whose child could not be started at all is reported and not kept,
    /// so the next scan tries it again. [`PluginScan`](crate::PluginScan) runs the same scan
    /// beside the window.
    pub fn rescan_with(
        &self,
        dirs: &[PathBuf],
        host: &HostContext,
        cache: &ScanCache,
        how: &Describe,
    ) -> ScanOutcome {
        let never = AtomicBool::new(false);
        let mut walk = Walk::new(dirs, cache.clone(), &never);
        while walk.skip_reused().is_some() {
            // Nothing stops this scan, so every bundle is described.
            let _ = walk.describe_next(host, how, &never);
        }
        walk.finish(self.favorites.clone(), self.recent.clone())
    }
}

/// How far a scan has gone: what the window shows while it runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScanProgress {
    /// Bundles gone over, reused or described.
    pub done: usize,
    /// Bundles the scan found; 0 while it is still walking the folders.
    pub total: usize,
    /// The file name of the bundle being described now (`Pro-Q 3.vst3`), the one numbered
    /// `done + 1`; `None` between bundles and while the record of the last scan is reused.
    pub describing: Option<String>,
}

/// A bundle the last scan could not describe, as the plugin browser lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedBundle {
    pub path: PathBuf,
    /// Its file name (`Old Tape Echo.vst3`).
    pub name: String,
    /// Why, ending with what to do (the path it starts with in the log left out).
    pub reason: String,
}

impl ScanCache {
    /// Every bundle the record keeps as failed, in path order: kept until it changes or the
    /// menu's Rescan plugins tries it again.
    pub fn failures(&self) -> Vec<FailedBundle> {
        self.bundles
            .iter()
            .filter_map(|bundle| {
                let failure = bundle.failure.as_ref()?;
                let prefix = format!("{}: ", bundle.path.display());
                Some(FailedBundle {
                    path: bundle.path.clone(),
                    name: bundle
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| bundle.path.display().to_string()),
                    reason: failure.strip_prefix(&prefix).unwrap_or(failure).to_string(),
                })
            })
            .collect()
    }
}

/// A describe that did not happen: the scan was asked to stop while a bundle's child ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stopped;

/// Why a bundle was not described.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotDescribed {
    /// A failure whose cause is not the bundle (its child could not be run at all): reported,
    /// and not kept.
    Failed(String),
    Stopped,
}

/// One scan, a bundle at a time, so it can be run in steps (on the UI thread, one bundle a
/// poll) or on a thread of its own, and stopped between bundles or while a child runs.
pub(crate) struct Walk {
    bundles: Vec<PathBuf>,
    /// The bundle to look at next.
    next: usize,
    /// The bundle at `next`, which must be described, with its modification time.
    pending: Option<Option<(u64, u32)>>,
    old: ScanCache,
    outcome: ScanOutcome,
}

impl Walk {
    /// Every bundle under `dirs`, to be gone over against `old`, the last scan's record.
    pub(crate) fn new(dirs: &[PathBuf], old: ScanCache, stop: &AtomicBool) -> Walk {
        Walk {
            bundles: find_bundles(dirs, stop),
            next: 0,
            pending: None,
            old,
            outcome: ScanOutcome::default(),
        }
    }

    /// Takes in each bundle from the next on whose record still describes it (and reports
    /// each path that cannot be cached), up to the first that must be described: that one,
    /// left for [`describe_next`](Walk::describe_next), or `None` when the walk is through.
    pub(crate) fn skip_reused(&mut self) -> Option<&Path> {
        while self.pending.is_none() && self.next < self.bundles.len() {
            let path = &self.bundles[self.next];
            // Everything cached is written to plugins.ron as text: a path that is not UTF-8
            // cannot be, so it is reported and never cached.
            if path.to_str().is_none() {
                self.outcome.failures.push(format!(
                    "{}: its path is not valid UTF-8, so it cannot be cached; rename the bundle or the folder it is in, then rescan",
                    path.display()
                ));
                self.next += 1;
                continue;
            }
            let modified = modified(path);
            let unchanged = self
                .old
                .get(path)
                .filter(|cached| modified.is_some() && cached.modified == modified);
            match unchanged {
                Some(cached) => {
                    let bundle = cached.clone();
                    self.outcome.reused += 1;
                    self.keep(bundle);
                    self.next += 1;
                }
                None => self.pending = Some(modified),
            }
        }
        self.pending.map(|_| self.bundles[self.next].as_path())
    }

    /// Describes the bundle [`skip_reused`](Walk::skip_reused) left, as `how` says. Stopped
    /// while its child ran, it records nothing and stays the next.
    pub(crate) fn describe_next(
        &mut self,
        host: &HostContext,
        how: &Describe,
        stop: &AtomicBool,
    ) -> Result<(), Stopped> {
        let Some(modified) = self.pending else {
            return Ok(());
        };
        let path = self.bundles[self.next].clone();
        let described = describe(&path, host, how, stop);
        if described == Err(NotDescribed::Stopped) {
            return Err(Stopped);
        }
        self.pending = None;
        self.next += 1;
        self.outcome.described += 1;
        match described {
            Ok(description) => {
                for warning in &description.warnings {
                    log::warn!("{}: {warning}", path.display());
                }
                self.keep(CachedBundle {
                    path,
                    modified,
                    entries: description.entries,
                    failure: description.failure,
                });
            }
            // The cause is not the bundle's: said, never kept.
            Err(NotDescribed::Failed(failure)) => self.outcome.failures.push(failure),
            Err(NotDescribed::Stopped) => {}
        }
        Ok(())
    }

    fn keep(&mut self, bundle: CachedBundle) {
        self.outcome.failures.extend(bundle.failure.iter().cloned());
        self.outcome.cache.bundles.push(bundle);
    }

    /// How far the walk is: the bundle [`skip_reused`](Walk::skip_reused) left is the one
    /// being described.
    pub(crate) fn progress(&self) -> ScanProgress {
        ScanProgress {
            done: self.next,
            total: self.bundles.len(),
            describing: self.pending.map(|_| {
                let path = &self.bundles[self.next];
                path.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| path.display().to_string())
            }),
        }
    }

    /// The outcome, with `favorites` and `recent` as its catalog's. A walk stopped before its
    /// end keeps the last scan's record of each bundle it did not reach, so the next scan
    /// checks those as it would have; what it described is kept.
    pub(crate) fn finish(
        mut self,
        favorites: BTreeSet<String>,
        recent: Vec<String>,
    ) -> ScanOutcome {
        for path in &self.bundles[self.next..] {
            if let Some(cached) = self.old.get(path) {
                self.outcome.cache.bundles.push(cached.clone());
            }
        }
        let mut seen = HashSet::new();
        let mut plugins: Vec<PluginEntry> = self
            .outcome
            .cache
            .bundles
            .iter()
            .flat_map(|b| b.entries.iter())
            .filter(|p| seen.insert(p.id.clone()))
            .cloned()
            .collect();
        plugins.sort_by_key(|p| p.name.to_lowercase());
        self.outcome.catalog = Catalog {
            plugins,
            favorites,
            recent,
        };
        self.outcome
    }
}

/// Describes one bundle as `how` says. A child that is running when `stop` is set is stopped.
fn describe(
    path: &Path,
    host: &HostContext,
    how: &Describe,
    stop: &AtomicBool,
) -> Result<Description, NotDescribed> {
    match how {
        Describe::InProcess => Ok(describe_here(path, host, &ScanOptions::default())),
        Describe::InChild(command) => {
            // A readable moduleinfo.json describes the bundle without running any of its
            // code, so it needs no child. With loading turned off, the kit's one refusal is a
            // bundle it would have to load, and that one is loaded in the child.
            let without_loading = ScanOptions {
                load_without_moduleinfo: false,
                ..ScanOptions::default()
            };
            match scan_bundle(path, host, &without_loading) {
                Ok(bundle) => Ok(Description::of(bundle)),
                Err(_) => command.describe(path, stop),
            }
        }
    }
}

/// Describes one bundle through the kit in this process: its effects, or why it could not be
/// read (the bundle's path and the kit's message, which ends with the fix).
pub(crate) fn describe_here(path: &Path, host: &HostContext, options: &ScanOptions) -> Description {
    match scan_bundle(path, host, options) {
        Ok(bundle) => Description::of(bundle),
        Err(error) => Description::failed(format!("{}: {error}", path.display())),
    }
}

/// The effects a described bundle exports, as the browser lists them.
fn effects_of(bundle: &ScannedBundle) -> Vec<PluginEntry> {
    bundle
        .audio_classes()
        .filter(|class| class.is_effect())
        .map(|class| PluginEntry {
            id: class.id.processor_id(),
            name: class.name.clone(),
            vendor: class.vendor.clone(),
            kind: PluginKind::from_sub_categories(&class.sub_categories),
            bundle: bundle.name.clone(),
            path: bundle.path.clone(),
        })
        .collect()
}

/// The newest modification time among the bundle, its binary for this platform and its
/// `moduleinfo.json`, since the Unix epoch: an update that rewrites only the binary inside the
/// bundle still moves it.
fn modified(bundle: &Path) -> Option<(u64, u32)> {
    let moduleinfo = bundle
        .join("Contents")
        .join("Resources")
        .join("moduleinfo.json");
    [
        Some(bundle.to_path_buf()),
        resolve_binary(bundle).ok(),
        Some(moduleinfo),
    ]
    .into_iter()
    .flatten()
    .filter_map(|path| std::fs::metadata(path).and_then(|m| m.modified()).ok())
    .max()
    .and_then(|newest| newest.duration_since(UNIX_EPOCH).ok())
    .map(|since| (since.as_secs(), since.subsec_nanos()))
}

fn is_bundle_name(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("vst3"))
}

/// Every `.vst3` under `dirs`, as the kit's `scan` walks them: a directory named in `dirs`
/// that is itself a bundle counts, ordinary subdirectories are descended into, a bundle never
/// is, each directory's entries in name order. A bundle reached twice is listed once.
/// A walk asked to stop ends at the next directory.
fn find_bundles(dirs: &[PathBuf], stop: &AtomicBool) -> Vec<PathBuf> {
    fn collect(dir: &Path, out: &mut Vec<PathBuf>, stop: &AtomicBool) {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            if is_bundle_name(&path) {
                out.push(path);
            } else if path.is_dir() {
                collect(&path, out, stop);
            }
        }
    }
    let mut found = Vec::new();
    for dir in dirs {
        if is_bundle_name(dir) {
            found.push(dir.clone());
        } else {
            collect(dir, &mut found, stop);
        }
    }
    let mut seen = HashSet::new();
    found.retain(|path| seen.insert(path.clone()));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("vixmix-plugins-scan-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_preferences_extras_follow_the_standard_places_once_each() {
        let standard = default_search_dirs();
        let extra = PathBuf::from("/opt/vst3-extra");
        let mut extras = vec![extra.clone(), extra.clone()];
        extras.extend(standard.first().cloned());
        let dirs = search_dirs(&extras);
        assert_eq!(&dirs[..standard.len()], &standard[..]);
        assert_eq!(&dirs[standard.len()..], [extra]);
    }

    #[test]
    fn bundles_are_found_as_the_kit_walks_and_listed_once() {
        let root = scratch("walk");
        let b = root.join("B.vst3");
        let c = root.join("sub").join("C.VST3");
        for dir in [b.join("Contents").join("Inner.vst3"), c.clone()] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(root.join("notes.txt"), "not a plugin").unwrap();
        let found = find_bundles(
            &[root.clone(), root.join("sub"), b.clone()],
            &AtomicBool::new(false),
        );
        assert_eq!(found, [b, c], "never inside a bundle, never twice");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_unchanged_bundle_is_not_described_again_and_a_changed_one_is() {
        let root = scratch("cache");
        let broken = root.join("Broken.vst3");
        std::fs::create_dir_all(&broken).unwrap();
        let host = HostContext::new("Vix Mix Tests");

        let first = Catalog::scan(std::slice::from_ref(&root), &host);
        assert_eq!((first.described, first.reused), (1, 0));
        assert_eq!(first.failures.len(), 1, "{:?}", first.failures);
        assert!(first.failures[0].contains("Broken.vst3"));
        assert!(first.catalog.plugins.is_empty());

        let mut catalog = first.catalog.clone();
        catalog.set_favorite("vst3:kept", true);
        let again = catalog.rescan(std::slice::from_ref(&root), &host, &first.cache);
        assert_eq!((again.described, again.reused), (0, 1));
        assert_eq!(again.failures, first.failures, "said again while unchanged");
        assert!(again.catalog.favorites.contains("vst3:kept"));

        // The bundle changes: a moduleinfo.json appears, written later than anything before.
        let resources = broken.join("Contents").join("Resources");
        std::fs::create_dir_all(&resources).unwrap();
        let info = resources.join("moduleinfo.json");
        std::fs::write(&info, "{ not json").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&info)
            .unwrap()
            .set_modified(SystemTime::now() + Duration::from_secs(3600))
            .unwrap();
        let changed = again
            .catalog
            .rescan(std::slice::from_ref(&root), &host, &again.cache);
        assert_eq!((changed.described, changed.reused), (1, 0));
        let _ = std::fs::remove_dir_all(&root);
    }
}
