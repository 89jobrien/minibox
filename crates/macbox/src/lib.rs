//! macOS and VM orchestration for miniboxd via krun, Colima, and VZ.
//!
//! On macOS, Linux container primitives (namespaces, cgroups, overlayfs) are
//! unavailable. This crate bridges that gap by delegating container operations
//! to [Colima](https://github.com/abiosoft/colima) — a lightweight Linux VM
//! that exposes a `nerdctl`-compatible interface on top of `limactl`.
//!
//! `miniboxd` selects this code path when compiled for macOS (see the
//! `#[cfg(target_os = "macos")]` dispatch in `miniboxd/src/main.rs`).
//! The `MINIBOX_ADAPTER=colima` environment variable does **not** need to be
//! set explicitly on macOS — the platform dispatch happens at compile time.
//!
//! # Modules
//!
//! - [`krun`] — libkrun runtime, registry, filesystem, and limiter adapters
//! - [`paths`] — macOS-specific default directories and socket path
//! - [`preflight`] — Colima/backend detection via `colima status`
//! - [`vz`] — VZ.framework and vsock integration

pub mod krun;
pub mod paths;
pub mod preflight;

#[cfg(all(feature = "vz", target_os = "macos"))]
pub mod vz;

use anyhow::{Context, Result};
use krun::filesystem::KrunFilesystem;
use krun::limiter::KrunLimiter;
use krun::registry::KrunRegistry;
use krun::runtime::KrunRuntime;
use minibox::adapters::{
    ColimaFilesystem, ColimaLimiter, ColimaRegistry, ColimaRuntime, LimaExecutor, LimaSpawner,
    NoopNetwork, privileged_command,
};
use minibox::daemon::handler::HandlerDependencies;
use minibox::daemon::state::DaemonState;
use minibox_core::adapters::HostnameRegistryRouter;
use minibox_core::domain::{DynImageLoader, DynImageRegistry};
use minibox_core::image::ImageStore;
use minibox_core::image::gc::{ImageGarbageCollector, ImageGc};
use minibox_core::image::lease::DiskLeaseService;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::UnixListener;
use tracing::{info, warn};

/// Errors that can be returned by the macOS daemon entry point.
#[derive(thiserror::Error, Debug)]
pub enum MacboxError {
    /// Colima is not installed or not reachable. The user must install and
    /// start Colima before running miniboxd on macOS.
    #[error("no container backend — install Colima (`brew install colima && colima start`)")]
    NoBackendAvailable,
}

// Issue #161: centralize adapter registration
#[allow(clippy::too_many_arguments)]
/// Builds the complete Colima adapter dependency set for the daemon handler.
pub fn build_colima_handler_dependencies(
    state: Arc<DaemonState>,
    data_dir: PathBuf,
    containers_dir: PathBuf,
    run_containers_dir: PathBuf,
    image_gc: Arc<dyn ImageGarbageCollector>,
    executor: LimaExecutor,
    spawner: LimaSpawner,
) -> Result<Arc<HandlerDependencies>> {
    let registry = Arc::new(ColimaRegistry::new().with_executor(executor.clone()));
    let registry_port: DynImageRegistry = registry.clone();
    let image_loader: DynImageLoader = registry;
    // Colima's merged rootfs lives inside the Lima VM, so the host-side
    // overlay adapter would silently commit an empty image. Route commit
    // through nerdctl in the VM instead (issue #520).
    let commit_adapter = minibox::adapters::colima_container_committer(
        Arc::clone(&state.image_store),
        data_dir.join("exports"),
        executor.clone(),
    );
    let registry_router = Arc::new(HostnameRegistryRouter::new(
        registry_port,
        std::iter::empty::<(&str, DynImageRegistry)>(),
    ));
    let filesystem = Arc::new(ColimaFilesystem::new());
    let runtime = Arc::new(
        ColimaRuntime::new()
            .with_executor(executor.clone())
            .with_spawner(spawner),
    );
    let image_builder = minibox::adapters::builder::minibox_image_builder(
        Arc::clone(&state.image_store),
        data_dir.clone(),
        Arc::clone(&filesystem) as minibox_core::domain::DynFilesystemProvider,
        Arc::clone(&runtime) as minibox_core::domain::DynContainerRuntime,
        Arc::clone(&registry_router) as minibox_core::domain::DynRegistryRouter,
    );
    let image_pusher = minibox::adapters::colima_image_pusher(
        Arc::clone(&state.image_store),
        Arc::clone(&image_loader),
        data_dir.join("exports"),
        executor.clone(),
    );

    Ok(Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            // Colima's nerdctl handles any registry (ghcr.io included) via the same adapter,
            // so we use it as the default with no hostname overrides.
            registry_router,
            image_loader,
            image_gc,
            image_store: Arc::clone(&state.image_store),
        },
        lifecycle: minibox::daemon::handler::LifecycleDeps {
            filesystem,
            resource_limiter: Arc::new(ColimaLimiter::new().with_executor(executor.clone())),
            runtime,
            network_provider: Arc::new(NoopNetwork::new()),
            containers_base: containers_dir,
            run_containers_base: run_containers_dir,
        },
        exec: minibox::daemon::handler::ExecDeps {
            // TODO(feature-idea-13): provide VM-backed exec and historical log retrieval for
            // the Colima and VZ adapters; krun already has both (`krun::exec`).
            exec_runtime: None,
            pty_sessions: std::sync::Arc::new(tokio::sync::Mutex::new(
                minibox::daemon::handler::PtySessionRegistry::default(),
            )),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: Some(image_pusher),
            commit_adapter: Some(commit_adapter),
            image_builder: Some(image_builder),
        },
        events: build_event_deps(),
        policy: minibox::daemon::handler::ContainerPolicy::default(),
        execution_policy: None,
        checkpoint: std::sync::Arc::new(minibox_core::domain::NoopVmCheckpoint),
    }))
}

/// Build the observability dependencies shared by every macOS adapter suite
/// (Colima, krun, and VZ).
///
/// One [`minibox_core::events::BroadcastEventBroker`] backs **both** the write
/// and read ports, so events emitted by handlers through `event_sink` are
/// delivered to consumers subscribed on `event_source`. `BroadcastEventBroker`
/// is the single adapter implementing `EventSink` and `EventSource`; the two
/// `Arc`s below are clones of the same broker, hence the same broadcast sender.
///
/// A single [`minibox::daemon::telemetry::NoOpMetricsRecorder`] is returned so
/// every suite reports telemetry the same way; swap in
/// `PrometheusMetricsRecorder` here when the `metrics` feature is enabled.
pub fn build_event_deps() -> minibox::daemon::handler::EventDeps {
    let broker = minibox_core::events::BroadcastEventBroker::new();
    minibox::daemon::handler::EventDeps {
        event_sink: Arc::new(broker.clone()),
        event_source: Arc::new(broker),
        metrics: Arc::new(minibox::daemon::telemetry::NoOpMetricsRecorder::new()),
    }
}

/// Bind a Unix socket at `path`, removing any stale socket first, and set
/// permissions to 0o600. Returns the bound [`UnixListener`].
fn bind_socket(path: &std::path::Path) -> Result<UnixListener> {
    use std::os::unix::fs::PermissionsExt;
    if path.exists() {
        warn!(path = %path.display(), "socket: removing stale socket");
        std::fs::remove_file(path)
            .with_context(|| format!("removing stale socket {}", path.display()))?;
    }
    let listener = UnixListener::bind(path)
        .with_context(|| format!("binding Unix socket at {}", path.display()))?;
    let perms = std::fs::Permissions::from_mode(0o600);
    std::fs::set_permissions(path, perms)
        .with_context(|| format!("setting socket permissions on {}", path.display()))?;
    info!("listening on {}", path.display());
    Ok(listener)
}

/// Newtype wrapper around [`tokio::net::UnixListener`] that implements
/// [`minibox::daemon::server::ServerListener`] for the macOS daemon.
///
/// On macOS, `SO_PEERCRED` is not available through the `nix` crate, so
/// peer credential checking is skipped (the `accept` implementation returns
/// `None` for `PeerCreds`). This means the UID-based root-auth guard is
/// disabled on macOS — container operations are delegated to the Colima VM
/// anyway, so the attack surface is limited to whoever can reach the socket.
struct MacUnixListener(UnixListener);

impl minibox::daemon::server::ServerListener for MacUnixListener {
    type Stream = tokio::net::UnixStream;

    async fn accept(
        &self,
    ) -> anyhow::Result<(Self::Stream, Option<minibox::daemon::server::PeerCreds>)> {
        let (stream, _addr) = self.0.accept().await?;
        use std::os::unix::io::AsRawFd;
        let creds = minibox::daemon::server::get_peer_creds(stream.as_raw_fd());
        Ok((stream, creds))
    }
}

/// Start the macOS daemon using the Colima adapter suite.
///
/// Called from `miniboxd`'s macOS `main()`. Performs the following steps:
///
/// 1. Initialises `tracing_subscriber` from `RUST_LOG`.
/// 2. Resolves runtime directories from environment variables
///    (`MINIBOX_DATA_DIR`, `MINIBOX_RUN_DIR`, `MINIBOX_SOCKET_PATH`) with
///    macOS-specific defaults from [`paths`] as fallbacks.
/// 3. Creates missing directories for images, containers, and the socket.
/// 4. Loads persisted container state from disk.
/// 5. Wires up the full Colima adapter suite:
///    [`ColimaRegistry`], [`ColimaFilesystem`], [`ColimaLimiter`],
///    [`ColimaRuntime`].
/// 6. Removes any stale socket file, binds a new Unix socket, and runs the
///    [`minibox::daemon::server::run_server`] accept loop with root-auth disabled.
/// 7. Cleans up the socket file on graceful shutdown (Ctrl-C).
// qual:allow(iosp) reason: "daemon entrypoint — init tracing, build deps, run server"
pub async fn start() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("miniboxd (macOS) starting");

    // ── Paths ────────────────────────────────────────────────────────────
    let data_dir =
        std::env::var("MINIBOX_DATA_DIR").map_or_else(|_| paths::data_dir(), PathBuf::from);
    let run_dir = std::env::var("MINIBOX_RUN_DIR").map_or_else(|_| paths::run_dir(), PathBuf::from);
    let socket_path =
        std::env::var("MINIBOX_SOCKET_PATH").map_or_else(|_| paths::socket_path(), PathBuf::from);

    let images_dir = data_dir.join("images");
    let containers_dir = data_dir.join("containers");
    let run_containers_dir = run_dir.join("containers");

    for dir in &[&images_dir, &containers_dir, &run_dir, &run_containers_dir] {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("creating directory {}", dir.display()))?;
    }

    // ── Shared state ─────────────────────────────────────────────────────
    let image_store = ImageStore::new(&images_dir).context("creating image store")?;
    let state = Arc::new(DaemonState::new(image_store, &data_dir));
    state.load_from_disk().await;
    info!("state loaded from disk");

    // ── Image GC ─────────────────────────────────────────────────────────
    let lease_service = Arc::new(
        DiskLeaseService::new(data_dir.join("leases.json"))
            .await
            .context("creating lease service")?,
    );
    let image_gc: Arc<dyn ImageGarbageCollector> =
        Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));

    // ── VZ branch ────────────────────────────────────────────────────────
    #[cfg(all(feature = "vz", target_os = "macos"))]
    if std::env::var("MINIBOX_ADAPTER").as_deref() == Ok("vz") {
        return start_vz(
            socket_path,
            images_dir,
            containers_dir,
            run_containers_dir,
            state,
        )
        .await;
    }

    // ── krun branch ──────────────────────────────────────────────────────
    if std::env::var("MINIBOX_ADAPTER").as_deref() == Ok("krun") {
        return start_krun(
            socket_path,
            images_dir,
            containers_dir,
            run_containers_dir,
            state,
            image_gc,
        )
        .await;
    }

    // ── Dependency Injection — Colima adapter suite ──────────────────────

    // Shared executor closure — runs fire-and-forget commands inside the Lima VM.
    // Uses `colima ssh --` rather than `limactl shell colima` because Colima manages
    // its own Lima instance directory and limactl may not find it via LIMA_HOME.
    // privileged_command drops back to $SUDO_USER when this process runs as
    // root (via sudo) — `colima` refuses to run as root and looks for VM
    // state under the invoking user's home, not root's.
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

    // Spawner closure — starts a long-lived process with piped stdout.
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

    let deps = build_colima_handler_dependencies(
        Arc::clone(&state),
        data_dir.clone(),
        containers_dir,
        run_containers_dir,
        Arc::clone(&image_gc),
        executor,
        spawner,
    )?;

    // ── Socket ───────────────────────────────────────────────────────────
    // SECURITY: Restrict socket to owner-only (0o600). macOS does not require
    // root auth for Colima (operations run in the VM), but the socket should
    // still not be accessible to other local users.
    let raw_listener = bind_socket(&socket_path)?;

    // ── Signal handling ──────────────────────────────────────────────────
    let shutdown = async {
        tokio::signal::ctrl_c().await.ok();
        info!("received Ctrl-C, shutting down");
    };

    // macOS: no root auth for Colima (operations run in the VM).
    minibox::daemon::server::run_server(
        MacUnixListener(raw_listener),
        state,
        deps,
        false, // require_root_auth
        shutdown,
    )
    .await?;

    if let Err(e) = std::fs::remove_file(&socket_path) {
        warn!(error = %e, path = %socket_path.display(), "socket: cleanup on shutdown failed");
    }
    info!("miniboxd (macOS) stopped");
    Ok(())
}

/// Start the macOS daemon using the krun/smolvm adapter suite.
///
/// Selected when `MINIBOX_ADAPTER=krun` is set. Wires `KrunRegistry`,
/// `KrunFilesystem`, `KrunLimiter`, and `KrunRuntime` into
/// [`HandlerDependencies`] and runs the standard socket server accept loop.
///
/// The krun backend delegates container execution to `smolvm` (a thin
/// wrapper over libkrun) rather than Linux namespaces or Colima.
// qual:allow(iosp) reason: "daemon entrypoint — build krun deps, bind socket, run server"
async fn start_krun(
    socket_path: std::path::PathBuf,
    _images_dir: std::path::PathBuf,
    containers_dir: std::path::PathBuf,
    run_containers_dir: std::path::PathBuf,
    state: Arc<DaemonState>,
    image_gc: Arc<dyn ImageGarbageCollector>,
) -> Result<()> {
    info!("miniboxd (macOS/krun) starting");

    let registry = Arc::new(
        KrunRegistry::new(Arc::clone(&state.image_store))
            .context("krun: creating registry adapter")?,
    );
    let registry_port: DynImageRegistry = registry;
    let krun_runtime = Arc::new(KrunRuntime::new());

    let deps = Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            registry_router: Arc::new(HostnameRegistryRouter::new(
                registry_port,
                std::iter::empty::<(&str, DynImageRegistry)>(),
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
            exec_runtime: Some(krun::exec::krun_exec_runtime(
                Arc::clone(&krun_runtime),
                Arc::clone(&state) as minibox::container_state::StateHandle,
            )),
            pty_sessions: std::sync::Arc::new(tokio::sync::Mutex::new(
                minibox::daemon::handler::PtySessionRegistry::default(),
            )),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: None,
            commit_adapter: None,
            image_builder: None,
        },
        events: build_event_deps(),
        policy: minibox::daemon::handler::ContainerPolicy::default(),
        execution_policy: None,
        checkpoint: std::sync::Arc::new(minibox_core::domain::NoopVmCheckpoint),
    });

    // ── Socket ───────────────────────────────────────────────────────────
    let raw_listener = bind_socket(&socket_path)?;

    let shutdown = async {
        tokio::signal::ctrl_c().await.ok();
        info!("krun: received Ctrl-C, shutting down");
    };

    minibox::daemon::server::run_server(
        MacUnixListener(raw_listener),
        state,
        deps,
        false, // require_root_auth — krun operations run in the VM
        shutdown,
    )
    .await?;

    if let Err(e) = std::fs::remove_file(&socket_path) {
        warn!(error = %e, path = %socket_path.display(), "socket: cleanup on shutdown failed");
    }
    info!("miniboxd (macOS/krun) stopped");
    Ok(())
}

/// Start the macOS daemon using the VZ.framework adapter suite.
///
/// Selected when `MINIBOX_ADAPTER=vz` is set and the `vz` feature is compiled
/// in. Boots a [`vz::vm::VzVm`], waits for the in-VM agent to accept
/// connections over vsock, wires up the four Vz* adapters into
/// [`HandlerDependencies`], and then runs the standard socket server accept
/// loop.
// qual:allow(iosp) reason: "daemon entrypoint — GCD main-queue VM boot, wire deps, bind socket, run server"
#[cfg(all(feature = "vz", target_os = "macos"))]
async fn start_vz(
    socket_path: std::path::PathBuf,
    images_dir: std::path::PathBuf,
    containers_dir: std::path::PathBuf,
    run_containers_dir: std::path::PathBuf,
    state: Arc<DaemonState>,
) -> Result<()> {
    use vz::vm::{VzVm, VzVmConfig, default_vm_dir};
    use vz::{VzFilesystem, VzLimiter, VzRegistry, VzRuntime};

    let vm_dir = default_vm_dir()
        .ok_or_else(|| anyhow::anyhow!("vz: cannot determine home directory for VM image path"))?;

    // macOS validates the virtualization entitlement before any configuration is
    // accepted, so an unsigned daemon fails configuration validation (VZErrorDomain
    // code=2, `invalidVirtualMachineConfiguration`) with a message naming the missing
    // entitlement, regardless of VM image, adapter wiring, or boot loader. State it
    // before the boot attempt instead of letting it surface as an opaque boot error.
    match vz::signing::process_is_virtualization_entitled() {
        Ok(true) => info!(
            "vz: process is signed with {}",
            vz::signing::VIRTUALIZATION_ENTITLEMENT
        ),
        Ok(false) => warn!(
            "vz: process is NOT signed with {} — configuration validation will fail \
             with VZErrorDomain code=2; run `just sign-vz` and restart the daemon",
            vz::signing::VIRTUALIZATION_ENTITLEMENT
        ),
        Err(error) => warn!(%error, "vz: could not read signing entitlements"),
    }

    info!(vm_dir = %vm_dir.display(), "vz: booting Linux VM");

    let config = VzVmConfig {
        vm_dir,
        images_dir: images_dir.clone(),
        containers_dir: containers_dir.clone(),
        memory_bytes: 1024 * 1024 * 1024, // 1 GiB
        cpu_count: 2,
    };

    // VZ.framework (Tahoe/macOS 26+) requires VZVirtualMachineConfiguration and
    // VZVirtualMachine to be constructed on the GCD main queue. The start
    // completion handler is also dispatched back to the main queue, so we must
    // NOT block the main queue while waiting for it to fire.
    //
    // Two-phase boot:
    //   1. dispatch_sync_f to main queue: build config, create VM, call
    //      startWithCompletionHandler — returns immediately with a shared signal.
    //   2. Poll the signal from the tokio worker thread (main queue stays free).
    //
    // No new deps — _dispatch_main_q / dispatch_sync_f are in libSystem.
    #[link(name = "System", kind = "dylib")]
    unsafe extern "C" {
        static _dispatch_main_q: std::ffi::c_void;
        fn dispatch_sync_f(
            queue: *const std::ffi::c_void,
            context: *mut std::ffi::c_void,
            work: unsafe extern "C" fn(*mut std::ffi::c_void),
        );
    }

    // Phase 1: prepare on main queue via dispatch_sync_f.
    type PrepareResult = anyhow::Result<(VzVm, vz::vm::StartSignal)>;
    struct PrepareCtx {
        config: Option<VzVmConfig>,
        result: Option<PrepareResult>,
    }
    unsafe extern "C" fn prepare_trampoline(ctx: *mut std::ffi::c_void) {
        // SAFETY: ctx is a valid &mut PrepareCtx allocated on the stack in the
        // spawn_blocking closure below; dispatch_sync_f guarantees it outlives
        // this call and that this function runs exactly once.
        let c = unsafe { &mut *ctx.cast::<PrepareCtx>() };
        // qual:allow(complexity) reason: "trampoline invariant: config is set once by the caller and never taken before this call"
        #[allow(clippy::expect_used)]
        let config = c.config.take().expect("PrepareCtx config missing");
        c.result = Some(VzVm::prepare_on_main_queue(config));
    }

    let (vm, start_signal) = tokio::task::spawn_blocking(move || {
        let mut ctx = PrepareCtx {
            config: Some(config),
            result: None,
        };
        // SAFETY: _dispatch_main_q is the live GCD main queue (kept running by
        // dispatch_main() in miniboxd's main()); prepare_trampoline writes to ctx
        // before dispatch_sync_f returns; ctx is stack-allocated and outlives the call.
        unsafe {
            dispatch_sync_f(
                &raw const _dispatch_main_q,
                (&raw mut ctx).cast::<std::ffi::c_void>(),
                prepare_trampoline,
            );
        }
        // qual:allow(complexity) reason: "trampoline invariant: dispatch_sync_f returns only after prepare_trampoline runs and sets result"
        #[allow(clippy::expect_used)]
        ctx.result.expect("prepare_trampoline did not set result")
    })
    .await
    .context("spawn_blocking prepare_on_main_queue")??;

    // Phase 2: poll from worker thread — main queue stays free for VZ callbacks.
    let vm = tokio::task::spawn_blocking(move || VzVm::wait_for_running(vm, start_signal))
        .await
        .context("spawn_blocking wait_for_running")??;

    info!(
        port = vz::vsock::AGENT_PORT,
        "vz: VM booted, waiting for agent"
    );

    let vm_arc = Arc::new(vm);

    // Wait for the in-VM agent to start accepting vsock connections.
    vz::vsock::connect_to_agent(&vm_arc, 60)
        .await
        .context("vz: agent did not come up within 60 attempts")?;
    info!("vz: agent ready");

    // Build a minimal GC for VZ — leases file lives next to images_dir.
    let vz_image_store_ref = Arc::clone(&state.image_store);
    let vz_lease_path = images_dir
        .parent()
        .with_context(|| {
            format!(
                "vz: images_dir has no parent directory: {}",
                images_dir.display()
            )
        })?
        .join("leases.json");
    let vz_leases = Arc::new(
        DiskLeaseService::new(vz_lease_path)
            .await
            .context("vz: creating lease service")?,
    );
    let vz_image_gc: Arc<dyn ImageGarbageCollector> =
        Arc::new(ImageGc::new(Arc::clone(&vz_image_store_ref), vz_leases));

    let registry: DynImageRegistry = Arc::new(VzRegistry::new(Arc::clone(&vm_arc)));

    let deps = Arc::new(HandlerDependencies {
        image: minibox::daemon::handler::ImageDeps {
            registry_router: Arc::new(HostnameRegistryRouter::new(
                registry,
                std::iter::empty::<(&str, DynImageRegistry)>(),
            )),
            // VzRegistry doesn't implement ImageLoader (no local-tarball vsock
            // load path) — same as krun, use the shared no-op loader.
            image_loader: Arc::new(minibox::daemon::handler::NoopImageLoader) as DynImageLoader,
            image_gc: vz_image_gc,
            image_store: vz_image_store_ref,
        },
        lifecycle: minibox::daemon::handler::LifecycleDeps {
            filesystem: Arc::new(VzFilesystem::new(Arc::clone(&vm_arc))),
            resource_limiter: Arc::new(VzLimiter::new(Arc::clone(&vm_arc))),
            runtime: Arc::new(VzRuntime::new(Arc::clone(&vm_arc))),
            network_provider: Arc::new(NoopNetwork::new()),
            containers_base: containers_dir,
            run_containers_base: run_containers_dir,
        },
        exec: minibox::daemon::handler::ExecDeps {
            exec_runtime: None,
            pty_sessions: std::sync::Arc::new(tokio::sync::Mutex::new(
                minibox::daemon::handler::PtySessionRegistry::default(),
            )),
        },
        build: minibox::daemon::handler::BuildDeps {
            image_pusher: None,
            commit_adapter: None,
            image_builder: None,
        },
        events: build_event_deps(),
        policy: minibox::daemon::handler::ContainerPolicy::default(),
        execution_policy: None,
        checkpoint: std::sync::Arc::new(minibox_core::domain::NoopVmCheckpoint),
    });

    // ── Socket ───────────────────────────────────────────────────────────
    let raw_listener = bind_socket(&socket_path)?;

    let vm_for_shutdown = Arc::clone(&vm_arc);
    let shutdown = async move {
        tokio::signal::ctrl_c().await.ok();
        info!("vz: received Ctrl-C, shutting down VM");
        vm_for_shutdown.stop();
    };

    minibox::daemon::server::run_server(
        MacUnixListener(raw_listener),
        state,
        deps,
        false, // require_root_auth — VZ operations run in the VM
        shutdown,
    )
    .await?;

    if let Err(e) = std::fs::remove_file(&socket_path) {
        warn!(error = %e, path = %socket_path.display(), "socket: cleanup on shutdown failed");
    }
    info!("miniboxd (macOS/vz) stopped");
    Ok(())
}

#[cfg(test)]
#[allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::default_constructed_unit_structs,
    clippy::redundant_clone,
    clippy::items_after_test_module,
    clippy::doc_markdown,
    clippy::map_unwrap_or
)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn bind_socket_creates_listener_with_0600_perms() {
        use std::os::unix::fs::MetadataExt;
        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("test.sock");
        let _listener = bind_socket(&path).expect("bind_socket");
        let mode = std::fs::metadata(&path).expect("metadata").mode() & 0o777;
        assert_eq!(mode, 0o600, "socket must be owner-only (0o600)");
    }

    #[tokio::test]
    async fn bind_socket_removes_stale_socket() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let path = dir.path().join("stale.sock");
        // Create a file to simulate a stale socket.
        std::fs::write(&path, b"stale").expect("write stale file");
        // bind_socket should remove it and succeed.
        let _listener = bind_socket(&path).expect("bind_socket with stale file");
    }
    use minibox_core::events::ContainerEvent;
    use minibox_core::image::gc::ImageGc;
    use std::time::Duration;
    use tempfile::TempDir;

    /// Build the Colima [`HandlerDependencies`] against in-memory executor and
    /// spawner doubles — no Colima daemon, no network.
    ///
    /// The [`TempDir`] is returned alongside so callers keep the backing
    /// directories alive for the lifetime of the deps.
    async fn colima_deps_for_test() -> (TempDir, Arc<HandlerDependencies>) {
        let tmp = TempDir::new().unwrap();
        let data_dir = tmp.path().join("data");
        let containers_dir = data_dir.join("containers");
        let run_containers_dir = tmp.path().join("run").join("containers");
        std::fs::create_dir_all(&containers_dir).unwrap();
        std::fs::create_dir_all(&run_containers_dir).unwrap();

        let image_store = ImageStore::new(data_dir.join("images")).expect("image store");
        let state = Arc::new(DaemonState::new(image_store, &data_dir));
        let lease_service = Arc::new(
            DiskLeaseService::new(data_dir.join("leases.json"))
                .await
                .expect("lease service"),
        );
        let image_gc: Arc<dyn ImageGarbageCollector> =
            Arc::new(ImageGc::new(Arc::clone(&state.image_store), lease_service));

        let executor: LimaExecutor = Arc::new(|_args: &[&str]| Ok(String::new()));
        let spawner: LimaSpawner = Arc::new(|_args: &[&str]| {
            Err(anyhow::anyhow!("spawner should not run in structural test"))
        });

        let deps = build_colima_handler_dependencies(
            state,
            data_dir,
            containers_dir,
            run_containers_dir,
            image_gc,
            executor,
            spawner,
        )
        .expect("colima deps");

        (tmp, deps)
    }

    #[tokio::test]
    async fn colima_dependencies_wire_local_commit_build_and_push_adapters() {
        let (_tmp, deps) = colima_deps_for_test().await;

        let commit_adapter = deps
            .build
            .commit_adapter
            .as_ref()
            .expect("commit adapter should be wired");
        assert!(
            commit_adapter
                .as_any()
                .is::<minibox::adapters::ColimaContainerCommitter>(),
            "Colima suite must wire ColimaContainerCommitter, not the host-side overlay adapter"
        );
        assert!(
            deps.build.image_builder.is_some(),
            "image builder should be wired"
        );
        assert!(
            deps.build.image_pusher.is_some(),
            "image pusher should be wired"
        );
    }

    /// Issue #513: events emitted through `event_sink` must reach subscribers
    /// on `event_source`.
    ///
    /// Before the fix these were two *disconnected* objects — a
    /// `NoopEventSink` for writes and a separate, never-written
    /// `BroadcastEventBroker` for reads — so every handler emission was
    /// silently dropped and subscribers never saw an event.
    #[tokio::test]
    async fn colima_event_sink_delivers_to_event_source_subscribers() {
        let (_tmp, deps) = colima_deps_for_test().await;

        let mut rx = deps.events.event_source.subscribe();
        deps.events.event_sink.emit(ContainerEvent::Created {
            id: "c513".to_string(),
            image: "alpine:latest".to_string(),
            timestamp: std::time::SystemTime::now(),
        });

        let received = tokio::time::timeout(Duration::from_millis(500), rx.recv()).await;
        assert!(
            received.is_ok(),
            "event emitted through event_sink must reach event_source subscribers"
        );
        let event = received
            .expect("timeout resolved")
            .expect("broadcast recv resolved");
        assert!(
            matches!(&event, ContainerEvent::Created { id, .. } if id == "c513"),
            "subscriber must observe the exact event that the sink emitted"
        );
    }

    /// Direct coverage of the shared helper: the sink and source must be two
    /// views of one broker, so a single emission fans out to every subscriber.
    #[tokio::test]
    async fn build_event_deps_wires_one_broker_across_both_ports() {
        let deps = build_event_deps();

        let mut first = deps.event_source.subscribe();
        let mut second = deps.event_source.subscribe();
        deps.event_sink.emit(ContainerEvent::Stopped {
            id: "shared".to_string(),
            exit_code: 7,
            timestamp: std::time::SystemTime::now(),
        });

        for rx in [&mut first, &mut second] {
            let received = tokio::time::timeout(Duration::from_millis(500), rx.recv()).await;
            assert!(
                received.is_ok(),
                "every subscriber must observe the event emitted through the shared broker"
            );
            let event = received
                .expect("timeout resolved")
                .expect("broadcast recv resolved");
            assert!(
                matches!(&event, ContainerEvent::Stopped { id, exit_code, .. }
                    if id == "shared" && *exit_code == 7),
                "subscriber must observe the exact event that the sink emitted"
            );
        }
    }

    /// The metrics recorder returned by the helper must be usable for all
    /// three `MetricsRecorder` operations, so every macOS suite can record
    /// telemetry without bespoke wiring.
    #[test]
    fn build_event_deps_metrics_recorder_accepts_all_operations() {
        let deps = build_event_deps();
        deps.metrics
            .increment_counter("mbx_containers_total", &[("adapter", "colima")]);
        deps.metrics
            .record_histogram("mbx_start_seconds", 0.25, &[("adapter", "colima")]);
        deps.metrics.set_gauge("mbx_containers_running", 3.0, &[]);
    }
}
