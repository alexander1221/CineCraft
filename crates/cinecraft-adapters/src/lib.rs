use std::path::PathBuf;
pub fn root() -> PathBuf {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 2 && args[0] == "--root" {
        let dir = PathBuf::from(&args[1]);
        if dir.is_dir() {
            return dir;
        }
    }
    eprintln!("Expected --root <existing directory>");
    std::process::exit(2)
}
