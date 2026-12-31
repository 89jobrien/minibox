//! miniboxd — cross-platform container runtime daemon.
//!
//! Listens on a Unix socket (Linux/macOS) or Named Pipe (Windows) and serves
//! JSON-over-newline requests from `minibox` CLI clients.
//!
//! # Adapter suites
//!
//! The daemon supports multiple adapter suites selected via the
//! `MINIBOX_ADAPTER` environment variable (default: `smolvm`, fallback: `krun`):
//!
//! - **smolvm** (default): `SmolVM` lightweight Linux VMs. Cross-platform. Falls back to krun
//!   automatically when the `smolvm` binary is absent and `MINIBOX_ADAPTER` is unset.
//! - **krun** (fallback): libkrun micro-VM (KVM on Linux, HVF on macOS). Cross-platform.
//! - **native** (Linux only): Linux namespaces, overlay FS, cgroups v2. Requires root.
//! - **gke** (Linux only): proot (ptrace), copy FS, no-op limiter. Unprivileged.
//! - **colima**: Colima/Lima VM via limactl + nerdctl. Cross-platform.
//!
//! # Startup sequence
//! 1. `main()`: load config, bridge `config.adapter` into `MINIBOX_ADAPTER` env
//!    (safe: single-threaded, before tokio runtime), build tokio runtime.
//! 2. `run_daemon(config)`: tracing → adapter selection → privilege check →
//!    path resolution → directory creation → state load → dependency injection →
//!    socket bind → signal handler → accept loop.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::doc_markdown,
        clippy::unwrap_in_result,
        clippy::uninlined_format_args,
        clippy::redundant_clone,
        clippy::collapsible_if,
        clippy::match_same_arms,
        clippy::only_used_in_recursion,
        clippy::used_underscore_binding,
    )
)]

// ── Windows ───────────────────────────────────────────────────────────────
#[cfg(target_os = "windows")]
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    winbox::start().await
}

// ── Unix (Linux + macOS) ──────────────────────────────────────────────────
#[cfg(unix)]
fn main() {
    // Parse CLI flags before building the tokio runtime.
    let args: Vec<String> = std::env::args().collect();
    let cli = parse_cli_args(&args);

    if cli.restart {
        graceful_restart();
    }

    // Load config and bridge adapter into env before the runtime starts.
    // SAFETY: single-threaded — no tokio workers exist yet.
    let config = miniboxd::config::DaemonConfig::load();
    // Priority: --adapter CLI flag > MINIBOX_ADAPTER env var > config.adapter > auto-detect.
    if let Some(ref adapter_name) = cli.adapter {
        // Validate early so we fail before spawning the runtime.
        if let Err(e) = miniboxd::adapter_registry::validate_adapter_name(adapter_name.as_str()) {
            eprintln!("miniboxd: --adapter: {e}");
            std::process::exit(1);
        }
        // SAFETY: single-threaded — no tokio workers exist yet; CLI flag takes precedence.
        unsafe { std::env::set_var("MINIBOX_ADAPTER", adapter_name) };
    } else if let Some(ref adapter) = config.adapter
        && std::env::var("MINIBOX_ADAPTER").is_err()
    {
        // SAFETY: single-threaded — no tokio workers exist yet.
        unsafe { std::env::set_var("MINIBOX_ADAPTER", adapter) };
    }

    // Bridge remaining config fields into their env vars before anything
    // downstream reads them. SAFETY: single-threaded — no tokio workers exist yet.
    bridge_str_env(config.log_level.as_deref(), "MINIBOX_TRACE_LEVEL");
    bridge_path_env(config.socket_path.as_deref(), "MINIBOX_SOCKET_PATH");
    bridge_path_env(config.data_dir.as_deref(), "MINIBOX_DATA_DIR");
    bridge_path_env(config.run_dir.as_deref(), "MINIBOX_RUN_DIR");
    bridge_path_env(config.cgroup_root.as_deref(), "MINIBOX_CGROUP_ROOT");
    bridge_str_env(config.metrics_addr.as_deref(), "MINIBOX_METRICS_ADDR");
    bridge_str_env(config.otlp_endpoint.as_deref(), "MINIBOX_OTLP_ENDPOINT");
    bridge_str_env(config.network_mode.as_deref(), "MINIBOX_NETWORK_MODE");
    bridge_path_env(config.cni_path.as_deref(), "MINIBOX_CNI_PATH");
    bridge_path_env(config.cni_config_dir.as_deref(), "MINIBOX_CNI_CONFIG_DIR");
    bridge_path_env(config.proot_path.as_deref(), "MINIBOX_PROOT_PATH");
    bridge_str_env(config.socket_group.as_deref(), "MINIBOX_SOCKET_GROUP");
    bridge_str_env(config.socket_mode.as_deref(), "MINIBOX_SOCKET_MODE");
    if let Some(max_nest_depth) = config.policy.max_nest_depth {
        bridge_str_env(
            Some(max_nest_depth.to_string().as_str()),
            "MINIBOX_MAX_NEST_DEPTH",
        );
    }

    // VZ needs GCD dispatch_main on the real main thread — peek at the fully
    // resolved adapter name (CLI flag > env > config, all settled above) and
    // divert before #[tokio::main]-style runtime setup would park this thread
    // inside the tokio scheduler. vz intentionally never reaches run_daemon():
    // its VM boot requires the OS main thread for GCD callbacks, which no
    // other adapter needs, so it owns a fully separate entry point instead of
    // participating in the unified AdapterSuite/build_handler_deps dispatch.
    #[cfg(all(target_os = "macos", feature = "vz"))]
    if std::env::var("MINIBOX_ADAPTER").as_deref() == Ok("vz") {
        vz_main();
        // vz_main never returns (dispatch_main is divergent)
    }

    // Standard tokio runtime for all adapters.
    // Runtime build failure is fatal with no recovery path.
    #[allow(clippy::expect_used)]
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to build tokio runtime");

    if let Err(e) = rt.block_on(run_daemon(config)) {
        eprintln!("miniboxd: fatal: {e:#}");
        std::process::exit(1);
    }
}

/// Sets `env_name` to `value` if it isn't already set in the environment.
///
/// SAFETY: callers must only invoke this before the tokio runtime starts
/// (single-threaded context) — see call sites in `main()`.
fn bridge_str_env(value: Option<&str>, env_name: &str) {
    if let Some(value) = value
        && std::env::var(env_name).is_err()
    {
        unsafe { std::env::set_var(env_name, value) };
    }
}

/// `bridge_str_env`, converting a `Path` to its string form first.
fn bridge_path_env(value: Option<&std::path::Path>, env_name: &str) {
    bridge_str_env(value.and_then(|p| p.to_str()), env_name);
}

/// Send SIGTERM to any other running miniboxd process(es) and wait briefly.
///
/// Used when `miniboxd --restart` is invoked to replace a running daemon
/// without requiring a separate stop script. The current process then proceeds
/// to start normally.
///
/// If no existing miniboxd is found, this is a no-op.
///
/// Deliberately does not shell out to `pkill -x miniboxd`: `pkill` matches by
/// process name only, with no PID/PGID/session scoping and no self-exclusion
/// beyond pkill's own argv0 — it would also match (and could kill) *this*
/// process, since the new instance is already running under the same name
/// before this function returns. Instead, enumerate candidate PIDs via
/// `pgrep` (discovery only, scoped to the current user) and signal each one
/// individually via `kill(2)`, explicitly skipping our own PID.
#[cfg(unix)]
fn graceful_restart() {
    use std::process::Command;

    let own_pid = std::process::id();

    let pgrep_output = Command::new("pgrep")
        .args([
            "-u",
            &std::env::var("USER").unwrap_or_else(|_| "$(id -u)".into()),
            "-x",
            "miniboxd",
        ])
        .output();

    let Ok(output) = pgrep_output else {
        eprintln!("miniboxd: --restart: pgrep failed (continuing)");
        return;
    };

    let pids = other_miniboxd_pids(&String::from_utf8_lossy(&output.stdout), own_pid);

    if pids.is_empty() {
        // No other miniboxd instance found — not an error.
        return;
    }

    for pid in &pids {
        let target = nix::unistd::Pid::from_raw(*pid);
        if let Err(e) = nix::sys::signal::kill(target, nix::sys::signal::Signal::SIGTERM) {
            eprintln!("miniboxd: --restart: SIGTERM to pid {pid} failed: {e}");
        }
    }

    eprintln!(
        "miniboxd: --restart: sent SIGTERM to {} existing instance(s)",
        pids.len()
    );
    // Brief wait for the existing daemon to release the socket.
    const RESTART_WAIT_MS: u64 = 800;
    std::thread::sleep(std::time::Duration::from_millis(RESTART_WAIT_MS));
}

/// Parse `pgrep -x miniboxd` output into the set of PIDs to signal, excluding
/// `own_pid` and any malformed line.
///
/// Pure and side-effect-free so the exclusion logic (the actual fix for the
/// unscoped-`pkill` bug) is directly testable without spawning real processes.
#[cfg(unix)]
fn other_miniboxd_pids(pgrep_stdout: &str, own_pid: u32) -> Vec<i32> {
    pgrep_stdout
        .lines()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .filter(|&pid| pid as u32 != own_pid)
        .collect()
}

/// VZ adapter entry point — keeps the main thread for GCD `dispatch_main`.
///
/// VZ.framework (Tahoe/macOS 26+) asserts that `VZVirtualMachineConfiguration`
/// and `VZVirtualMachine` are constructed on the GCD main queue. `#[tokio::main]`
/// parks the main thread inside the tokio scheduler, so `dispatch_sync` to
/// the main queue from any worker thread deadlocks.
///
/// Fix: build the tokio runtime on a background thread, keep the main thread
/// free, then call `dispatch_main()` to spin the GCD main-queue runloop.
#[cfg(all(target_os = "macos", feature = "vz"))]
// qual:allow(complexity) reason: "GCD main-queue entry point: spawn tokio-main thread, block_on macbox::start(), exit via dispatch_async_f trampoline"
fn vz_main() -> ! {
    #[link(name = "System", kind = "dylib")]
    unsafe extern "C" {
        static _dispatch_main_q: std::ffi::c_void;
        fn dispatch_async_f(
            queue: *const std::ffi::c_void,
            context: *mut std::ffi::c_void,
            work: unsafe extern "C" fn(*mut std::ffi::c_void),
        );
        fn dispatch_main() -> !;
    }

    // SAFETY: ctx is a valid Box<i32> allocated below; called exactly once by GCD.
    unsafe extern "C" fn exit_trampoline(ctx: *mut std::ffi::c_void) {
        // SAFETY: ctx was created via Box::into_raw(Box::new(code)) below.
        let code = unsafe { *Box::from_raw(ctx.cast::<i32>()) };
        std::process::exit(code);
    }

    // VZ adapter delegates to macbox::start() which handles the VZ-specific
    // dispatch_sync_f pattern for VM creation on the GCD main queue.
    // Thread spawn failure is fatal with no recovery path.
    #[allow(clippy::expect_used)]
    std::thread::Builder::new()
        .name("tokio-main".into())
        .spawn(move || {
            // Runtime build failure is fatal with no recovery path.
            #[allow(clippy::expect_used)]
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("failed to build tokio runtime");
            let code = match rt.block_on(macbox::start()) {
                Ok(()) => 0i32,
                Err(e) => {
                    eprintln!("miniboxd: fatal: {e:#}");
                    1
                }
            };
            // SAFETY: _dispatch_main_q is a valid dispatch queue; ctx is a
            // heap-allocated i32 owned by exit_trampoline.
            unsafe {
                let ctx = Box::into_raw(Box::new(code)).cast::<std::ffi::c_void>();
                dispatch_async_f(&raw const _dispatch_main_q, ctx, exit_trampoline);
            }
        })
        .expect("failed to spawn tokio-main thread");

    // SAFETY: dispatch_main() is the documented entry point for GCD-based CLI
    // processes on macOS. It does not return.
    unsafe { dispatch_main() }
}

// ── CLI argument parsing ──────────────────────────────────────────────────

/// Parsed command-line arguments for miniboxd.
#[cfg(unix)]
struct CliArgs {
    /// Whether `--restart` was passed: send SIGTERM to any running miniboxd first.
    restart: bool,
    /// Adapter name from `--adapter <name>`, if provided.
    ///
    /// When set, takes precedence over both the `MINIBOX_ADAPTER` environment variable
    /// and the `adapter` field in the daemon config file.
    adapter: Option<String>,
}

/// Parse miniboxd CLI flags from the raw argument list.
///
/// Recognised flags:
/// - `--restart`            — graceful restart mode
/// - `--adapter <name>`     — override adapter selection
///
/// Unknown flags are silently ignored so future flags can be added without
/// breaking existing scripts that may pass extra arguments.
#[cfg(unix)]
fn parse_cli_args(args: &[String]) -> CliArgs {
    let mut restart = false;
    let mut adapter: Option<String> = None;

    let mut i = 1usize; // skip argv[0]
    while i < args.len() {
        match args[i].as_str() {
            "--restart" => {
                restart = true;
            }
            "--adapter" => {
                i += 1;
                if i < args.len() {
                    adapter = Some(args[i].clone());
                } else {
                    eprintln!("miniboxd: --adapter requires a value");
                    std::process::exit(1);
                }
            }
            _ => {
                // Also handle `--adapter=<name>` form.
                if let Some(val) = args[i].strip_prefix("--adapter=") {
                    adapter = Some(val.to_string());
                }
                // Unknown flags are ignored.
            }
        }
        i += 1;
    }

    CliArgs { restart, adapter }
}

// ── Imports (unix only) ───────────────────────────────────────────────────

#[cfg(unix)]
use anyhow::{Context, Result};
#[cfg(unix)]
use minibox::adapters::NoopNetwork;
#[cfg(unix)]
use minibox::adapters::{
    GhcrRegistry, SmolVmFilesystem, SmolVmLimiter, SmolVmRegistry, SmolVmRuntime,
};
#[cfg(unix)]
use minibox::daemon::handler::{ContainerPolicy, HandlerDependencies, PtySessionRegistry};
#[cfg(unix)]
use minibox::daemon::state::{DaemonState, FsCgroupFreezeChecker, KillProcessChecker};
#[cfg(unix)]
use minibox_core::adapters::{HostnameRegistryRouter, LockedImageRegistry};
#[cfg(unix)]
use minibox_core::events::BroadcastEventBroker;
#[cfg(unix)]
use minibox_core::image::ImageStore;
#[cfg(unix)]
use minibox_core::image::gc::{ImageGarbageCollector, ImageGc};
#[cfg(unix)]
use minibox_core::image::lease::DiskLeaseService;
#[cfg(unix)]
use miniboxd::adapter_registry::{self, AdapterSuite};
#[cfg(unix)]
use miniboxd::listener::UnixServerListener;
#[cfg(unix)]
use smolbox::krun::{
    exec::krun_exec_runtime, filesystem::KrunFilesystem, limiter::KrunLimiter,
    registry::KrunRegistry, runtime::KrunRuntime,
};
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::sync::Arc;
#[cfg(unix)]
use tokio::net::UnixListener;
#[cfg(unix)]
use tokio::sync::Mutex as TokioMutex;
#[cfg(unix)]
use tracing::{info, warn};

// Linux-only imports.
// BridgeNetwork is only the fallback when the `cni` feature is off; with `cni`
// enabled the Bridge arm resolves to CniNetworkProvider and this import would
// be orphaned under `-D warnings`.
#[cfg(all(target_os = "linux", not(feature = "cni")))]
use minibox::adapters::network::BridgeNetwork;
#[cfg(target_os = "linux")]
use minibox::adapters::{
    CgroupV2Limiter, DockerHubRegistry, LinuxNamespaceRuntime, NativeImageLoader, OverlayFilesystem,
};
#[cfg(target_os = "linux")]
use minibox::adapters::{CopyFilesystem, NoopLimiter, ProotRuntime};
#[cfg(target_os = "linux")]
use minibox_core::image::registry::RegistryClient;
#[cfg(target_os = "linux")]
use std::path::Path;

// ── Path resolution ───────────────────────────────────────────────────────

/// Resolve data, run, and socket paths for the daemon.
///
/// On macOS, uses `macbox::paths` defaults (~/Library/Application Support,
/// /tmp/minibox). On Linux, uses UID-aware defaults (/var/lib/minibox for
/// root, ~/.minibox/cache for non-root). Environment variables override both.
#[cfg(unix)]
struct DaemonPaths {
    data_dir: PathBuf,
    run_dir: PathBuf,
    socket_path: PathBuf,
    images_dir: PathBuf,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
}

#[cfg(unix)]
fn resolve_paths() -> DaemonPaths {
    // Path resolution lives in `minibox_core::doctor` so `mbx doctor` reports
    // the directories the daemon will actually use, not a re-derivation that
    // can drift. Env overrides are handled inside those functions.
    let data_dir = minibox_core::doctor::resolve_data_dir();
    let run_dir = minibox_core::doctor::resolve_run_dir();

    let socket_path = std::env::var("MINIBOX_SOCKET_PATH")
        .map_or_else(|_| run_dir.join("miniboxd.sock"), PathBuf::from);

    let images_dir = data_dir.join("images");
    let containers_dir = data_dir.join("containers");
    let run_containers_dir = run_dir.join("containers");

    DaemonPaths {
        data_dir,
        run_dir,
        socket_path,
        images_dir,
        containers_dir,
        run_containers_dir,
    }
}

// ── State load + startup reconciliation ──────────────────────────────────

/// Build the shared daemon state: create the image store, load persisted
/// container records, and reconcile stale `Running`/`Paused` records against
/// live host processes (dead or unmonitored PIDs become `Orphaned`).
///
/// Extracted from `run_daemon` so the init path is unit-testable; keep the
/// two in sync — `run_daemon` must obtain its state through this helper.
#[cfg(unix)]
async fn load_state(paths: &DaemonPaths) -> Result<Arc<DaemonState>> {
    let image_store = ImageStore::new(&paths.images_dir).context("creating image store")?;
    let state = Arc::new(DaemonState::new(image_store, &paths.data_dir));
    state.load_from_disk().await;
    state
        .reconcile_on_startup(&KillProcessChecker, &FsCgroupFreezeChecker)
        .await;
    Ok(state)
}

// ── Unified daemon entry point ────────────────────────────────────────────

#[cfg(feature = "otel")]
fn init_daemon_tracing() -> minibox::daemon::telemetry::traces::OtelGuard {
    let otlp_endpoint = std::env::var("MINIBOX_OTLP_ENDPOINT").ok();
    minibox::daemon::telemetry::traces::init_tracing(otlp_endpoint.as_deref())
}
#[cfg(not(feature = "otel"))]
fn init_daemon_tracing() {
    minibox_core::init_tracing();
}

fn select_and_validate_adapter_suite() -> Result<AdapterSuite> {
    let suite = adapter_registry::adapter_from_env().map_err(|e| anyhow::anyhow!("{e}"))?;
    let available = adapter_registry::available_adapter_names();
    info!(
        selected_adapter = %suite,
        available_adapters = ?available,
        "adapter suite selected"
    );

    #[cfg(target_os = "linux")]
    adapter_registry::warn_if_native_without_root();

    #[cfg(target_os = "linux")]
    if suite == AdapterSuite::Native && !nix::unistd::getuid().is_root() {
        anyhow::bail!("miniboxd must run as root (native adapter suite)");
    }

    #[cfg(target_os = "linux")]
    if suite == AdapterSuite::Native {
        migrate_to_supervisor_cgroup();
    }

    Ok(suite)
}

fn prepare_daemon_directories(paths: &DaemonPaths) -> Result<()> {
    const OWNER_RWX_PERMS: u32 = 0o700;
    use std::os::unix::fs::DirBuilderExt;
    for dir in &[
        paths.images_dir.as_path(),
        paths.containers_dir.as_path(),
        paths.run_dir.as_path(),
        paths.run_containers_dir.as_path(),
    ] {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(OWNER_RWX_PERMS)
            .create(dir)
            .with_context(|| format!("creating directory {}", dir.display()))?;
    }
    Ok(())
}

#[cfg(feature = "metrics")]
async fn build_metrics_recorder() -> Result<Arc<dyn minibox_core::domain::MetricsRecorder>> {
    const DEFAULT_METRICS_ADDR: &str = "127.0.0.1:9090";
    let metrics_addr: std::net::SocketAddr = std::env::var("MINIBOX_METRICS_ADDR")
        .unwrap_or_else(|_| DEFAULT_METRICS_ADDR.to_string())
        .parse()
        .context("parsing MINIBOX_METRICS_ADDR")?;
    let recorder = Arc::new(minibox::daemon::telemetry::PrometheusMetricsRecorder::new());
    Ok(
        match minibox::daemon::telemetry::server::run_metrics_server(metrics_addr, recorder.clone())
            .await
        {
            Ok((_addr, _handle)) => {
                info!(addr = %_addr, "metrics server listening");
                recorder as Arc<dyn minibox_core::domain::MetricsRecorder>
            }
            Err(e) => {
                tracing::warn!(addr = %metrics_addr, error = %e, "metrics server failed to bind; continuing without metrics");
                Arc::new(minibox::daemon::telemetry::NoOpMetricsRecorder::new())
            }
        },
    )
}

#[cfg(not(feature = "metrics"))]
async fn build_metrics_recorder() -> Result<Arc<dyn minibox_core::domain::MetricsRecorder>> {
    Ok(Arc::new(
        minibox::daemon::telemetry::NoOpMetricsRecorder::new(),
    ))
}

fn resolve_container_policy(config: &miniboxd::config::DaemonConfig) -> ContainerPolicy {
    let env_policy = ContainerPolicy::from_env();
    ContainerPolicy {
        allow_bind_mounts: config
            .policy
            .allow_bind_mounts
            .unwrap_or(env_policy.allow_bind_mounts),
        allow_privileged: config
            .policy
            .allow_privileged
            .unwrap_or(env_policy.allow_privileged),
        allow_dind: config.policy.allow_dind.unwrap_or(env_policy.allow_dind),
        ..Default::default()
    }
}

fn bind_and_secure_socket(sock_path: &std::path::Path) -> Result<UnixListener> {
    if sock_path.exists() {
        warn!("removing stale socket at {}", sock_path.display());
        std::fs::remove_file(sock_path)
            .with_context(|| format!("removing stale socket {}", sock_path.display()))?;
    }

    let raw_listener = UnixListener::bind(sock_path)
        .with_context(|| format!("binding Unix socket at {}", sock_path.display()))?;

    // SECURITY: Restrict socket permissions; allow overrides for group access.
    {
        use std::os::unix::fs::PermissionsExt;
        const DEFAULT_SOCKET_PERMS: u32 = 0o600;
        let mut mode = DEFAULT_SOCKET_PERMS;
        if let Ok(mode_str) = std::env::var("MINIBOX_SOCKET_MODE") {
            let mode_str = mode_str.trim();
            let mode_str = mode_str.strip_prefix("0o").unwrap_or(mode_str);
            match u32::from_str_radix(mode_str, 8) {
                Ok(parsed) => mode = parsed,
                Err(err) => warn!("invalid MINIBOX_SOCKET_MODE={mode_str}: {err}"),
            }
        }

        if let Ok(group_name) = std::env::var("MINIBOX_SOCKET_GROUP") {
            let group_name = group_name.trim();
            if !group_name.is_empty() {
                if let Some(group) = nix::unistd::Group::from_name(group_name)
                    .with_context(|| format!("looking up group {group_name}"))?
                {
                    nix::unistd::chown(sock_path, None, Some(group.gid))
                        .with_context(|| format!("setting socket group to {group_name}"))?;
                    info!("socket group set to {group_name}");
                } else {
                    warn!("MINIBOX_SOCKET_GROUP={group_name} not found");
                }
            }
        }

        let metadata = std::fs::metadata(sock_path)?;
        let mut permissions = metadata.permissions();
        permissions.set_mode(mode);
        std::fs::set_permissions(sock_path, permissions)
            .with_context(|| format!("setting socket permissions to {mode:04o}"))?;
        info!("socket permissions set to {mode:04o}");
    }

    Ok(raw_listener)
}

fn install_shutdown_signal_handlers() -> Result<impl std::future::Future<Output = ()>> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut sigterm = signal(SignalKind::terminate()).context("SIGTERM handler")?;
    let mut sigint = signal(SignalKind::interrupt()).context("SIGINT handler")?;
    Ok(async move {
        tokio::select! {
            _ = sigterm.recv() => { info!("received SIGTERM, shutting down"); }
            _ = sigint.recv()  => { info!("received SIGINT, shutting down");  }
        }
    })
}

#[cfg(unix)]
// qual:allow(iosp) reason: "daemon bootstrap: config/logging/adapter selection + side-effectful initialization"
async fn run_daemon(config: miniboxd::config::DaemonConfig) -> Result<()> {
    // ── Tracing ──────────────────────────────────────────────────────────
    #[cfg(feature = "otel")]
    let _otel_guard = init_daemon_tracing();
    #[cfg(not(feature = "otel"))]
    init_daemon_tracing();

    info!("miniboxd starting");

    // ── Config ────────────────────────────────────────────────────────────
    info!(
        adapter = ?config.adapter,
        log_level = ?config.log_level,
        "config loaded"
    );

    // ── Adapter suite ────────────────────────────────────────────────────
    // Single source of truth: crates/miniboxd/src/adapter_registry.rs.
    // Reads MINIBOX_ADAPTER env var; auto-selects smolvm→krun when unset.
    // Config file adapter field is injected above when env is unset.
    let suite = select_and_validate_adapter_suite()?;

    // ── Resolve paths (configurable via env vars) ───────────────────────
    let paths = resolve_paths();

    // ── Startup diagnostics ──────────────────────────────────────────────
    #[cfg(target_os = "linux")]
    {
        let cgroup_root = std::env::var("MINIBOX_CGROUP_ROOT")
            .unwrap_or_else(|_| "/sys/fs/cgroup/minibox.slice/miniboxd.service".to_string());
        minibox::daemon::server::log_startup_info(
            &paths.socket_path.display().to_string(),
            &paths.data_dir.display().to_string(),
            &cgroup_root,
        );
    }

    // ── Directories ──────────────────────────────────────────────────────
    prepare_daemon_directories(&paths)?;

    // ── Shared state ─────────────────────────────────────────────────────
    let state = load_state(&paths).await?;
    info!("state loaded from disk and reconciled");

    // ── Image GC ─────────────────────────────────────────────────────────
    let leases_path = paths.data_dir.join("leases.json");
    let lease_service = Arc::new(
        DiskLeaseService::new(leases_path)
            .await
            .context("creating lease service")?,
    );
    let image_gc: Arc<dyn ImageGarbageCollector> =
        Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));

    // ── Event broker ─────────────────────────────────────────────────────
    let event_broker = Arc::new(BroadcastEventBroker::new());

    // ── Metrics ──────────────────────────────────────────────────────────
    let metrics_recorder = build_metrics_recorder().await?;

    // ── Dependency Injection ─────────────────────────────────────────────
    let require_root_auth = suite == AdapterSuite::Native;

    // Build container policy: config file values take precedence, then env
    // vars, then deny-all defaults.
    let policy = resolve_container_policy(&config);
    tracing::info!(
        allow_bind_mounts = policy.allow_bind_mounts,
        allow_privileged = policy.allow_privileged,
        allow_dind = policy.allow_dind,
        "container policy configured (config > env > default)"
    );

    let deps = build_handler_deps(
        suite,
        Arc::clone(&state),
        &paths,
        metrics_recorder.clone(),
        Arc::clone(&event_broker),
        Arc::clone(&image_gc),
        policy,
    )
    .await?;

    info!("dependency injection configured");

    // ── Socket ───────────────────────────────────────────────────────────
    let sock_path = &paths.socket_path;
    let raw_listener = bind_and_secure_socket(sock_path)?;
    info!("listening on {}", sock_path.display());

    // ── Signal handling ──────────────────────────────────────────────────
    let shutdown = install_shutdown_signal_handlers()?;

    let listener = UnixServerListener(raw_listener);

    // ── Optional vsock listener (vz adapter guest-agent mode) ────────────
    // Set only inside a VZ Linux guest (see
    // docs/designs/2026-10-22-vz-efi-boot-design.md): there is no shared
    // filesystem for a Unix socket until the virtiofs shares mount, so the
    // host reaches this same miniboxd binary over AF_VSOCK instead. vsock
    // has no SO_PEERCRED equivalent, so this listener always runs with
    // require_root_auth = false — the guest VM itself is the trust boundary.
    #[cfg(target_os = "linux")]
    if let Ok(port_str) = std::env::var("MINIBOX_VSOCK_PORT") {
        let port: u32 = port_str
            .parse()
            .with_context(|| format!("MINIBOX_VSOCK_PORT={port_str} is not a valid u32"))?;
        let vsock_listener = miniboxd::listener::VsockServerListener::bind(port)
            .context("binding AF_VSOCK listener")?;
        let vsock_state = Arc::clone(&state);
        let vsock_deps = Arc::clone(&deps);
        info!(port, "listening on vsock");
        tokio::spawn(async move {
            let never_shuts_down = std::future::pending::<()>();
            if let Err(e) = minibox::daemon::server::run_server(
                vsock_listener,
                vsock_state,
                vsock_deps,
                false,
                never_shuts_down,
            )
            .await
            {
                tracing::error!("vsock server error: {e:#}");
            }
        });
    }

    // ── Accept loop via run_server ──────────────────────────────────────
    minibox::daemon::server::run_server(listener, state, deps, require_root_auth, shutdown).await?;

    // ── Cleanup ──────────────────────────────────────────────────────────
    if sock_path.exists()
        && let Err(e) = std::fs::remove_file(sock_path)
    {
        warn!(
            path = %sock_path.display(),
            error = %e,
            "daemon: failed to remove socket on shutdown"
        );
    }
    info!("miniboxd stopped");
    Ok(())
}

// ── Handler dependency builders (per adapter suite) ───────────────────────
// Issue #161: centralize adapter registration

#[cfg(unix)]
#[allow(clippy::unused_async)]
// qual:allow(srp) reason: "adapter suite dispatch — params are inherent wiring"
async fn build_handler_deps(
    suite: AdapterSuite,
    state: Arc<DaemonState>,
    paths: &DaemonPaths,
    metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder>,
    event_broker: Arc<BroadcastEventBroker>,
    image_gc: Arc<dyn ImageGarbageCollector>,
    policy: ContainerPolicy,
) -> Result<Arc<HandlerDependencies>> {
    let deps = match suite {
        #[cfg(target_os = "linux")]
        AdapterSuite::Native => {
            let native_network = resolve_native_network()?;
            build_native_handler_dependencies(
                Arc::clone(&state),
                &paths.data_dir,
                paths.containers_dir.clone(),
                paths.run_containers_dir.clone(),
                metrics_recorder,
                event_broker,
                image_gc,
                native_network,
            )
        }
        #[cfg(target_os = "linux")]
        AdapterSuite::Gke => build_gke_handler_dependencies(
            Arc::clone(&state),
            paths.containers_dir.clone(),
            paths.run_containers_dir.clone(),
            metrics_recorder,
            event_broker,
            image_gc,
        ),
        AdapterSuite::Colima => build_colima_handler_dependencies(
            Arc::clone(&state),
            paths.data_dir.clone(),
            paths.containers_dir.clone(),
            paths.run_containers_dir.clone(),
            image_gc,
        ),
        AdapterSuite::SmolVm => build_smolvm_handler_dependencies(
            Arc::clone(&state),
            paths.data_dir.clone(),
            paths.containers_dir.clone(),
            paths.run_containers_dir.clone(),
            metrics_recorder,
            event_broker,
            image_gc,
        ),
        AdapterSuite::Krun => build_krun_handler_dependencies(
            Arc::clone(&state),
            paths.containers_dir.clone(),
            paths.run_containers_dir.clone(),
            metrics_recorder,
            event_broker,
            image_gc,
        ),
        // On macOS, native/gke are not available — the adapter_registry already
        // rejects them, but we need exhaustive match arms.
        #[cfg(not(target_os = "linux"))]
        AdapterSuite::Native | AdapterSuite::Gke => {
            anyhow::bail!("{suite} adapter requires Linux");
        }
        // vz never reaches this dispatch: main() peeks MINIBOX_ADAPTER and
        // diverts to vz_main() (GCD dispatch_main on the OS main thread)
        // before run_daemon()/build_handler_deps ever runs — see vz_main's
        // doc comment for why it can't participate in this unified path.
        AdapterSuite::Vz => {
            unreachable!("vz adapter is dispatched via vz_main() before run_daemon() is called")
        }
    }?;

    // Apply operator-configured policy, overriding the deny-all defaults
    // set by each adapter builder.
    let mut deps_inner = Arc::try_unwrap(deps).unwrap_or_else(|arc| (*arc).clone());
    deps_inner.policy = policy;
    Ok(Arc::new(deps_inner))
}

// ── Network mode (MINIBOX_NETWORK_MODE) ───────────────────────────────────
//
// The accepted set is identical on every platform and feature combination, so
// the enum and its parser carry no feature gates: only the target gate below,
// which folds in `test` so these items exist in the test build on non-Linux
// hosts too, where no provider-construction call site needs them.

/// Network mode requested for the native adapter via `MINIBOX_NETWORK_MODE`.
#[cfg(any(target_os = "linux", test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NetworkMode {
    /// No networking — every container gets a `NoopNetwork`.
    None,
    /// A bridged network: the CNI plugin provider when the `cni` feature is
    /// compiled in, otherwise the built-in bridge provider.
    Bridge,
    /// The host network namespace.
    Host,
    /// A Tailscale tailnet (provider requires the `tailnet` feature).
    Tailnet,
}

#[cfg(any(target_os = "linux", test))]
impl NetworkMode {
    /// Every `MINIBOX_NETWORK_MODE` value the daemon accepts.
    pub const ALL: &[Self] = &[Self::None, Self::Bridge, Self::Host, Self::Tailnet];

    /// The string identifier for this mode (matches `MINIBOX_NETWORK_MODE`).
    const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Bridge => "bridge",
            Self::Host => "host",
            Self::Tailnet => "tailnet",
        }
    }
}

#[cfg(any(target_os = "linux", test))]
impl std::fmt::Display for NetworkMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `MINIBOX_NETWORK_MODE` value used when the variable is unset.
#[cfg(any(target_os = "linux", test))]
const DEFAULT_NETWORK_MODE: &str = "none";

/// Parse a `MINIBOX_NETWORK_MODE` value into a [`NetworkMode`].
///
/// Matching is exact and case-sensitive. An unrecognized value — including the
/// empty string — is a hard error naming the rejected value and the valid set;
/// it never degrades to [`NetworkMode::None`], so a typo in a unit file or
/// systemd drop-in surfaces at startup instead of silently isolating every
/// container's network.
#[cfg(any(target_os = "linux", test))]
fn parse_network_mode(value: &str) -> Result<NetworkMode, UnknownNetworkModeError> {
    match value {
        "none" => Ok(NetworkMode::None),
        "bridge" => Ok(NetworkMode::Bridge),
        "host" => Ok(NetworkMode::Host),
        "tailnet" => Ok(NetworkMode::Tailnet),
        _ => Err(UnknownNetworkModeError {
            requested: value.to_string(),
        }),
    }
}

/// Raised when `MINIBOX_NETWORK_MODE` holds a value the daemon does not accept.
#[cfg(any(target_os = "linux", test))]
#[derive(Debug, Clone)]
struct UnknownNetworkModeError {
    /// The rejected value, echoed back for the operator.
    requested: String,
}

#[cfg(any(target_os = "linux", test))]
impl std::fmt::Display for UnknownNetworkModeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let valid: Vec<&str> = NetworkMode::ALL
            .iter()
            .copied()
            .map(NetworkMode::as_str)
            .collect();
        write!(
            f,
            "unknown MINIBOX_NETWORK_MODE value {:?}. Valid options: {}",
            self.requested,
            valid.join(", ")
        )
    }
}

#[cfg(any(target_os = "linux", test))]
impl std::error::Error for UnknownNetworkModeError {}

// ── Native adapter (Linux only) ──────────────────────────────────────────

#[cfg(target_os = "linux")]
// qual:allow(iosp) reason: "env-based adapter selection: reads env + constructs providers"
fn resolve_native_network() -> Result<Arc<dyn minibox_core::domain::NetworkProvider>> {
    let raw =
        std::env::var("MINIBOX_NETWORK_MODE").unwrap_or_else(|_| DEFAULT_NETWORK_MODE.to_string());
    let mode = parse_network_mode(&raw)?;
    info!(network_mode = %mode, "network provider selected");
    match mode {
        #[cfg(feature = "cni")]
        NetworkMode::Bridge => {
            let cni_path =
                std::env::var("MINIBOX_CNI_PATH").unwrap_or_else(|_| "/opt/cni/bin".to_string());
            let cni_path: Vec<std::path::PathBuf> = std::env::split_paths(&cni_path).collect();
            let config_dir = std::env::var("MINIBOX_CNI_CONFIG_DIR")
                .unwrap_or_else(|_| "/etc/cni/net.d".to_string());
            Ok(Arc::new(minibox::adapters::cni::CniNetworkProvider::new(
                cni_path,
                std::path::PathBuf::from(config_dir),
            )))
        }
        #[cfg(not(feature = "cni"))]
        NetworkMode::Bridge => Ok(Arc::new(
            BridgeNetwork::new().context("BridgeNetwork init failed")?,
        )),
        NetworkMode::Host => Ok(Arc::new(minibox::adapters::network::HostNetwork::new())),
        // `tailnet` parses on every build so an existing deployment config does not
        // start failing at startup, but the provider lives in the external `tailbox`
        // crate, which is not a dependency of this workspace. Report that plainly
        // rather than quietly handing back a NoopNetwork the operator did not ask
        // for. See the Features table in this crate's README.
        NetworkMode::Tailnet => Err(anyhow::anyhow!(
            "MINIBOX_NETWORK_MODE=tailnet is unavailable: the tailbox provider is not \
             integrated in this build"
        )),
        NetworkMode::None => Ok(Arc::new(NoopNetwork::new())),
    }
}

#[cfg(target_os = "linux")]
#[allow(clippy::too_many_arguments)]
// qual:allow(srp) reason: "native adapter wiring — all params needed for HandlerDependencies"
fn build_native_handler_dependencies(
    state: Arc<DaemonState>,
    data_dir: &Path,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
    metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder>,
    event_broker: Arc<BroadcastEventBroker>,
    image_gc: Arc<dyn ImageGarbageCollector>,
    native_network: Arc<dyn minibox_core::domain::NetworkProvider>,
) -> Result<Arc<HandlerDependencies>> {
    let registry_router = Arc::new(HostnameRegistryRouter::new(
        Arc::new(LockedImageRegistry::new(Arc::new(
            DockerHubRegistry::new(Arc::clone(&state.image_store))
                .context("creating Docker Hub registry adapter")?,
        ))),
        [(
            "ghcr.io",
            Arc::new(LockedImageRegistry::new(Arc::new(
                GhcrRegistry::new(Arc::clone(&state.image_store))
                    .context("creating GHCR registry adapter")?,
            ))) as minibox_core::domain::DynImageRegistry,
        )],
    ));
    let commit_adapter = minibox::adapters::commit::overlay_commit_adapter(
        Arc::clone(&state.image_store),
        Arc::clone(&state) as minibox::container_state::StateHandle,
    );
    let filesystem = Arc::new(OverlayFilesystem::new_with_base(data_dir.join("images")));
    let runtime = Arc::new(LinuxNamespaceRuntime::new());
    let image_builder = minibox::adapters::builder::minibox_image_builder(
        Arc::clone(&state.image_store),
        data_dir.to_path_buf(),
        Arc::clone(&filesystem) as minibox_core::domain::DynFilesystemProvider,
        Arc::clone(&runtime) as minibox_core::domain::DynContainerRuntime,
        Arc::clone(&registry_router) as minibox_core::domain::DynRegistryRouter,
    );
    let image_pusher = minibox::adapters::push::oci_push_adapter(
        RegistryClient::new().context("creating OCI push registry client")?,
        Arc::clone(&state.image_store),
    );

    Ok(Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            registry_router,
            image_loader: Arc::new(NativeImageLoader::new(Arc::clone(&state.image_store))),
            image_gc,
            image_store: Arc::clone(&state.image_store),
        },
        lifecycle: minibox::daemon::handler::LifecycleDeps {
            filesystem,
            resource_limiter: Arc::new(CgroupV2Limiter::new()),
            runtime,
            network_provider: native_network,
            containers_base: containers_dir,
            run_containers_base: run_containers_dir,
        },
        exec: minibox::daemon::handler::ExecDeps {
            exec_runtime: Some(minibox::adapters::exec::native_exec_runtime(
                Arc::clone(&state) as minibox::container_state::StateHandle,
            )),
            pty_sessions: Arc::new(TokioMutex::new(PtySessionRegistry::default())),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: Some(image_pusher),
            commit_adapter: Some(commit_adapter),
            image_builder: Some(image_builder),
        },
        events: minibox::daemon::handler::EventDeps {
            event_sink: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSink>,
            event_source: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSource>,
            metrics: metrics_recorder,
        },
        policy: ContainerPolicy::default(),
        execution_policy: None,
        // `VmCheckpoint` is a no-op for every adapter today: no adapter
        // implements the port, so `mbx snapshot save|restore|list` fails with
        // "not supported by this adapter" instead of pretending to persist state.
        checkpoint: Arc::new(minibox_core::domain::NoopVmCheckpoint),
    }))
}

// ── GKE adapter (Linux only) ─────────────────────────────────────────────

#[cfg(target_os = "linux")]
// qual:allow(srp) reason: "GKE adapter wiring"
fn build_gke_handler_dependencies(
    state: Arc<DaemonState>,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
    metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder>,
    event_broker: Arc<BroadcastEventBroker>,
    image_gc: Arc<dyn ImageGarbageCollector>,
) -> Result<Arc<HandlerDependencies>> {
    let registry_router = Arc::new(HostnameRegistryRouter::new(
        Arc::new(LockedImageRegistry::new(Arc::new(
            DockerHubRegistry::new(Arc::clone(&state.image_store))
                .context("creating Docker Hub registry adapter")?,
        ))),
        [(
            "ghcr.io",
            Arc::new(LockedImageRegistry::new(Arc::new(
                GhcrRegistry::new(Arc::clone(&state.image_store))
                    .context("creating GHCR registry adapter")?,
            ))) as minibox_core::domain::DynImageRegistry,
        )],
    ));
    let proot_runtime =
        ProotRuntime::from_env().context("initialising proot runtime for GKE adapter")?;
    let image_pusher = minibox::adapters::push::oci_push_adapter(
        RegistryClient::new().context("creating OCI push registry client for GKE adapter")?,
        Arc::clone(&state.image_store),
    );
    Ok(Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            registry_router,
            image_loader: Arc::new(NativeImageLoader::new(Arc::clone(&state.image_store))),
            image_gc,
            image_store: Arc::clone(&state.image_store),
        },
        lifecycle: minibox::daemon::handler::LifecycleDeps {
            filesystem: Arc::new(CopyFilesystem::new()),
            resource_limiter: Arc::new(NoopLimiter::new()),
            runtime: Arc::new(proot_runtime),
            network_provider: Arc::new(NoopNetwork::new()),
            containers_base: containers_dir,
            run_containers_base: run_containers_dir,
        },
        exec: minibox::daemon::handler::ExecDeps {
            exec_runtime: None,
            pty_sessions: Arc::new(TokioMutex::new(PtySessionRegistry::default())),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: Some(image_pusher),
            commit_adapter: None,
            image_builder: None,
        },
        events: minibox::daemon::handler::EventDeps {
            event_sink: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSink>,
            event_source: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSource>,
            metrics: metrics_recorder,
        },
        policy: ContainerPolicy::default(),
        execution_policy: None,
        // `VmCheckpoint` is a no-op for every adapter today: no adapter
        // implements the port, so `mbx snapshot save|restore|list` fails with
        // "not supported by this adapter" instead of pretending to persist state.
        checkpoint: Arc::new(minibox_core::domain::NoopVmCheckpoint),
    }))
}

// ── Colima adapter (cross-platform) ──────────────────────────────────────

#[cfg(unix)]
fn build_colima_handler_dependencies(
    state: Arc<DaemonState>,
    data_dir: PathBuf,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
    image_gc: Arc<dyn ImageGarbageCollector>,
) -> Result<Arc<HandlerDependencies>> {
    use minibox::adapters::{LimaExecutor, LimaSpawner, privileged_command};

    // privileged_command drops back to $SUDO_USER when miniboxd runs as root
    // (via sudo) — both `colima` and `limactl` refuse to run as root and look
    // for VM state under the invoking user's home, not root's. A previous
    // version of this closure called `colima ssh` directly as root, which
    // always failed with "colima not running" regardless of actual VM state.
    let executor: LimaExecutor = Arc::new(move |args: &[&str]| {
        let output = privileged_command("colima")
            .arg("ssh")
            .arg("--")
            .args(args)
            .output()
            .map_err(|e| anyhow::anyhow!("colima ssh exec failed: {e}"))?;
        if !output.status.success() {
            return Err(anyhow::anyhow!(
                "limactl command failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    });

    let spawner: LimaSpawner = Arc::new(move |args: &[&str]| {
        privileged_command("colima")
            .arg("ssh")
            .arg("--")
            .args(args)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::inherit())
            .spawn()
            .map_err(|e| anyhow::anyhow!("colima ssh spawn failed: {e}"))
    });

    macbox::build_colima_handler_dependencies(
        state,
        data_dir,
        containers_dir,
        run_containers_dir,
        image_gc,
        executor,
        spawner,
    )
}

// ── SmolVM adapter (cross-platform) ──────────────────────────────────────

#[cfg(unix)]
// qual:allow(srp) reason: "smolvm adapter wiring"
fn build_smolvm_handler_dependencies(
    state: Arc<DaemonState>,
    data_dir: PathBuf,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
    metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder>,
    event_broker: Arc<BroadcastEventBroker>,
    image_gc: Arc<dyn ImageGarbageCollector>,
) -> Result<Arc<HandlerDependencies>> {
    let smolvm_registry = Arc::new(SmolVmRegistry::new(Arc::clone(&state.image_store))?);
    let image_loader = Arc::clone(&smolvm_registry) as minibox_core::domain::DynImageLoader;
    let default_registry: minibox_core::domain::DynImageRegistry =
        Arc::new(LockedImageRegistry::new(
            Arc::clone(&smolvm_registry) as minibox_core::domain::DynImageRegistry
        ));
    let ghcr: minibox_core::domain::DynImageRegistry = Arc::new(LockedImageRegistry::new(
        Arc::clone(&smolvm_registry) as minibox_core::domain::DynImageRegistry,
    ));
    let registry_router = Arc::new(HostnameRegistryRouter::new(
        default_registry,
        [("ghcr.io", ghcr)],
    ));
    let filesystem = Arc::new(SmolVmFilesystem::new());
    let runtime = Arc::new(SmolVmRuntime::new());
    let image_builder = minibox::adapters::builder::minibox_image_builder(
        Arc::clone(&state.image_store),
        data_dir,
        Arc::clone(&filesystem) as minibox_core::domain::DynFilesystemProvider,
        Arc::clone(&runtime) as minibox_core::domain::DynContainerRuntime,
        Arc::clone(&registry_router) as minibox_core::domain::DynRegistryRouter,
    );
    Ok(Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            registry_router,
            image_loader,
            image_gc,
            image_store: Arc::clone(&state.image_store),
        },
        lifecycle: minibox::daemon::handler::LifecycleDeps {
            filesystem,
            resource_limiter: Arc::new(SmolVmLimiter::new()),
            runtime,
            network_provider: Arc::new(NoopNetwork::new()),
            containers_base: containers_dir,
            run_containers_base: run_containers_dir,
        },
        exec: minibox::daemon::handler::ExecDeps {
            exec_runtime: None,
            pty_sessions: Arc::new(TokioMutex::new(PtySessionRegistry::default())),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: None,
            commit_adapter: None,
            image_builder: Some(image_builder),
        },
        events: minibox::daemon::handler::EventDeps {
            event_sink: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSink>,
            event_source: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSource>,
            metrics: metrics_recorder,
        },
        policy: ContainerPolicy::default(),
        execution_policy: None,
        // `VmCheckpoint` is a no-op for every adapter today: no adapter
        // implements the port, so `mbx snapshot save|restore|list` fails with
        // "not supported by this adapter" instead of pretending to persist state.
        checkpoint: Arc::new(minibox_core::domain::NoopVmCheckpoint),
    }))
}

// ── Krun adapter (cross-platform) ────────────────────────────────────────

#[cfg(unix)]
// qual:allow(srp) reason: "krun adapter wiring"
fn build_krun_handler_dependencies(
    state: Arc<DaemonState>,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
    metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder>,
    event_broker: Arc<BroadcastEventBroker>,
    image_gc: Arc<dyn ImageGarbageCollector>,
) -> Result<Arc<HandlerDependencies>> {
    let registry = Arc::new(
        KrunRegistry::new(Arc::clone(&state.image_store))
            .context("creating krun registry adapter")?,
    );
    let registry_port: minibox_core::domain::DynImageRegistry =
        Arc::new(LockedImageRegistry::new(registry));
    let ghcr: minibox_core::domain::DynImageRegistry =
        Arc::new(LockedImageRegistry::new(Arc::new(
            GhcrRegistry::new(Arc::clone(&state.image_store))
                .context("creating GHCR registry adapter for krun")?,
        )));
    let krun_runtime = Arc::new(KrunRuntime::new());

    Ok(Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            registry_router: Arc::new(HostnameRegistryRouter::new(
                registry_port,
                [("ghcr.io", ghcr)],
            )),
            image_loader: Arc::new(minibox::daemon::handler::NoopImageLoader),
            image_gc,
            image_store: Arc::clone(&state.image_store),
        },
        lifecycle: minibox::daemon::handler::LifecycleDeps {
            filesystem: Arc::new(KrunFilesystem::new()),
            resource_limiter: Arc::new(KrunLimiter::new()),
            runtime: Arc::clone(&krun_runtime) as minibox_core::domain::DynContainerRuntime,
            network_provider: Arc::new(NoopNetwork::new()),
            containers_base: containers_dir,
            run_containers_base: run_containers_dir,
        },
        exec: minibox::daemon::handler::ExecDeps {
            exec_runtime: Some(krun_exec_runtime(
                Arc::clone(&krun_runtime),
                Arc::clone(&state) as minibox::container_state::StateHandle,
            )),
            pty_sessions: Arc::new(TokioMutex::new(PtySessionRegistry::default())),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: None,
            commit_adapter: None,
            image_builder: None,
        },
        events: minibox::daemon::handler::EventDeps {
            event_sink: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSink>,
            event_source: Arc::clone(&event_broker) as Arc<dyn minibox_core::events::EventSource>,
            metrics: metrics_recorder,
        },
        policy: ContainerPolicy::default(),
        execution_policy: None,
        // `VmCheckpoint` is a no-op for every adapter today: no adapter
        // implements the port, so `mbx snapshot save|restore|list` fails with
        // "not supported by this adapter" instead of pretending to persist state.
        checkpoint: Arc::new(minibox_core::domain::NoopVmCheckpoint),
    }))
}

// ── Cgroup self-migration (Linux only) ────────────────────────────────────

#[cfg(target_os = "linux")]
fn migrate_to_supervisor_cgroup() {
    use std::fs;
    use tracing::{debug, warn};

    let cgroup_entry = match fs::read_to_string("/proc/self/cgroup") {
        Ok(s) => s,
        Err(e) => {
            warn!("could not read /proc/self/cgroup, skipping self-migration: {e}");
            return;
        }
    };

    let cgroup_path = if let Some(p) = cgroup_entry.lines().find_map(|l| l.strip_prefix("0::")) {
        p.trim().to_string()
    } else {
        warn!("no cgroup v2 entry in /proc/self/cgroup, skipping self-migration");
        return;
    };

    if cgroup_path.ends_with("/supervisor") {
        debug!("already in supervisor cgroup, skipping self-migration");
        return;
    }

    let cgroupfs = PathBuf::from("/sys/fs/cgroup");
    let relative = cgroup_path.strip_prefix('/').unwrap_or(&cgroup_path);
    let supervisor_dir = cgroupfs.join(relative).join("supervisor");

    if let Err(e) = fs::create_dir_all(&supervisor_dir) {
        warn!(
            "could not create supervisor cgroup at {}: {e}",
            supervisor_dir.display()
        );
        return;
    }

    let procs_file = supervisor_dir.join("cgroup.procs");
    let pid = std::process::id().to_string();
    if let Err(e) = fs::write(&procs_file, &pid) {
        warn!("could not migrate to supervisor cgroup: {e}");
        return;
    }

    info!(
        "migrated to supervisor cgroup at {}",
        supervisor_dir.display()
    );
}

// ── Tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::*;

    #[cfg(unix)]
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    #[cfg(unix)]
    fn other_miniboxd_pids_excludes_own_pid() {
        let pids = other_miniboxd_pids("111\n222\n333\n", 222);
        assert_eq!(pids, vec![111, 333]);
    }

    #[test]
    #[cfg(unix)]
    fn other_miniboxd_pids_empty_when_only_self_found() {
        // Regression: `pkill -x miniboxd` previously matched this process's
        // own PID too (same name, no self-exclusion), which would have sent
        // SIGTERM to the very instance calling graceful_restart.
        let pids = other_miniboxd_pids("42\n", 42);
        assert_eq!(pids, Vec::<i32>::new());
    }

    #[test]
    #[cfg(unix)]
    fn other_miniboxd_pids_ignores_malformed_lines() {
        let pids = other_miniboxd_pids("111\n\nnot-a-pid\n222\n", 999);
        assert_eq!(pids, vec![111, 222]);
    }

    #[test]
    #[cfg(unix)]
    fn other_miniboxd_pids_empty_on_empty_input() {
        assert_eq!(other_miniboxd_pids("", 1), Vec::<i32>::new());
    }

    #[test]
    #[cfg(unix)]
    fn bridge_str_env_sets_unset_var() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::remove_var("MINIBOX_TEST_BRIDGE_STR");
        }
        bridge_str_env(Some("value"), "MINIBOX_TEST_BRIDGE_STR");
        let result = std::env::var("MINIBOX_TEST_BRIDGE_STR");
        unsafe {
            std::env::remove_var("MINIBOX_TEST_BRIDGE_STR");
        }
        assert_eq!(result, Ok("value".to_string()));
    }

    #[test]
    #[cfg(unix)]
    fn bridge_str_env_does_not_override_already_set_var() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::set_var("MINIBOX_TEST_BRIDGE_STR", "existing");
        }
        bridge_str_env(Some("value"), "MINIBOX_TEST_BRIDGE_STR");
        let result = std::env::var("MINIBOX_TEST_BRIDGE_STR");
        unsafe {
            std::env::remove_var("MINIBOX_TEST_BRIDGE_STR");
        }
        assert_eq!(result, Ok("existing".to_string()));
    }

    #[test]
    #[cfg(unix)]
    fn bridge_str_env_noop_when_value_none() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::remove_var("MINIBOX_TEST_BRIDGE_STR");
        }
        bridge_str_env(None, "MINIBOX_TEST_BRIDGE_STR");
        let result = std::env::var("MINIBOX_TEST_BRIDGE_STR");
        assert!(result.is_err());
    }

    #[test]
    #[cfg(unix)]
    fn bridge_path_env_sets_unset_var_from_path() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::remove_var("MINIBOX_TEST_BRIDGE_PATH");
        }
        let path = PathBuf::from("/tmp/bridge-test");
        bridge_path_env(Some(path.as_path()), "MINIBOX_TEST_BRIDGE_PATH");
        let result = std::env::var("MINIBOX_TEST_BRIDGE_PATH");
        unsafe {
            std::env::remove_var("MINIBOX_TEST_BRIDGE_PATH");
        }
        assert_eq!(result, Ok("/tmp/bridge-test".to_string()));
    }

    #[test]
    #[cfg(unix)]
    fn resolve_data_dir_non_root_uses_home() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::remove_var("MINIBOX_DATA_DIR");
            std::env::set_var("HOME", "/home/testuser");
        }
        let dir = minibox_core::doctor::resolve_data_dir_for_uid(1000);
        unsafe {
            std::env::remove_var("HOME");
        }
        assert_eq!(dir, PathBuf::from("/home/testuser/.minibox/cache"));
    }

    #[test]
    #[cfg(unix)]
    fn resolve_data_dir_root_uses_var_lib() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::remove_var("MINIBOX_DATA_DIR");
        }
        let dir = minibox_core::doctor::resolve_data_dir_for_uid(0);
        assert_eq!(dir, PathBuf::from("/var/lib/minibox"));
    }

    #[test]
    #[cfg(unix)]
    fn resolve_data_dir_env_override_takes_precedence() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::set_var("MINIBOX_DATA_DIR", "/custom/path");
        }
        let dir_non_root = minibox_core::doctor::resolve_data_dir_for_uid(1000);
        let dir_root = minibox_core::doctor::resolve_data_dir_for_uid(0);
        unsafe {
            std::env::remove_var("MINIBOX_DATA_DIR");
        }
        assert_eq!(dir_non_root, PathBuf::from("/custom/path"));
        assert_eq!(dir_root, PathBuf::from("/custom/path"));
    }

    #[test]
    #[cfg(unix)]
    fn resolve_paths_uses_env_overrides() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::set_var("MINIBOX_DATA_DIR", "/test/data");
            std::env::set_var("MINIBOX_RUN_DIR", "/test/run");
            std::env::set_var("MINIBOX_SOCKET_PATH", "/test/run/custom.sock");
        }
        let paths = resolve_paths();
        unsafe {
            std::env::remove_var("MINIBOX_DATA_DIR");
            std::env::remove_var("MINIBOX_RUN_DIR");
            std::env::remove_var("MINIBOX_SOCKET_PATH");
        }
        assert_eq!(paths.data_dir, PathBuf::from("/test/data"));
        assert_eq!(paths.run_dir, PathBuf::from("/test/run"));
        assert_eq!(paths.socket_path, PathBuf::from("/test/run/custom.sock"));
        assert_eq!(paths.images_dir, PathBuf::from("/test/data/images"));
        assert_eq!(paths.containers_dir, PathBuf::from("/test/data/containers"));
        assert_eq!(
            paths.run_containers_dir,
            PathBuf::from("/test/run/containers")
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn resolve_paths_macos_defaults() {
        let _guard = ENV_LOCK.lock().expect("acquire ENV_LOCK");
        unsafe {
            std::env::remove_var("MINIBOX_DATA_DIR");
            std::env::remove_var("MINIBOX_RUN_DIR");
            std::env::remove_var("MINIBOX_SOCKET_PATH");
        }
        let paths = resolve_paths();
        // On macOS, defaults come from macbox::paths
        assert_eq!(paths.run_dir, PathBuf::from("/tmp/minibox"));
        assert!(
            paths.data_dir.to_string_lossy().contains("minibox"),
            "macOS data_dir should contain minibox"
        );
    }

    /// PID far above any platform pid_max (Linux default 4194304, macOS
    /// ~99999) so `kill(pid, 0)` deterministically reports ESRCH.
    #[cfg(unix)]
    const DEAD_PID: u32 = 999_999_999;

    /// Minimal persisted state.json with one container record.
    #[cfg(unix)]
    fn write_state_json(data_dir: &std::path::Path, id: &str, state: &str, pid: u32) {
        let json = format!(
            r#"{{
  "{id}": {{
    "info": {{
      "id": "{id}",
      "image": "alpine:latest",
      "command": "/bin/sh",
      "state": "{state}",
      "created_at": "2026-01-01T00:00:00Z",
      "pid": {pid}
    }},
    "pid": {pid},
    "rootfs_path": "/mock/rootfs",
    "cgroup_path": "/mock/cgroup",
    "post_exit_hooks": []
  }}
}}"#
        );
        std::fs::write(data_dir.join("state.json"), json).expect("write state.json");
    }

    #[cfg(unix)]
    fn test_paths(root: &std::path::Path) -> DaemonPaths {
        DaemonPaths {
            data_dir: root.to_path_buf(),
            run_dir: root.join("run"),
            socket_path: root.join("run/miniboxd.sock"),
            images_dir: root.join("images"),
            containers_dir: root.join("containers"),
            run_containers_dir: root.join("run/containers"),
        }
    }

    /// The daemon init path (`load_state`) must reconcile a persisted
    /// "Running" record whose PID is gone into "Orphaned" — the MoA H6
    /// regression was that `run_daemon` loaded state but never called
    /// `reconcile_on_startup`.
    #[tokio::test]
    #[cfg(unix)]
    async fn load_state_reconciles_running_record_with_dead_pid() {
        let tmp = tempfile::TempDir::new().expect("create temp dir");
        write_state_json(tmp.path(), "run-dead", "Running", DEAD_PID);

        let state = load_state(&test_paths(tmp.path()))
            .await
            .expect("load_state");

        let containers = state.list_containers().await;
        assert_eq!(containers.len(), 1, "expected one loaded record");
        assert_eq!(
            containers[0].state, "Orphaned",
            "dead-PID Running record must be reconciled to Orphaned"
        );
        assert_eq!(containers[0].pid, None, "stale PID must be cleared");
    }

    /// A persisted "Paused" record with a dead PID must also be orphaned by
    /// the init path.
    #[tokio::test]
    #[cfg(unix)]
    async fn load_state_reconciles_paused_record_with_dead_pid() {
        let tmp = tempfile::TempDir::new().expect("create temp dir");
        write_state_json(tmp.path(), "run-paused", "Paused", DEAD_PID);

        let state = load_state(&test_paths(tmp.path()))
            .await
            .expect("load_state");

        let containers = state.list_containers().await;
        assert_eq!(containers.len(), 1, "expected one loaded record");
        assert_eq!(
            containers[0].state, "Orphaned",
            "dead-PID Paused record must be reconciled to Orphaned"
        );
    }

    #[tokio::test]
    #[cfg(target_os = "linux")]
    async fn native_suite_wires_local_push_commit_and_build_adapters() {
        let temp_dir = tempfile::TempDir::new().expect("create temp dir");
        let data_dir = temp_dir.path().to_path_buf();
        let images_dir = data_dir.join("images");
        std::fs::create_dir_all(&images_dir).expect("create images dir");
        let image_store = ImageStore::new(&images_dir).expect("create ImageStore");
        let state = Arc::new(DaemonState::new(image_store, &data_dir));

        let lease_service = Arc::new(
            DiskLeaseService::new(data_dir.join("leases.json"))
                .await
                .expect("create DiskLeaseService"),
        );
        let image_gc: Arc<dyn ImageGarbageCollector> =
            Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));
        let event_broker = Arc::new(BroadcastEventBroker::new());
        let metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder> =
            Arc::new(minibox::daemon::telemetry::NoOpMetricsRecorder::new());
        let native_network: Arc<dyn minibox_core::domain::NetworkProvider> =
            Arc::new(NoopNetwork::new());

        let deps = build_native_handler_dependencies(
            Arc::clone(&state),
            &data_dir,
            data_dir.join("containers"),
            data_dir.join("run/containers"),
            metrics_recorder,
            event_broker,
            image_gc,
            native_network,
        )
        .expect("build native handler dependencies");

        assert!(
            deps.build.image_pusher.is_some(),
            "native suite should wire image push"
        );
        assert!(
            deps.build.commit_adapter.is_some(),
            "native suite should wire container commit"
        );
        assert!(
            deps.build.image_builder.is_some(),
            "native suite should wire image build"
        );
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn krun_suite_wires_krun_adapters() {
        let temp_dir = tempfile::TempDir::new().expect("create temp dir");
        let data_dir = temp_dir.path().to_path_buf();
        let images_dir = data_dir.join("images");
        std::fs::create_dir_all(&images_dir).expect("create images dir");
        let image_store = ImageStore::new(&images_dir).expect("create ImageStore");
        let state = Arc::new(DaemonState::new(image_store, &data_dir));
        let lease_service = Arc::new(
            DiskLeaseService::new(data_dir.join("leases.json"))
                .await
                .expect("create DiskLeaseService"),
        );
        let image_gc: Arc<dyn ImageGarbageCollector> =
            Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));

        let event_broker = Arc::new(BroadcastEventBroker::new());
        let metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder> =
            Arc::new(minibox::daemon::telemetry::NoOpMetricsRecorder::new());
        let deps = build_krun_handler_dependencies(
            state,
            data_dir.join("containers"),
            data_dir.join("run/containers"),
            metrics_recorder,
            event_broker,
            image_gc,
        )
        .expect("build krun handler dependencies");

        // Krun has no build adapters
        assert!(deps.build.image_pusher.is_none());
        assert!(deps.build.commit_adapter.is_none());
        assert!(deps.build.image_builder.is_none());
    }

    #[tokio::test]
    #[cfg(unix)]
    async fn smolvm_suite_wires_smolvm_adapters() {
        let temp_dir = tempfile::TempDir::new().expect("create temp dir");
        let data_dir = temp_dir.path().to_path_buf();
        let images_dir = data_dir.join("images");
        std::fs::create_dir_all(&images_dir).expect("create images dir");
        let image_store = ImageStore::new(&images_dir).expect("create ImageStore");
        let state = Arc::new(DaemonState::new(image_store, &data_dir));
        let lease_service = Arc::new(
            DiskLeaseService::new(data_dir.join("leases.json"))
                .await
                .expect("create DiskLeaseService"),
        );
        let image_gc: Arc<dyn ImageGarbageCollector> =
            Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));
        let event_broker = Arc::new(BroadcastEventBroker::new());
        let metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder> =
            Arc::new(minibox::daemon::telemetry::NoOpMetricsRecorder::new());

        let deps = build_smolvm_handler_dependencies(
            state,
            data_dir.clone(),
            data_dir.join("containers"),
            data_dir.join("run/containers"),
            metrics_recorder,
            event_broker,
            image_gc,
        )
        .expect("build smolvm handler dependencies");

        assert!(deps.build.image_pusher.is_none());
        let image_ref = minibox_core::image::reference::ImageRef::parse("library/foo:latest")
            .expect("parse image ref");
        let routed = deps.image.registry_router.route(&image_ref);
        assert!(
            routed
                .as_any()
                .is::<minibox_core::adapters::LockedImageRegistry>(),
            "smolvm suite must route run cache checks and pulls through LockedImageRegistry wrapping SmolVmRegistry"
        );
    }

    #[tokio::test]
    #[cfg(target_os = "linux")]
    async fn gke_suite_wires_oci_image_pusher() {
        let temp_dir = tempfile::TempDir::new().expect("create temp dir");
        let data_dir = temp_dir.path().to_path_buf();
        let images_dir = data_dir.join("images");
        std::fs::create_dir_all(&images_dir).expect("create images dir");
        let image_store = ImageStore::new(&images_dir).expect("create ImageStore");
        let state = Arc::new(DaemonState::new(image_store, &data_dir));
        let lease_service = Arc::new(
            DiskLeaseService::new(data_dir.join("leases.json"))
                .await
                .expect("create DiskLeaseService"),
        );
        let image_gc: Arc<dyn ImageGarbageCollector> =
            Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));
        let event_broker = Arc::new(BroadcastEventBroker::new());
        let metrics_recorder: Arc<dyn minibox_core::domain::MetricsRecorder> =
            Arc::new(minibox::daemon::telemetry::NoOpMetricsRecorder::new());

        let deps = match build_gke_handler_dependencies(
            Arc::clone(&state),
            data_dir.join("containers"),
            data_dir.join("run/containers"),
            metrics_recorder,
            event_broker,
            image_gc,
        ) {
            Ok(d) => d,
            Err(e) if e.to_string().contains("proot") => {
                eprintln!("SKIPPED: proot not available: {e}");
                return;
            }
            Err(e) => panic!("gke deps: {e}"),
        };

        assert!(
            deps.build.image_pusher.is_some(),
            "gke suite should wire OCI image pusher"
        );
        // GKE uses CopyFilesystem — overlay commit is not available
        assert!(deps.build.commit_adapter.is_none());
        // No image builder wired for GKE
        assert!(deps.build.image_builder.is_none());
    }
}

// ── Policy resolution tests ───────────────────────────────────────────────

#[cfg(all(unix, test))]
mod policy_tests {
    use super::*;
    use miniboxd::config::{DaemonConfig, PolicyConfig};

    static POLICY_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// When config explicitly sets both policy fields, those values are used
    /// and the env-var defaults are ignored.
    #[test]
    fn config_policy_overrides_env_defaults() {
        let _guard = POLICY_ENV_LOCK.lock().expect("POLICY_ENV_LOCK poisoned");
        // Ensure env vars do not interfere.
        unsafe {
            std::env::remove_var("MINIBOX_ALLOW_BIND_MOUNTS");
            std::env::remove_var("MINIBOX_ALLOW_PRIVILEGED");
        }

        let config = DaemonConfig {
            policy: PolicyConfig {
                allow_bind_mounts: Some(true),
                allow_privileged: Some(true),
                ..Default::default()
            },
            ..Default::default()
        };

        let policy = resolve_container_policy(&config);
        assert!(
            policy.allow_bind_mounts,
            "config allow_bind_mounts=true must propagate to resolved policy"
        );
        assert!(
            policy.allow_privileged,
            "config allow_privileged=true must propagate to resolved policy"
        );
    }

    /// When config fields are None, the policy falls through to the env-var
    /// (or deny-all) defaults, not to `true`.
    #[test]
    fn absent_config_policy_falls_back_to_env_defaults() {
        let _guard = POLICY_ENV_LOCK.lock().expect("POLICY_ENV_LOCK poisoned");
        // Guarantee deny-all env state.
        unsafe {
            std::env::remove_var("MINIBOX_ALLOW_BIND_MOUNTS");
            std::env::remove_var("MINIBOX_ALLOW_PRIVILEGED");
        }

        let config = DaemonConfig {
            policy: PolicyConfig {
                allow_bind_mounts: None,
                allow_privileged: None,
                ..Default::default()
            },
            ..Default::default()
        };

        let policy = resolve_container_policy(&config);
        // ContainerPolicy::default() is deny-all; from_env with no env vars
        // set also returns deny-all, so both must be false.
        assert!(
            !policy.allow_bind_mounts,
            "absent config bind_mounts + no env var must default to false (deny)"
        );
        assert!(
            !policy.allow_privileged,
            "absent config privileged + no env var must default to false (deny)"
        );
    }

    /// Config deny (false) must override env-var allow, since config is
    /// higher priority than env vars per the config layer spec.
    #[test]
    fn config_deny_overrides_env_allow() {
        let _guard = POLICY_ENV_LOCK.lock().expect("POLICY_ENV_LOCK poisoned");
        unsafe {
            std::env::set_var("MINIBOX_ALLOW_BIND_MOUNTS", "true");
            std::env::set_var("MINIBOX_ALLOW_PRIVILEGED", "true");
        }

        let config = DaemonConfig {
            policy: PolicyConfig {
                allow_bind_mounts: Some(false),
                allow_privileged: Some(false),
                ..Default::default()
            },
            ..Default::default()
        };

        let policy = resolve_container_policy(&config);

        unsafe {
            std::env::remove_var("MINIBOX_ALLOW_BIND_MOUNTS");
            std::env::remove_var("MINIBOX_ALLOW_PRIVILEGED");
        }

        assert!(
            !policy.allow_bind_mounts,
            "config deny must win over env-var allow for bind_mounts"
        );
        assert!(
            !policy.allow_privileged,
            "config deny must win over env-var allow for privileged"
        );
    }
}

// ── CLI argument parser tests ─────────────────────────────────────────────

#[cfg(all(unix, test))]
mod cli_args_tests {
    use super::parse_cli_args;

    fn args(v: &[&str]) -> Vec<String> {
        std::iter::once("miniboxd")
            .chain(v.iter().copied())
            .map(String::from)
            .collect()
    }

    #[test]
    fn no_args_yields_defaults() {
        let cli = parse_cli_args(&args(&[]));
        assert!(!cli.restart);
        assert!(cli.adapter.is_none());
    }

    #[test]
    fn restart_flag_is_parsed() {
        let cli = parse_cli_args(&args(&["--restart"]));
        assert!(cli.restart);
        assert!(cli.adapter.is_none());
    }

    #[test]
    fn adapter_space_form_is_parsed() {
        let cli = parse_cli_args(&args(&["--adapter", "krun"]));
        assert!(!cli.restart);
        assert_eq!(cli.adapter.as_deref(), Some("krun"));
    }

    #[test]
    fn adapter_equals_form_is_parsed() {
        let cli = parse_cli_args(&args(&["--adapter=smolvm"]));
        assert_eq!(cli.adapter.as_deref(), Some("smolvm"));
    }

    #[test]
    fn restart_and_adapter_together() {
        let cli = parse_cli_args(&args(&["--restart", "--adapter", "krun"]));
        assert!(cli.restart);
        assert_eq!(cli.adapter.as_deref(), Some("krun"));
    }

    #[test]
    fn unknown_flags_are_ignored() {
        let cli = parse_cli_args(&args(&["--unknown-flag", "--adapter", "krun"]));
        assert_eq!(cli.adapter.as_deref(), Some("krun"));
    }
}

// ── MINIBOX_NETWORK_MODE parsing tests ────────────────────────────────────

#[cfg(test)]
mod network_mode_tests {
    use super::{DEFAULT_NETWORK_MODE, NetworkMode, parse_network_mode};

    #[test]
    fn parse_network_mode_none_maps_to_no_network() {
        assert_eq!(
            parse_network_mode("none").expect("none is a valid network mode"),
            NetworkMode::None
        );
    }

    #[test]
    fn parse_network_mode_bridge_maps_to_bridge() {
        assert_eq!(
            parse_network_mode("bridge").expect("bridge is a valid network mode"),
            NetworkMode::Bridge
        );
    }

    #[test]
    fn parse_network_mode_host_maps_to_host() {
        assert_eq!(
            parse_network_mode("host").expect("host is a valid network mode"),
            NetworkMode::Host
        );
    }

    #[test]
    fn parse_network_mode_tailnet_maps_to_tailnet() {
        assert_eq!(
            parse_network_mode("tailnet").expect("tailnet is a valid network mode"),
            NetworkMode::Tailnet
        );
    }

    /// An absent `MINIBOX_NETWORK_MODE` must keep today's behaviour: the default
    /// is a parseable mode, so the call site never has to special-case "unset".
    #[test]
    fn default_network_mode_constant_parses_to_no_network() {
        assert_eq!(DEFAULT_NETWORK_MODE, NetworkMode::None.as_str());
        assert_eq!(
            parse_network_mode(DEFAULT_NETWORK_MODE).expect("default mode must parse"),
            NetworkMode::None
        );
    }

    /// Every mode the daemon advertises must round-trip back to its variant,
    /// so the accepted set and the parser cannot drift apart.
    #[test]
    fn every_advertised_mode_round_trips() {
        for mode in NetworkMode::ALL {
            let parsed = parse_network_mode(mode.as_str())
                .unwrap_or_else(|e| panic!("advertised mode {mode:?} must parse: {e}"));
            assert_eq!(parsed, *mode);
        }
    }

    #[test]
    fn network_mode_as_str_matches_display() {
        for mode in NetworkMode::ALL {
            assert_eq!(mode.to_string(), mode.as_str());
        }
    }

    #[test]
    fn unknown_mode_is_rejected() {
        let err = parse_network_mode("bogus").expect_err("unknown mode must be rejected");
        let msg = err.to_string();
        assert!(
            msg.contains("bogus"),
            "error must name the rejected value: {msg}"
        );
        assert!(
            msg.contains("MINIBOX_NETWORK_MODE"),
            "error must name the env var: {msg}"
        );
    }

    /// A misspelled mode is the exact regression this guards: it must be a hard
    /// error, never a silent `none` / NoopNetwork selection.
    #[test]
    fn misspelled_mode_is_rejected_not_defaulted() {
        for misspelled in ["brige", "hosts", "None", " NONE", "none ", "tunnel"] {
            let parsed = parse_network_mode(misspelled);
            assert!(
                parsed.is_err(),
                "misspelled mode {misspelled:?} must be rejected, got {parsed:?}"
            );
        }
    }

    /// The error an operator sees must both echo back the value they actually
    /// typed and list the valid set — without the first, a typo is unrecoverable
    /// from the message alone.
    #[test]
    fn rejected_mode_error_names_the_rejected_value_and_lists_every_valid_mode() {
        let err = parse_network_mode("nope").expect_err("unknown mode must be rejected");
        let msg = err.to_string();
        assert!(
            msg.contains("nope"),
            "error must echo the rejected value: {msg}"
        );
        for mode in NetworkMode::ALL {
            assert!(
                msg.contains(mode.as_str()),
                "error must list valid mode {mode:?}: {msg}"
            );
        }
    }

    #[test]
    fn empty_mode_is_rejected() {
        let err = parse_network_mode("").expect_err("empty mode must be rejected");
        assert!(err.to_string().contains("MINIBOX_NETWORK_MODE"));
    }
}
