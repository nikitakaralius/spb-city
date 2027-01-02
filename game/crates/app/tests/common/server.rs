//! Местный сервер игры на свободном порту. Собирается из `server/` и останавливается вместе с проверкой.
#![allow(dead_code, reason = "каждый сценарий берёт своё")]

use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const LONGEST_START: Duration = Duration::from_secs(20);

pub struct Server {
    process: Child,
    port: u16,
}

impl Server {
    /// `pace`: во сколько раз бой идёт быстрее настоящего.
    pub fn start(pace: f64) -> Self {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../server");
        let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("server");
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
        let build = Command::new(cargo).args(["build", "--locked"]).current_dir(&folder).env("CARGO_TARGET_DIR", &target).status();
        assert!(build.expect("cargo под рукой").success(), "сервер не собрался");
        let port = TcpListener::bind("127.0.0.1:0").and_then(|free| free.local_addr()).expect("есть свободный порт").port();
        let process = Command::new(target.join("debug/spb-server"))
            .env("ADDRESS", format!("127.0.0.1:{port}"))
            .env("BATTLE_PACE", pace.to_string())
            .env("RACE_DATA_DIR", target.join("race"))
            .stdout(Stdio::null())
            .spawn();
        let server = Self { process: process.expect("сервер запустился"), port };
        let started = Instant::now();
        while TcpStream::connect(("127.0.0.1", port)).is_err() {
            assert!(started.elapsed() < LONGEST_START, "сервер не открыл порт");
            sleep(Duration::from_millis(50));
        }
        server
    }

    pub fn address(&self) -> String {
        format!("ws://127.0.0.1:{}/play", self.port)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}
