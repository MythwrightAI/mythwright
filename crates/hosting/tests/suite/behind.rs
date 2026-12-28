//! A program that runs behind a wall while a test does things outside, and
//! every way it has to change a file or a folder. The agents' suite takes
//! this file in as it is, for what the daemon does with a card meanwhile.
//!
//! What it is asked is what the system's own holder does, so it needs one.
//! Unix's alone, as `walls.rs` is.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use hosting::{Shown, Walls};

/// A program behind a wall that does what the test tells it, a line at a
/// time, while the test does things outside.
pub struct Program {
    child: Child,
    says: Option<ChildStdin>,
    said: BufReader<ChildStdout>,
}

impl Program {
    pub fn behind(walls: &Walls, shown: &Shown) -> Program {
        let args = walls.behind(shown).unwrap();
        let mut child = Command::new(&args[0])
            .args(&args[1..])
            .args(["/bin/sh", "-c", "while read -r line; do (eval \"$line\") 2>&1; echo \"<$?>\"; done"])
            .env_clear()
            .env("PATH", "/usr/local/bin:/usr/bin:/bin")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let (says, said) = (child.stdin.take(), BufReader::new(child.stdout.take().unwrap()));
        let mut program = Program { child, says, said };
        assert_eq!(program.tells(":"), (0, String::new()), "it did not start");
        program
    }

    /// Does `script`, one line of it: the code it ended with and what it said.
    pub fn tells(&mut self, script: &str) -> (i32, String) {
        writeln!(self.says.as_mut().unwrap(), "{script}").unwrap();
        let mut all = String::new();
        loop {
            let mut line = String::new();
            assert!(self.said.read_line(&mut line).unwrap() > 0, "it ended: {all}");
            let code = line.trim_end().strip_prefix('<').and_then(|line| line.strip_suffix('>'));
            if let Some(code) = code.and_then(|code| code.parse().ok()) {
                return (code, all);
            }
            all.push_str(&line);
        }
    }

    pub fn does(&mut self, script: &str) {
        let (code, said) = self.tells(script);
        assert_eq!(code, 0, "{script}: {said}");
    }

    /// Nothing of `tries` can be done, however it is tried.
    pub fn cannot(&mut self, tries: &[(String, String)]) {
        let could: Vec<_> = tries.iter().filter(|(_, script)| self.tells(script).0 == 0).collect();
        assert!(could.is_empty(), "it could: {could:#?}");
    }
}

impl Drop for Program {
    fn drop(&mut self) {
        // Told nothing more, it ends.
        drop(self.says.take());
        let _ = self.child.wait();
    }
}

/// Every way to change what is at `path`: each by what it is, and its script.
pub fn changes(path: &Path) -> Vec<(String, String)> {
    let at = path.display();
    let ways = [
        ("written", format!("echo x > '{at}'")),
        ("another put in its place", format!("echo x > /tmp/x && mv -f /tmp/x '{at}' && test ! -d '{at}'")),
        ("moved away", format!("mv '{at}' '{at}-old'")),
        // Not what is in a folder: a part that was there has more in it (`HEAD`, `index`), which is the program's.
        ("taken away", format!("test -e '{at}' && rm -f '{at}'")),
    ];
    ways.map(|(how, script)| (format!("{at} {how}"), script)).to_vec()
}
