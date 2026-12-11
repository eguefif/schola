//! Starts the Phoenix server as a child process and stops it on exit.
//!
//! - Debug builds run `mix phx.server` from the sibling `phx_schola` project.
//! - Release builds run a `mix release` bundled as a Tauri resource under
//!   `phx_schola/` (see README), with its database and secret kept in the
//!   app data directory.

use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::AppHandle;
#[cfg(not(debug_assertions))]
use tauri::Manager;

const HOST: &str = "127.0.0.1";
/// The first `mix phx.server` run may compile the whole project.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(300);

pub struct PhoenixServer {
    child: Mutex<Option<Child>>,
    pub port: u16,
}

impl PhoenixServer {
    pub fn start(app: &AppHandle) -> Result<Self, String> {
        let port = free_port().map_err(|e| format!("no free port: {e}"))?;
        let mut cmd = command(app)?;
        cmd.env("PORT", port.to_string())
            .env("PHX_SERVER", "true")
            .env("PHX_HOST", HOST)
            .stdin(Stdio::null());

        // Own process group, so the whole tree (beam, esbuild/tailwind
        // watchers...) can be stopped together.
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("could not start Phoenix ({cmd:?}): {e}"))?;
        Ok(Self {
            child: Mutex::new(Some(child)),
            port,
        })
    }

    pub fn url(&self) -> String {
        format!("http://{HOST}:{}", self.port)
    }

    /// Blocks until the server accepts connections, the process dies, or the
    /// timeout elapses.
    pub fn wait_until_ready(&self) -> Result<(), String> {
        let addr: SocketAddr = format!("{HOST}:{}", self.port).parse().unwrap();
        let deadline = Instant::now() + STARTUP_TIMEOUT;
        loop {
            if TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok() {
                return Ok(());
            }
            if let Some(child) = self.child.lock().unwrap().as_mut() {
                if let Ok(Some(status)) = child.try_wait() {
                    return Err(format!("Phoenix exited during startup ({status})"));
                }
            }
            if Instant::now() > deadline {
                return Err("Phoenix did not start in time".into());
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    pub fn stop(&self) {
        let Some(mut child) = self.child.lock().unwrap().take() else {
            return;
        };
        #[cfg(unix)]
        {
            let pgid = child.id() as libc::pid_t;
            // SIGTERM makes the BEAM shut down gracefully.
            unsafe { libc::kill(-pgid, libc::SIGTERM) };
            let deadline = Instant::now() + Duration::from_secs(5);
            while Instant::now() < deadline {
                if let Ok(Some(_)) = child.try_wait() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            unsafe { libc::kill(-pgid, libc::SIGKILL) };
        }
        let _ = child.kill();
        let _ = child.wait();
    }
}

impl Drop for PhoenixServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn free_port() -> io::Result<u16> {
    Ok(TcpListener::bind((HOST, 0))?.local_addr()?.port())
}

#[cfg(debug_assertions)]
fn command(_app: &AppHandle) -> Result<Command, String> {
    let project = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../phx_schola");
    let project = project
        .canonicalize()
        .map_err(|e| format!("Phoenix project not found at {}: {e}", project.display()))?;
    let mut cmd = Command::new(if cfg!(windows) { "mix.bat" } else { "mix" });
    cmd.arg("phx.server").current_dir(project);
    Ok(cmd)
}

#[cfg(not(debug_assertions))]
fn command(app: &AppHandle) -> Result<Command, String> {
    let release = app
        .path()
        .resource_dir()
        .map_err(|e| e.to_string())?
        .join("phx_schola");
    let bin = release
        .join("bin")
        .join(if cfg!(windows) { "phx_schola.bat" } else { "phx_schola" });

    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    let db_path = data_dir.join("phx_schola.db");
    let secret = secret_key_base(&data_dir.join("secret_key_base"))?;

    let with_env = |cmd: &mut Command| {
        cmd.env("DATABASE_PATH", &db_path)
            .env("SECRET_KEY_BASE", &secret)
            .env("RELEASE_TMP", data_dir.join("tmp"));
    };

    // Run pending migrations before starting the server.
    let mut migrate = Command::new(&bin);
    migrate.arg("eval").arg(
        "Application.load(:phx_schola); \
         for repo <- Application.fetch_env!(:phx_schola, :ecto_repos), \
         do: {:ok, _, _} = Ecto.Migrator.with_repo(repo, &Ecto.Migrator.run(&1, :up, all: true))",
    );
    with_env(&mut migrate);
    let status = migrate
        .status()
        .map_err(|e| format!("could not run migrations ({}): {e}", bin.display()))?;
    if !status.success() {
        return Err(format!("migrations failed ({status})"));
    }

    let mut cmd = Command::new(&bin);
    cmd.arg("start");
    with_env(&mut cmd);
    Ok(cmd)
}

/// Loads the secret from `path`, generating and saving one on first launch.
#[cfg(not(debug_assertions))]
fn secret_key_base(path: &std::path::Path) -> Result<String, String> {
    if let Ok(s) = std::fs::read_to_string(path) {
        if s.trim().len() >= 64 {
            return Ok(s.trim().to_string());
        }
    }
    let mut bytes = [0u8; 64];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    let secret: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    std::fs::write(path, &secret).map_err(|e| e.to_string())?;
    Ok(secret)
}
