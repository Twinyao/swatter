use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use swatter::process::{self, Outcome};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TIMEOUT: Duration = Duration::from_secs(5);

struct Victim(Child);

impl Victim {
    fn start(program: &str, arguments: &[&str]) -> Self {
        let child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .unwrap();
        Self(child)
    }

    fn wait_for_output(&mut self) {
        let output = self.0.stdout.as_mut().unwrap();
        output.read_exact(&mut [0; 4]).unwrap();
    }

    fn is_alive(&mut self) -> bool {
        self.0.try_wait().unwrap().is_none()
    }
}

impl Drop for Victim {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_for<T>(mut find: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + TIMEOUT;
    loop {
        if let Some(found) = find() {
            return found;
        }
        assert!(Instant::now() < deadline, "timed out");
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn closes_a_program_and_remembers_how_it_was_started() {
    let mut victim = Victim::start("ping.exe", &["-n", "31", "127.0.0.1"]);
    let outcome = process::close(victim.0.id());
    let Outcome::Closed { name, launch, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert!(!victim.is_alive());
    assert!(name.eq_ignore_ascii_case("ping.exe"));
    assert!(launch.program.is_absolute());
    assert!(launch.command_line.unwrap().ends_with("-n 31 127.0.0.1"));
}

#[test]
fn starts_a_closed_program_again() {
    let folder = tempfile::tempdir().unwrap();
    let mark = folder.path().join("mark");
    let again = folder.path().join("again");
    let script = format!(
        "if exist {mark} (echo x>{again}) else (echo x>{mark} & set /p wait=)",
        mark = mark.display(),
        again = again.display()
    );
    let victim = Victim::start("cmd.exe", &["/d", "/c", &script]);
    wait_for(|| mark.exists().then_some(()));
    let Outcome::Closed { launch, .. } = process::close(victim.0.id()) else {
        panic!("not closed");
    };
    assert!(!again.exists());
    launch.start().unwrap();
    wait_for(|| again.exists().then_some(()));
}

#[test]
fn leaves_protected_programs_running() {
    let folder = tempfile::tempdir().unwrap();
    let program = folder.path().join("Explorer.exe");
    let original = Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32/cmd.exe");
    std::fs::copy(original, &program).unwrap();
    let mut victim = Victim::start(program.to_str().unwrap(), &["/d", "/k", "echo ready"]);
    victim.wait_for_output();
    let outcome = process::close(victim.0.id());
    assert!(matches!(outcome, Outcome::Protected(_)), "{outcome:?}");
    assert!(victim.is_alive());
}

#[test]
fn never_closes_itself() {
    let outcome = process::close(std::process::id());
    assert!(matches!(outcome, Outcome::Protected(_)), "{outcome:?}");
}
