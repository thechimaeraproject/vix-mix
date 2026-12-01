//! The real host's plugin scan, which runs beside the window: through a child process, as the
//! app asks for it (`BootOptions::plugin_scan` reaches the scan), with a plugin that never
//! finishes loading as the instrument (the host boots and answers while it is described, and
//! quits without waiting for it); and in this process, a bundle a poll, for what the scan's
//! end does to the inserts, the failed bundles and a rescan asked while one runs. The child is
//! `vixmix-plugins`' example `scan_bundle`, which `cargo test --workspace` builds beside the
//! test plugins.

mod common;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{BUNDLE_NAME, PLUGIN_NAME};
use vixmix_host::{
    AudioBackend, BootOptions, Describe, Host, HostEvent, RealHost, SCAN_PROGRESS_EVERY,
    ScanCommand, ScanProgress,
};
use vixmix_model::{Command, InstanceId, Setup, Strip, apply, example};

/// `vixmix-plugins`' example `scan_bundle`, built.
fn scan_child() -> PathBuf {
    let exe = std::env::current_exe().expect("the test binary knows its own path");
    let path = exe
        .parent()
        .and_then(Path::parent)
        .expect("the test binary lives in target/<profile>/deps")
        .join("examples")
        .join(format!("scan_bundle{}", std::env::consts::EXE_SUFFIX));
    assert!(
        path.is_file(),
        "the scan's test child `{}` has not been built; run `cargo test --workspace`, or \
         `cargo build -p vixmix-plugins --example scan_bundle` before running the host's tests \
         alone",
        path.display()
    );
    path
}

/// Boots on the null backend and returns at once, the start's scan running.
fn start(config: &Path, plugins: &Path, plugin_scan: Describe) -> RealHost {
    RealHost::boot(BootOptions {
        config_dir: Some(config.to_path_buf()),
        debug_build: true,
        audio: AudioBackend::Null,
        plugin_dirs: Some(vec![plugins.to_path_buf()]),
        plugin_scan,
    })
    .unwrap()
}

/// Boots, and waits for the start's scan to end.
fn boot(config: &Path, plugins: &Path, plugin_scan: Describe) -> RealHost {
    let mut host = start(config, plugins, plugin_scan);
    host.finish_plugin_scan();
    host
}

fn toasts(events: Vec<HostEvent>) -> Vec<String> {
    events
        .into_iter()
        .filter_map(|event| match event {
            HostEvent::Toast(toast) => Some(toast),
            _ => None,
        })
        .collect()
}

#[test]
fn the_boot_options_scan_loads_each_plugin_in_the_child_it_names() {
    let plugins = common::plugin_dir("scan-child");
    let config = common::config_dir("scan-child");

    // A child that cannot start: the test plugin has no moduleinfo.json and must be loaded,
    // so the scan says so, and keeps nothing of it.
    let nowhere = plugins.join("no-such-scanner");
    let mut host = boot(
        &config,
        &plugins,
        Describe::InChild(ScanCommand::new(&nowhere, ["--scan-bundle"])),
    );
    let said = toasts(host.poll());
    assert!(
        said.iter()
            .any(|toast| toast.contains(BUNDLE_NAME) && toast.contains("no-such-scanner")),
        "{said:?}"
    );
    assert!(host.catalog().plugins.is_empty());
    drop(host);

    // The next start, with a child that runs, loads it there and finds it.
    let host = boot(
        &config,
        &plugins,
        Describe::InChild(ScanCommand::new(scan_child(), Vec::<String>::new())),
    );
    assert!(
        host.catalog().plugins.iter().any(|p| p.name == PLUGIN_NAME),
        "{:?}",
        host.catalog()
    );
}

/// Whether a process still runs with `needle` in its command line (Linux's `/proc`; elsewhere
/// nothing can be asked, so `false`).
fn running_with(needle: &str) -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    entries.filter_map(Result::ok).any(|entry| {
        std::fs::read(entry.path().join("cmdline"))
            .is_ok_and(|line| String::from_utf8_lossy(&line).contains(needle))
    })
}

/// A setup whose first channel runs the test plugin, with `plugins.ron` holding it from a
/// first start; the insert's instance.
fn setup_with_the_plugin(config: &Path, plugins: &Path) -> InstanceId {
    let host = boot(config, plugins, Describe::InProcess);
    let plugin = common::test_plugin(&host);
    drop(host);
    let mut setup = Setup::default();
    let ch = setup.channels[0].id;
    let instance = apply(
        &mut setup,
        Command::AddInsert {
            strip: Strip::Channel(ch),
            plugin,
            at: 0,
        },
    )
    .unwrap()
    .created[0];
    let _ = apply(
        &mut setup,
        Command::SetInsertState {
            instance,
            state: Some(common::gain_state(0.25)),
        },
    )
    .unwrap();
    common::write_setup(config, &setup);
    instance
}

/// Polls until the scan ends (at most `within`); every event, in order.
fn poll_until_rescanned(host: &mut RealHost, within: Duration) -> Vec<HostEvent> {
    let started = Instant::now();
    let mut events = Vec::new();
    while started.elapsed() < within {
        events.extend(host.poll());
        if events.contains(&HostEvent::PluginsRescanned) {
            return events;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the scan did not end within {within:?}: {events:?}");
}

fn progress(events: &[HostEvent]) -> Vec<ScanProgress> {
    events
        .iter()
        .filter_map(|e| match e {
            HostEvent::PluginScan(progress) => Some(progress.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_host_boots_and_answers_while_a_plugin_hangs_in_its_scan_and_quits_without_waiting_for_it() {
    let plugins = common::plugin_dir("hang-at-start");
    let config = common::config_dir("hang-at-start");
    let instance = setup_with_the_plugin(&config, &plugins);
    // A plugin installed since, which never finishes loading; the child waits a minute, as
    // the app's does.
    let hang = common::install_example(&plugins, "A Hang.vst3", "test_hang");
    let booting = Instant::now();
    let mut host = start(
        &config,
        &plugins,
        Describe::InChild(ScanCommand::new(scan_child(), Vec::<String>::new())),
    );
    assert!(
        booting.elapsed() < Duration::from_secs(5),
        "boot waits for no bundle: {:?}",
        booting.elapsed()
    );
    // The cached plugin sounds from the first cycle: its instance is made, nothing passes
    // through.
    assert!(host.scanning());
    assert!(host.is_live(instance), "made from the cached catalog");
    assert!(host.problems().is_empty(), "{:?}", host.problems());
    assert_eq!(
        host.next_poll(),
        Some(SCAN_PROGRESS_EVERY),
        "polled while it scans"
    );

    // The host answers every poll while the hang is described, and says so.
    let mut events = Vec::new();
    let watching = Instant::now();
    while watching.elapsed() < Duration::from_secs(20) {
        let polled = Instant::now();
        events.extend(host.poll());
        assert!(
            polled.elapsed() < Duration::from_secs(1),
            "a poll waits for no bundle: {:?}",
            polled.elapsed()
        );
        if progress(&events)
            .last()
            .is_some_and(|p| p.describing.as_deref() == Some("A Hang.vst3"))
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let told = progress(&events);
    assert_eq!(
        told.last(),
        Some(&ScanProgress {
            done: 0,
            total: 2,
            describing: Some("A Hang.vst3".to_string()),
        }),
        "{events:?}"
    );
    assert!(!events.contains(&HostEvent::PluginsRescanned));
    assert!(host.is_live(instance));

    // Quitting stops the scan and its child at once.
    std::thread::sleep(Duration::from_millis(200));
    let needle = hang.display().to_string();
    if cfg!(target_os = "linux") {
        assert!(running_with(&needle), "the hang's child runs");
    }
    let quitting = Instant::now();
    drop(host);
    assert!(
        quitting.elapsed() < Duration::from_secs(5),
        "a quit waits out no plugin's timeout: {:?}",
        quitting.elapsed()
    );
    if cfg!(target_os = "linux") {
        assert!(!running_with(&needle), "no child left behind");
    }
}

#[test]
fn an_insert_the_scan_finds_plays_without_being_called_missing_and_one_it_does_not_is_once() {
    let plugins = common::plugin_dir("found-by-the-scan");
    let found_in = common::config_dir("found-by-the-scan-first");
    let config = common::config_dir("found-by-the-scan");
    // A setup naming the test plugin and one this machine lacks, on a first start: no
    // plugins.ron, so neither is in the catalog yet.
    let plugin = common::test_plugin(&boot(&found_in, &plugins, Describe::InProcess));
    let mut setup = Setup::default();
    let ch = setup.channels[0].id;
    let mut made = Vec::new();
    for plugin in [plugin, example::plugin("Pro-Q 3")] {
        let applied = apply(
            &mut setup,
            Command::AddInsert {
                strip: Strip::Channel(ch),
                plugin,
                at: made.len(),
            },
        )
        .unwrap();
        made.push(applied.created[0]);
    }
    common::write_setup(&config, &setup);
    let (gain, missing) = (made[0], made[1]);

    let mut host = start(&config, &plugins, Describe::InProcess);
    assert!(!host.is_live(gain), "not in the catalog yet");
    let waiting = host.problems().to_vec();
    assert_eq!(waiting.len(), 2, "{waiting:?}");
    for problem in &waiting {
        assert!(
            problem
                .message
                .contains("the plugin scan under way may find it"),
            "{}",
            problem.message
        );
    }
    let events = poll_until_rescanned(&mut host, Duration::from_secs(30));
    let said: Vec<&String> = events
        .iter()
        .filter_map(|e| match e {
            HostEvent::Toast(t) => Some(t),
            _ => None,
        })
        .collect();
    assert!(
        !said.iter().any(|t| t.contains(PLUGIN_NAME)),
        "never called missing: {said:?}"
    );
    assert_eq!(
        said.iter().filter(|t| t.contains("Pro-Q 3")).count(),
        1,
        "{said:?}"
    );
    // Progress came first, in order, and the end last.
    let told = progress(&events);
    assert!(!told.is_empty(), "{events:?}");
    let at_end = events
        .iter()
        .position(|e| *e == HostEvent::PluginsRescanned)
        .unwrap();
    assert!(
        events[at_end..]
            .iter()
            .all(|e| !matches!(e, HostEvent::PluginScan(_))),
        "{events:?}"
    );
    assert!(host.is_live(gain), "made once the scan found it");
    assert!(!host.scanning());
    let problems = host.problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].instance, missing);
    assert!(
        !problems[0].message.contains("under way"),
        "{}",
        problems[0].message
    );
    // Said once.
    let _ = host.apply(Command::SetPreview(true)).unwrap();
    assert!(
        !host
            .poll()
            .iter()
            .any(|e| matches!(e, HostEvent::Toast(t) if t.contains("Pro-Q 3")))
    );
}

#[test]
fn a_failed_bundle_is_listed_with_why_and_comes_back_after_a_rescan_that_succeeds() {
    let plugins = common::plugin_dir("failed-bundle");
    let config = common::config_dir("failed-bundle");
    let broken = plugins.join("A Broken.vst3");
    std::fs::create_dir_all(&broken).unwrap();
    let host = boot(&config, &plugins, Describe::InProcess);
    let failed = host.failed_plugins().to_vec();
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0].name, "A Broken.vst3");
    assert_eq!(failed[0].path, broken);
    assert!(
        !failed[0].reason.starts_with(&*broken.display().to_string()),
        "the path is the row's, not the reason's: {}",
        failed[0].reason
    );
    drop(host);

    // Kept in plugins.ron: the next start lists it before its scan has run.
    let host = start(&config, &plugins, Describe::InProcess);
    assert_eq!(host.failed_plugins(), failed.as_slice());
    drop(host);

    // Fixed, and Rescan plugins tries it again: it is a plugin, not a failure.
    common::install_example(&plugins, "A Broken.vst3", "test_gain");
    let mut host = boot(&config, &plugins, Describe::InProcess);
    let _ = host.poll();
    host.rescan_plugins();
    assert!(host.scanning(), "the rescan runs beside the window");
    let _ = poll_until_rescanned(&mut host, Duration::from_secs(30));
    assert!(
        host.failed_plugins().is_empty(),
        "{:?}",
        host.failed_plugins()
    );
    assert!(host.catalog().plugins.iter().any(|p| p.name == PLUGIN_NAME));
}

#[test]
fn a_rescan_asked_while_a_scan_runs_follows_a_starts_and_is_a_running_rescan() {
    let plugins = common::plugin_dir("rescan-twice");
    let config = common::config_dir("rescan-twice");
    let ended = |host: &mut RealHost| {
        host.finish_plugin_scan();
        host.poll()
            .iter()
            .filter(|e| **e == HostEvent::PluginsRescanned)
            .count()
    };

    // During a start's scan (which keeps failures), Rescan plugins follows it, once however
    // often it is asked.
    let mut host = start(&config, &plugins, Describe::InProcess);
    host.rescan_plugins();
    host.rescan_plugins();
    assert_eq!(ended(&mut host), 2);
    assert!(!host.scanning());

    // During a rescan, asking again is that rescan.
    host.rescan_plugins();
    host.rescan_plugins();
    assert_eq!(ended(&mut host), 1);

    // A plugin folder changed in Preferences while a scan runs leaves the scan alone: it walks
    // the folders it started with, and the next scan the new ones.
    host.rescan_plugins();
    let mut prefs = host.setup().prefs.clone();
    prefs.plugin_dirs.push(plugins.join("later"));
    let applied = host.apply(Command::SetPrefs(prefs.clone())).unwrap();
    assert!(applied.save);
    assert!(host.scanning(), "the running scan goes on");
    assert_eq!(ended(&mut host), 1);
    assert_eq!(host.setup().prefs, prefs);
}
