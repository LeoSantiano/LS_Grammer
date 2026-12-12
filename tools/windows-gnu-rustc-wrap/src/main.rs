// Local build shim (not part of Writiq): compiles getrandom for the Windows host with its
// windows_legacy backend, which links advapi32 instead of needing dlltool for raw-dylib.
use std::process::{exit, Command};
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let rustc = args.remove(0);
    let crate_name = args.iter().position(|a| a == "--crate-name").and_then(|i| args.get(i + 1)).cloned();
    let wasm = args.windows(2).any(|w| w[0] == "--target" && w[1].starts_with("wasm32"));
    if crate_name.as_deref() == Some("getrandom") && !wasm {
        args.push("--cfg".into());
        args.push("getrandom_backend=\"windows_legacy\"".into());
    }
    let status = Command::new(rustc).args(&args).status().expect("run rustc");
    exit(status.code().unwrap_or(1));
}
