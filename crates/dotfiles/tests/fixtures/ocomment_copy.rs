//! An `OComment` that reports the directory of the copy that ran, and a mise that names a repository's pinned copy.

fn main() {
    let executable = std::env::current_exe().unwrap();
    if executable.file_stem().unwrap() == "mise" {
        let arguments: Vec<_> = std::env::args().skip(1).collect();
        assert_eq!(arguments[0], "--cd");
        assert_eq!(arguments[2..], ["which", "ocomment"]);
        let pinned = std::path::Path::new(&arguments[1]).join("pinned");
        if !pinned.is_dir() {
            std::process::exit(1);
        }
        let name = format!("ocomment{}", std::env::consts::EXE_SUFFIX);
        println!("{}", pinned.join(name).display());
        return;
    }
    let directory = executable.parent().and_then(std::path::Path::file_name);
    eprintln!("ocomment ran from {}", directory.unwrap().display());
    std::process::exit(1);
}
