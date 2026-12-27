use std::env;
use std::path::Path;
use std::process::Command;

pub const BIN: &str = env!("CARGO_BIN_EXE_just-more");

/// Exercise the test binary even if another version is installed.
pub fn just_at(dir: impl AsRef<Path>) -> Command {
    let bin = Path::new(BIN).parent().unwrap().to_path_buf();
    let path = env::var_os("PATH").unwrap();
    let paths = std::iter::once(bin).chain(env::split_paths(&path));
    let mut cmd = Command::new("just");
    cmd.current_dir(dir)
        .env("PATH", env::join_paths(paths).unwrap())
        .env("NO_COLOR", "1")
        .env("COLUMNS", "112");
    cmd
}
