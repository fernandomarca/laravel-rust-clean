//! Every change a generator wants, kept in memory until all of them are known to succeed, so a
//! failed generator writes nothing.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

pub struct Plan {
    root: PathBuf,
    /// New contents by path relative to the root; `created` tells new files from edited ones.
    changes: BTreeMap<String, Change>,
}

struct Change {
    contents: String,
    created: bool,
}

impl Plan {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            changes: BTreeMap::new(),
        }
    }

    /// Whether `file` exists, counting the files this plan creates.
    pub fn exists(&self, file: &str) -> bool {
        self.changes.contains_key(file) || self.root.join(file).exists()
    }

    pub fn create(&mut self, file: &str, contents: String) -> Result<(), String> {
        if self.exists(file) {
            return Err(format!("`{file}` already exists; nothing was written"));
        }

        self.changes.insert(
            file.to_owned(),
            Change {
                contents,
                created: true,
            },
        );

        Ok(())
    }

    /// Appends `addition` to `file`, creating it with `header` first when it is missing.
    pub fn append(&mut self, file: &str, header: &str, addition: &str) -> Result<(), String> {
        if !self.exists(file) {
            return self.create(file, format!("{header}\n{addition}"));
        }

        let current = self.read(file)?;
        self.update(file, format!("{}\n{addition}", current.trim_end()));

        Ok(())
    }

    /// Inserts `line` before the marker comment `// lrc:<marker>` in `file`, with the marker's
    /// indentation, unless the file already has that line.
    pub fn insert_at_marker(&mut self, file: &str, marker: &str, line: &str) -> Result<(), String> {
        let comment = format!("// lrc:{marker}");
        let current = self.read(file)?;

        if current.lines().any(|existing| existing.trim() == line.trim()) {
            return Ok(());
        }

        let mut lines: Vec<String> = current.lines().map(str::to_owned).collect();
        let position = lines
            .iter()
            .position(|existing| existing.trim() == comment)
            .ok_or_else(|| {
                format!("`{file}` has no `{comment}` marker; add it where the generator should insert code")
            })?;
        let indentation: String = lines[position].chars().take_while(|c| c.is_whitespace()).collect();
        lines.insert(position, format!("{indentation}{}", line.trim()));
        self.update(file, lines.join("\n") + "\n");

        Ok(())
    }

    /// Prints what `apply` would do, without writing.
    pub fn preview(&self) {
        for (file, change) in &self.changes {
            let verb = if change.created { "would create" } else { "would update" };
            println!("  {verb}  {file}");
        }
    }

    /// Writes every change, then formats the Rust files it wrote.
    pub fn apply(&self) -> Result<(), String> {
        for (file, change) in &self.changes {
            let path = self.root.join(file);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|error| format!("{file}: {error}"))?;
            }
            fs::write(&path, &change.contents).map_err(|error| format!("{file}: {error}"))?;

            let verb = if change.created { "created" } else { "updated" };
            println!("  {verb}  {file}");
        }

        if !self.format() {
            eprintln!("warning: rustfmt was not available; run `cargo fmt --all` before committing");
        }

        Ok(())
    }

    fn read(&self, file: &str) -> Result<String, String> {
        match self.changes.get(file) {
            Some(change) => Ok(change.contents.clone()),
            None => fs::read_to_string(self.root.join(file)).map_err(|error| format!("{file}: {error}")),
        }
    }

    fn update(&mut self, file: &str, contents: String) {
        let created = self.changes.get(file).is_some_and(|change| change.created);
        self.changes.insert(file.to_owned(), Change { contents, created });
    }

    fn format(&self) -> bool {
        let files: Vec<&String> = self.changes.keys().filter(|file| file.ends_with(".rs")).collect();

        if files.is_empty() {
            return true;
        }

        Command::new("rustfmt")
            .args(["--edition", "2024"])
            .args(&files)
            .current_dir(&self.root)
            .status()
            .is_ok_and(|status| status.success())
    }
}
