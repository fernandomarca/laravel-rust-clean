//! Assembles the project template that `lrc new` writes (ADR 0004) from this repository:
//! the files `template.manifest` lists, without the lines between `lrc:skip:start` and
//! `lrc:skip:end`, plus `templates/project/`. Fails the build when an example word survives.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const SKIP_START: &str = "lrc:skip:start";
const SKIP_END: &str = "lrc:skip:end";
/// Files checked for the forbidden words; lock files and documentation are not.
const CODE_EXTENSIONS: [&str; 8] = ["rs", "ts", "tsx", "toml", "yml", "yaml", "html", "css"];

fn main() {
    let cli = PathBuf::from(env("CARGO_MANIFEST_DIR"));
    let repository = cli.parent().expect("the CLI lives inside the repository").to_path_buf();
    let manifest = Manifest::read(&cli.join("template.manifest"));
    let out = PathBuf::from(env("OUT_DIR")).join("template");
    let _ = fs::remove_dir_all(&out);

    println!("cargo::rerun-if-changed=template.manifest");
    println!("cargo::rerun-if-changed=templates/project");

    let mut files = BTreeMap::new();
    let mut problems = Vec::new();

    for include in &manifest.include {
        let path = repository.join(include);
        assert!(
            path.exists(),
            "template.manifest lists `{include}`, which does not exist"
        );
        println!("cargo::rerun-if-changed={}", path.display());

        for file in walk(&path) {
            let relative = file
                .strip_prefix(&repository)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let contents = fs::read(&file).unwrap();
            let contents = match String::from_utf8(contents) {
                Ok(text) => process(&relative, &text, &manifest.forbid, &mut problems).into_bytes(),
                Err(binary) => binary.into_bytes(),
            };
            files.insert(relative, contents);
        }
    }

    let project = cli.join("templates/project");
    for file in walk(&project) {
        let relative = file
            .strip_prefix(&project)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        files.insert(relative, fs::read(&file).unwrap());
    }

    assert!(
        problems.is_empty(),
        "the project template would leak example code:\n  {}\nWrap it in `lrc:skip:start` / `lrc:skip:end` \
         comments, or leave the file out of cli/template.manifest.",
        problems.join("\n  ")
    );

    let mut index = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (relative, contents) in &files {
        let target = out.join(relative);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, contents).unwrap();
        writeln!(
            index,
            "    ({relative:?}, include_bytes!({:?})),",
            target.display().to_string()
        )
        .unwrap();
    }
    index.push_str("];\n");
    fs::write(PathBuf::from(env("OUT_DIR")).join("template.rs"), index).unwrap();
}

struct Manifest {
    include: Vec<String>,
    forbid: Vec<String>,
}

impl Manifest {
    fn read(path: &Path) -> Self {
        let mut manifest = Self {
            include: Vec::new(),
            forbid: Vec::new(),
        };
        let mut section = "";

        for line in fs::read_to_string(path).unwrap().lines().map(str::trim) {
            match line {
                "" => {}
                _ if line.starts_with('#') => {}
                "[include]" | "[forbid]" => section = line,
                _ if section == "[include]" => manifest.include.push(line.to_owned()),
                _ if section == "[forbid]" => manifest.forbid.push(line.to_owned()),
                _ => panic!("template.manifest: `{line}` is outside [include] and [forbid]"),
            }
        }

        manifest
    }
}

fn process(file: &str, text: &str, forbid: &[String], problems: &mut Vec<String>) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut skipping = None;

    for (number, line) in text.lines().enumerate() {
        if line.contains(SKIP_START) {
            assert!(
                skipping.is_none(),
                "{file}:{}: `{SKIP_START}` inside another skipped block",
                number + 1
            );
            skipping = Some(number + 1);
        } else if line.contains(SKIP_END) {
            assert!(
                skipping.is_some(),
                "{file}:{}: `{SKIP_END}` without a start",
                number + 1
            );
            skipping = None;
        } else if skipping.is_none() {
            kept.push_str(line);
            kept.push('\n');
        }
    }

    if let Some(start) = skipping {
        panic!("{file}:{start}: `{SKIP_START}` is never closed");
    }

    if file == "Cargo.lock" {
        return without_package(&kept, "lrc");
    }

    let checked = Path::new(file)
        .extension()
        .is_some_and(|extension| CODE_EXTENSIONS.contains(&extension.to_string_lossy().as_ref()));
    if checked {
        for (number, line) in kept.lines().enumerate() {
            for word in line.split(|character: char| !character.is_alphanumeric() && character != '_') {
                if forbid.iter().any(|forbidden| forbidden == word) {
                    problems.push(format!(
                        "{file}: `{word}` in `{}` (line {} after skipping)",
                        line.trim(),
                        number + 1
                    ));
                }
            }
        }
    }

    kept
}

/// Removes one package from a `Cargo.lock`, so a new project's lock file matches its workspace.
fn without_package(lock: &str, name: &str) -> String {
    lock.split("\n[[package]]\n")
        .filter(|block| !block.starts_with(&format!("name = \"{name}\"\n")))
        .collect::<Vec<_>>()
        .join("\n[[package]]\n")
}

fn walk(path: &Path) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_path_buf()];
    }

    let mut files = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path()).collect();
    entries.sort();
    for entry in entries {
        files.extend(walk(&entry));
    }
    files
}

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("cargo sets {name}"))
}
